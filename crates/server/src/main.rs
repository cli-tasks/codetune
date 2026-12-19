//! Servidor local de codetune: API JSON + audio y frontend estático.

use anyhow::{Context as _, Result};
use axum::{
    body::Body,
    extract::{DefaultBodyLimit, State},
    http::{header, HeaderName, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{any, get, post},
    Json, Router,
};
use clap::Parser;
use codetune_arrange::{
    build_arrangement, build_bases, export_midi, render_arrangement, ArrangeConfig, Arrangement,
    Base,
};
use codetune_core::{
    analyze_structure, parse_rules, resolve, tokenize, CodeStructure, Lang, RuleSet, SoundEvent,
    Token, DEFAULT_MAX_INPUT_BYTES, PROFILE_CHIPTUNE, PROFILE_DEFAULT,
};
use codetune_synth::AudioBuffer;
use codetune_theory::{quantize, total_beats, MusicConfig, NoteEvent};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    io::Cursor,
    path::{Path, PathBuf},
    sync::Arc,
};
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

const MAX_DURATION_SECS: f64 = 300.0;
const MAX_PREVIEW_EVENTS: usize = 600;
const MAX_BODY_BYTES: usize = DEFAULT_MAX_INPUT_BYTES as usize * 4 + 64 * 1024;

#[derive(Debug, Parser)]
#[command(
    name = "codetune-server",
    version,
    about = "Sirve la interfaz web de codetune en local."
)]
struct Args {
    /// Dirección HTTP local.
    #[arg(long, default_value = "127.0.0.1:8787", env = "CODETUNE_ADDR")]
    addr: String,
    /// Directorio con el build de Vite.
    #[arg(long, default_value = "web/dist", env = "CODETUNE_STATIC")]
    static_dir: PathBuf,
    /// Directorio con los ejemplos.
    #[arg(long, default_value = "examples", env = "CODETUNE_EXAMPLES")]
    examples_dir: PathBuf,
}

#[derive(Clone)]
struct AppState {
    profiles: Arc<BTreeMap<String, RuleSet>>,
    examples_dir: PathBuf,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
struct Options {
    key: String,
    scale: String,
    tempo: u32,
    sample_rate: u32,
    duration: f64,
    seed: u64,
    profile: String,
    loop_bars: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            key: "C".to_string(),
            scale: "minor".to_string(),
            tempo: 120,
            sample_rate: 44_100,
            duration: 60.0,
            seed: 1,
            profile: "default".to_string(),
            loop_bars: 4,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ComposeRequest {
    #[serde(default)]
    filename: Option<String>,
    #[serde(default)]
    source: String,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    options: Options,
}

struct Engine {
    lang: Lang,
    rules: RuleSet,
    music: MusicConfig,
    arrange: ArrangeConfig,
}

struct Analysis {
    lang: Lang,
    tokens: Vec<Token>,
    structure: CodeStructure,
    events: Vec<SoundEvent>,
    notes: Vec<NoteEvent>,
}

struct Prepared {
    analysis: Analysis,
    bases: Vec<Base>,
    arrangement: Arrangement,
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }

    fn invalid(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            message: message.into(),
        }
    }

    fn internal(err: impl std::fmt::Display) -> Self {
        tracing::error!("{err:#}");
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: "No se pudo completar la operación.".to_string(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

fn join_error(err: tokio::task::JoinError) -> ApiError {
    ApiError::internal(err)
}

fn parse_language(raw: Option<&str>) -> Result<Lang, ApiError> {
    match raw.unwrap_or("auto").trim().to_ascii_lowercase().as_str() {
        "auto" => Ok(Lang::Auto),
        "generic" => Ok(Lang::Generic),
        "clike" | "c-like" => Ok(Lang::CLike),
        "python" => Ok(Lang::Python),
        "rust" => Ok(Lang::Rust),
        other => Err(ApiError::invalid(format!(
            "Lenguaje desconocido '{other}'."
        ))),
    }
}

fn sanitize_filename(raw: Option<&str>) -> String {
    let candidate = raw
        .and_then(|value| Path::new(value).file_name())
        .and_then(|value| value.to_str())
        .unwrap_or("input.txt");
    let clean: String = candidate
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if clean.is_empty() {
        "input.txt".to_string()
    } else {
        clean
    }
}

fn build_engine(state: &AppState, request: &ComposeRequest) -> Result<Engine, ApiError> {
    if request.source.trim().is_empty() {
        return Err(ApiError::bad_request("El código fuente está vacío."));
    }
    if request.source.len() > DEFAULT_MAX_INPUT_BYTES as usize {
        return Err(ApiError::invalid(format!(
            "El código supera el límite de {} KiB.",
            DEFAULT_MAX_INPUT_BYTES / 1024
        )));
    }

    let options = &request.options;
    let rules = state
        .profiles
        .get(&options.profile)
        .ok_or_else(|| ApiError::invalid(format!("Perfil desconocido '{}'.", options.profile)))?
        .clone();

    if !(20..=300).contains(&options.tempo) {
        return Err(ApiError::invalid("El tempo debe estar entre 20 y 300 BPM."));
    }
    if !(1.0..=MAX_DURATION_SECS).contains(&options.duration) {
        return Err(ApiError::invalid(format!(
            "La duración debe estar entre 1 y {MAX_DURATION_SECS} segundos."
        )));
    }
    if !(1..=64).contains(&options.loop_bars) {
        return Err(ApiError::invalid(
            "Los compases del loop deben estar entre 1 y 64.",
        ));
    }

    let music = MusicConfig {
        key: options.key.clone(),
        scale: options.scale.clone(),
        tempo: options.tempo,
        sample_rate: options.sample_rate,
        seed: options.seed,
        ..MusicConfig::default()
    };

    let arrange = ArrangeConfig {
        loop_bars: options.loop_bars,
        target_seconds: Some(options.duration),
        tempo: music.tempo,
        beats_per_bar: music.beats_per_bar(),
        seed: music.seed,
        ..ArrangeConfig::default()
    };

    music
        .validate()
        .map_err(|err| ApiError::invalid(err.to_string()))?;
    arrange
        .validate()
        .map_err(|err| ApiError::invalid(err.to_string()))?;

    let lang = parse_language(request.language.as_deref())?;

    Ok(Engine {
        lang,
        rules,
        music,
        arrange,
    })
}

fn analyze_source(engine: &Engine, source: &str, filename: &str) -> Analysis {
    let lang = engine.lang.resolve(Some(Path::new(filename)), source);
    let tokens = tokenize(source, lang);
    let structure = analyze_structure(&tokens);
    let events = resolve(&tokens, &engine.rules);
    let notes = quantize(&events, &engine.music);
    Analysis {
        lang,
        tokens,
        structure,
        events,
        notes,
    }
}

fn prepare(engine: &Engine, source: &str, filename: &str) -> Prepared {
    let analysis = analyze_source(engine, source, filename);
    let bases = build_bases(&analysis.structure, &analysis.notes, &engine.arrange);
    let arrangement = build_arrangement(&bases, &analysis.structure, &engine.arrange);
    Prepared {
        analysis,
        bases,
        arrangement,
    }
}

fn wav_bytes(buffer: &AudioBuffer) -> Result<Vec<u8>> {
    let spec = hound::WavSpec {
        channels: buffer.channels.max(1),
        sample_rate: buffer.sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut cursor = Cursor::new(Vec::with_capacity(
        buffer.data.len() * std::mem::size_of::<i16>() + 44,
    ));
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec)?;
        for &sample in &buffer.data {
            writer.write_sample((sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)?;
        }
        writer.finalize()?;
    }
    Ok(cursor.into_inner())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NoteSummary {
    count: usize,
    beats: f64,
    midi_range: Option<[u8; 2]>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfigSummary {
    key: String,
    scale: String,
    tempo: u32,
    sample_rate: u32,
    seed: u64,
    duration: f64,
    profile: String,
    loop_bars: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AnalyzeResponse {
    filename: String,
    language: &'static str,
    source_bytes: usize,
    lines: usize,
    tokens: usize,
    event_total: usize,
    events_truncated: bool,
    events: Vec<SoundEvent>,
    categories: BTreeMap<String, usize>,
    structure: CodeStructure,
    notes: NoteSummary,
    config: ConfigSummary,
}

fn note_summary(notes: &[NoteEvent]) -> NoteSummary {
    let mut min = None::<u8>;
    let mut max = None::<u8>;
    for note in notes {
        min = Some(min.map_or(note.midi, |value| value.min(note.midi)));
        max = Some(max.map_or(note.midi, |value| value.max(note.midi)));
    }
    NoteSummary {
        count: notes.len(),
        beats: total_beats(notes),
        midi_range: min.zip(max).map(|(low, high)| [low, high]),
    }
}

fn analyze_response(
    analysis: Analysis,
    source_bytes: usize,
    filename: String,
    options: &Options,
) -> AnalyzeResponse {
    let mut categories = BTreeMap::new();
    for event in &analysis.events {
        *categories.entry(event.category.clone()).or_insert(0) += 1;
    }
    let event_total = analysis.events.len();
    let events: Vec<SoundEvent> = analysis
        .events
        .iter()
        .take(MAX_PREVIEW_EVENTS)
        .cloned()
        .collect();
    let lines = analysis
        .structure
        .total_lines
        .max(analysis.tokens.iter().map(|t| t.line).max().unwrap_or(0));
    AnalyzeResponse {
        filename,
        language: analysis.lang.as_str(),
        source_bytes,
        lines,
        tokens: analysis.tokens.len(),
        event_total,
        events_truncated: event_total > events.len(),
        events,
        categories,
        notes: note_summary(&analysis.notes),
        structure: analysis.structure,
        config: ConfigSummary {
            key: options.key.clone(),
            scale: options.scale.clone(),
            tempo: options.tempo,
            sample_rate: options.sample_rate,
            seed: options.seed,
            duration: options.duration,
            profile: options.profile.clone(),
            loop_bars: options.loop_bars,
        },
    }
}

fn set_header(response: &mut Response, name: &'static str, value: impl AsRef<str>) {
    if let Ok(value) = HeaderValue::from_str(value.as_ref()) {
        response
            .headers_mut()
            .insert(HeaderName::from_static(name), value);
    }
}

fn binary_response(bytes: Vec<u8>, content_type: &'static str, filename: &str) -> Response {
    let mut response = Response::new(Body::from(bytes));
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    set_header(
        &mut response,
        "content-disposition",
        format!("inline; filename=\"{filename}\""),
    );
    response
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MetaResponse {
    keys: Vec<&'static str>,
    scales: Vec<&'static str>,
    profiles: Vec<&'static str>,
    languages: Vec<&'static str>,
    sample_rates: Vec<u32>,
    limits: Limits,
    defaults: Options,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Limits {
    min_duration: f64,
    max_duration: f64,
    max_source_bytes: usize,
    tempo: [u32; 2],
}

async fn meta() -> Json<MetaResponse> {
    Json(MetaResponse {
        keys: vec![
            "C", "C#", "Db", "D", "D#", "Eb", "E", "F", "F#", "Gb", "G", "G#", "Ab", "A", "A#",
            "Bb", "B",
        ],
        scales: vec![
            "major",
            "minor",
            "harmonic_minor",
            "melodic_minor",
            "dorian",
            "phrygian",
            "lydian",
            "mixolydian",
            "locrian",
            "pentatonic_major",
            "pentatonic_minor",
            "blues",
            "whole_tone",
            "chromatic",
        ],
        profiles: vec!["default", "chiptune"],
        languages: vec!["auto", "generic", "clike", "python", "rust"],
        sample_rates: vec![44_100, 48_000],
        limits: Limits {
            min_duration: 1.0,
            max_duration: MAX_DURATION_SECS,
            max_source_bytes: DEFAULT_MAX_INPUT_BYTES as usize,
            tempo: [20, 300],
        },
        defaults: Options::default(),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExampleResponse {
    id: String,
    name: String,
    language: &'static str,
    lines: usize,
    source: String,
}

fn read_examples(dir: &Path) -> Vec<ExampleResponse> {
    const EXAMPLES: &[(&str, &str)] = &[
        ("reference.rs", "rust"),
        ("fizzbuzz.py", "python"),
        ("bubble_sort.c", "clike"),
    ];
    let mut out = Vec::new();
    for (name, language) in EXAMPLES {
        let path = dir.join(name);
        match std::fs::read_to_string(&path) {
            Ok(source) if source.len() <= DEFAULT_MAX_INPUT_BYTES as usize => {
                out.push(ExampleResponse {
                    id: name.split('.').next().unwrap_or(name).to_string(),
                    name: (*name).to_string(),
                    language,
                    lines: source.lines().count(),
                    source,
                });
            }
            Ok(_) => tracing::warn!("ejemplo demasiado grande: {}", path.display()),
            Err(err) => tracing::warn!("no se pudo leer {}: {err}", path.display()),
        }
    }
    out
}

async fn examples(State(state): State<AppState>) -> Result<Json<Vec<ExampleResponse>>, ApiError> {
    let dir = state.examples_dir.clone();
    let examples = tokio::task::spawn_blocking(move || read_examples(&dir))
        .await
        .map_err(join_error)?;
    Ok(Json(examples))
}

async fn analyze(
    State(state): State<AppState>,
    Json(request): Json<ComposeRequest>,
) -> Result<Json<AnalyzeResponse>, ApiError> {
    let payload = tokio::task::spawn_blocking(move || {
        let engine = build_engine(&state, &request)?;
        let filename = sanitize_filename(request.filename.as_deref());
        let analysis = analyze_source(&engine, &request.source, &filename);
        Ok::<_, ApiError>(analyze_response(
            analysis,
            request.source.len(),
            filename,
            &request.options,
        ))
    })
    .await
    .map_err(join_error)??;
    Ok(Json(payload))
}

async fn compose(
    State(state): State<AppState>,
    Json(request): Json<ComposeRequest>,
) -> Result<Response, ApiError> {
    let (bytes, meta) = tokio::task::spawn_blocking(move || {
        let engine = build_engine(&state, &request)?;
        let filename = sanitize_filename(request.filename.as_deref());
        let prepared = prepare(&engine, &request.source, &filename);
        let buffer = render_arrangement(&prepared.arrangement, &engine.music);
        let bytes = wav_bytes(&buffer).map_err(ApiError::internal)?;
        let meta = ComposeMeta {
            filename,
            hash: format!("{:016x}", buffer.hash()),
            duration_secs: buffer.duration_secs(),
            sample_rate: buffer.sample_rate,
            sections: prepared.arrangement.sections.len(),
            bases: prepared.bases.len(),
            events: prepared.analysis.events.len(),
            notes: prepared.analysis.notes.len(),
            size_bytes: bytes.len(),
        };
        Ok::<_, ApiError>((bytes, meta))
    })
    .await
    .map_err(join_error)??;

    let mut response = binary_response(bytes, "audio/wav", &meta.filename);
    set_header(&mut response, "x-codetune-hash", &meta.hash);
    set_header(
        &mut response,
        "x-codetune-duration",
        format!("{:.3}", meta.duration_secs),
    );
    set_header(
        &mut response,
        "x-codetune-sample-rate",
        meta.sample_rate.to_string(),
    );
    set_header(
        &mut response,
        "x-codetune-sections",
        meta.sections.to_string(),
    );
    set_header(&mut response, "x-codetune-bases", meta.bases.to_string());
    set_header(&mut response, "x-codetune-events", meta.events.to_string());
    set_header(&mut response, "x-codetune-notes", meta.notes.to_string());
    set_header(
        &mut response,
        "x-codetune-size",
        meta.size_bytes.to_string(),
    );
    Ok(response)
}

#[derive(Serialize)]
struct ComposeMeta {
    filename: String,
    hash: String,
    duration_secs: f64,
    sample_rate: u32,
    sections: usize,
    bases: usize,
    events: usize,
    notes: usize,
    size_bytes: usize,
}

async fn midi(
    State(state): State<AppState>,
    Json(request): Json<ComposeRequest>,
) -> Result<Response, ApiError> {
    let (bytes, filename) = tokio::task::spawn_blocking(move || {
        let engine = build_engine(&state, &request)?;
        let filename = sanitize_filename(request.filename.as_deref());
        let prepared = prepare(&engine, &request.source, &filename);
        let dir = tempfile::tempdir().map_err(ApiError::internal)?;
        let path = dir.path().join("codetune.mid");
        export_midi(&prepared.arrangement, &path, engine.music.tempo)
            .map_err(ApiError::internal)?;
        let bytes = std::fs::read(&path).map_err(ApiError::internal)?;
        Ok::<_, ApiError>((bytes, filename))
    })
    .await
    .map_err(join_error)??;

    let stem = Path::new(&filename)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("codetune");
    Ok(binary_response(bytes, "audio/midi", &format!("{stem}.mid")))
}

async fn api_not_found() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": "Ruta de API no encontrada." })),
    )
}

fn app(state: AppState, static_dir: PathBuf) -> Router {
    let index = static_dir.join("index.html");
    let static_files = ServeDir::new(static_dir).not_found_service(ServeFile::new(index));
    Router::new()
        .route("/api/health", get(health))
        .route("/api/meta", get(meta))
        .route("/api/examples", get(examples))
        .route("/api/analyze", post(analyze))
        .route("/api/compose", post(compose))
        .route("/api/midi", post(midi))
        .route("/api/{*rest}", any(api_not_found))
        .fallback_service(static_files)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "codetune_server=info,tower_http=info".into()),
        )
        .init();
    let args = Args::parse();

    let mut profiles = BTreeMap::new();
    for (name, source) in [("default", PROFILE_DEFAULT), ("chiptune", PROFILE_CHIPTUNE)] {
        profiles.insert(name.to_string(), parse_rules(source)?);
    }

    if !args.static_dir.join("index.html").is_file() {
        tracing::warn!(
            "no existe {}/index.html; ejecuta `npm run build` en web/",
            args.static_dir.display()
        );
    }

    let state = AppState {
        profiles: Arc::new(profiles),
        examples_dir: args.examples_dir,
    };
    let router = app(state, args.static_dir);
    let listener = tokio::net::TcpListener::bind(&args.addr)
        .await
        .with_context(|| format!("no se pudo escuchar en {}", args.addr))?;
    tracing::info!("codetune web en http://{}", args.addr);
    axum::serve(listener, router).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> AppState {
        let mut profiles = BTreeMap::new();
        profiles.insert("default".to_string(), parse_rules(PROFILE_DEFAULT).unwrap());
        profiles.insert(
            "chiptune".to_string(),
            parse_rules(PROFILE_CHIPTUNE).unwrap(),
        );
        AppState {
            profiles: Arc::new(profiles),
            examples_dir: PathBuf::from("examples"),
        }
    }

    fn request(duration: f64) -> ComposeRequest {
        ComposeRequest {
            filename: Some("reference.rs".to_string()),
            source: include_str!("../../../examples/reference.rs").to_string(),
            language: Some("auto".to_string()),
            options: Options {
                duration,
                ..Options::default()
            },
        }
    }

    #[test]
    fn analyzes_and_renders_deterministically() {
        let state = state();
        let request = request(2.0);
        let engine = build_engine(&state, &request).unwrap();
        let prepared = prepare(&engine, &request.source, "reference.rs");
        assert!(prepared.analysis.tokens.len() > 100);
        assert!(!prepared.analysis.events.is_empty());
        let first = render_arrangement(&prepared.arrangement, &engine.music);
        let second = render_arrangement(&prepared.arrangement, &engine.music);
        assert_eq!(first.hash(), second.hash());
        let wav = wav_bytes(&first).unwrap();
        assert!(wav.len() > 44);
        assert_eq!(&wav[..4], b"RIFF");
    }

    #[test]
    fn rejects_empty_source() {
        let state = state();
        let mut request = request(2.0);
        request.source.clear();
        assert!(build_engine(&state, &request).is_err());
    }

    #[test]
    fn rejects_out_of_range_duration() {
        let state = state();
        assert!(build_engine(&state, &request(0.5)).is_err());
        assert!(build_engine(&state, &request(MAX_DURATION_SECS + 1.0)).is_err());
    }

    #[test]
    fn sanitizes_filenames() {
        assert_eq!(sanitize_filename(Some("../../etc/passwd")), "passwd");
        assert_eq!(sanitize_filename(Some("a b?.rs")), "a_b_.rs");
        assert_eq!(sanitize_filename(None), "input.txt");
    }
}
