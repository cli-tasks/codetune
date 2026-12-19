//! Implementación de los subcomandos.

use crate::config::Context;
use crate::ui;
use crate::util::{
    self, ensure_not_canceled, format_secs, human_bytes, prepare_dir, safe_name, write_wav_atomic,
    ExitError,
};
use anyhow::{bail, Context as _, Result};
use codetune_arrange::{build_arrangement, build_bases, export_midi, render_arrangement, BaseKind};
use codetune_core::{
    analyze_structure, read_source, resolve, tokenize, CodeStructure, Lang, SoundEvent, Token,
    DEFAULT_MAX_INPUT_BYTES,
};
use codetune_synth::{instrument_for, render_all, render_sample_at, AudioBuffer};
use codetune_theory::{quantize, NoteEvent};
use indicatif::{ProgressBar, ProgressStyle};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum GroupBy {
    Event,
    Line,
}

pub struct Analysis {
    pub lang: Lang,
    pub tokens: Vec<Token>,
    pub structure: CodeStructure,
    pub events: Vec<SoundEvent>,
    pub notes: Vec<NoteEvent>,
}

pub fn analyze_file(file: &Path, lang: Lang, ctx: &Context) -> Result<Analysis> {
    ensure_not_canceled()?;
    let source = read_source(file, DEFAULT_MAX_INPUT_BYTES)
        .map_err(|err| anyhow::anyhow!("{}: {err}", file.display()))?;
    let lang = lang.resolve(Some(file), &source);
    let tokens = tokenize(&source, lang);
    let structure = analyze_structure(&tokens);
    let events = resolve(&tokens, &ctx.rules);
    let notes = quantize(&events, &ctx.music);
    Ok(Analysis {
        lang,
        tokens,
        structure,
        events,
        notes,
    })
}

fn progress(len: u64, enabled: bool) -> Option<ProgressBar> {
    if !enabled || !util::is_tty() {
        return None;
    }
    let pb = ProgressBar::new(len);
    if let Ok(style) =
        ProgressStyle::with_template("{msg} [{bar:40.cyan/blue}] {pos}/{len} ({eta})")
    {
        pb.set_style(style.progress_chars("=>-"));
    }
    Some(pb)
}

#[derive(Serialize)]
struct AnalyzeJson<'a> {
    lang: &'static str,
    tokens: usize,
    structure: &'a CodeStructure,
    events: &'a [SoundEvent],
}

pub fn cmd_analyze(file: &Path, lang: Lang, ctx: &Context, json: bool) -> Result<()> {
    let a = analyze_file(file, lang, ctx)?;
    if json {
        let payload = AnalyzeJson {
            lang: a.lang.as_str(),
            tokens: a.tokens.len(),
            structure: &a.structure,
            events: &a.events,
        };
        println!("{}", serde_json::to_string_pretty(&payload)?);
        return Ok(());
    }
    ui::section("Análisis");
    ui::bullet("archivo", &file.display().to_string());
    ui::bullet("lenguaje", a.lang.as_str());
    ui::bullet("tokens", &ui::accent(&a.tokens.len().to_string()));
    ui::bullet(
        "estructura",
        &format!(
            "{} funciones · {} bucles · {} condicionales · {} bloques · profundidad {}",
            a.structure.functions.len(),
            a.structure.loops.len(),
            a.structure.conditionals.len(),
            a.structure.blocks.len(),
            a.structure.max_depth
        ),
    );
    let mut by_category: BTreeMap<&str, usize> = BTreeMap::new();
    for event in &a.events {
        *by_category.entry(event.category.as_str()).or_insert(0) += 1;
    }
    let summary = by_category
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(", ");
    ui::bullet("categorías", &summary);
    ui::section("Primeros eventos");
    println!(
        "  {:>5}  {:<10} {}",
        ui::dim("línea"),
        ui::dim("categoría"),
        ui::dim("texto / pitch / dur / vel / timbre / origen")
    );
    for event in a.events.iter().take(20) {
        println!(
            "  {:>4}:{:<3} {:<10} {:?} pitch={:.2} dur={:.2} vel={:.2} timbre={} ({:?})",
            event.line,
            event.column,
            event.category,
            truncate(&event.text, 18),
            event.pitch_hint,
            event.duration_hint,
            event.velocity_hint,
            event.timbre_hint,
            event.source
        );
    }
    if a.events.len() > 20 {
        println!("  ... {} eventos más", a.events.len() - 20);
    }
    Ok(())
}

fn truncate(text: &str, max: usize) -> String {
    let clean = text.replace('\n', "\\n");
    if clean.chars().count() <= max {
        clean
    } else {
        let mut s: String = clean.chars().take(max.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

pub fn cmd_rules_check(ctx: &Context, json: bool) -> Result<()> {
    ctx.rules.validate()?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "ok": true,
                "by_value": ctx.rules.by_value.len(),
                "by_term": ctx.rules.by_term.len(),
                "defaults": ctx.rules.defaults.len(),
            }))?
        );
    } else {
        println!(
            "reglas OK: {} por valor, {} por término, {} defaults ({} categorías conocidas)",
            ctx.rules.by_value.len(),
            ctx.rules.by_term.len(),
            ctx.rules.defaults.len(),
            codetune_core::CATEGORIES.len()
        );
        if let Some(path) = &ctx.config_path {
            println!("configuración: {}", path.display());
        } else {
            println!("configuración: perfil embebido por defecto");
        }
    }
    Ok(())
}

pub fn cmd_rules_scaffold(profile: &str, out: Option<&Path>, force: bool) -> Result<()> {
    let source = codetune_core::RuleSet::profile_source(profile).ok_or_else(|| {
        ExitError::new(
            2,
            format!("perfil desconocido '{profile}'; usa: default | chiptune"),
        )
    })?;
    let path = out
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("codetune.toml"));
    if path.exists() && !force {
        bail!(
            "{} ya existe; usa --force para sobrescribir",
            path.display()
        );
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            prepare_dir(parent)?;
        }
    }
    std::fs::write(&path, source)
        .with_context(|| format!("no se pudo escribir {}", path.display()))?;
    println!("perfil '{}' creado en {}", profile, path.display());
    println!("edítalo y pásalo con --config {}", path.display());
    Ok(())
}

pub fn cmd_sample(
    file: &Path,
    out_dir: &Path,
    group_by: GroupBy,
    force: bool,
    ctx: &Context,
    no_progress: bool,
) -> Result<()> {
    let a = analyze_file(file, Lang::Auto, ctx)?;
    util::validate_output_path(out_dir)?;
    prepare_dir(out_dir)?;
    let spb = 60.0 / ctx.music.tempo as f64;
    let mut written = 0usize;
    let mut bytes = 0u64;

    match group_by {
        GroupBy::Line => {
            let mut groups: BTreeMap<usize, Vec<&NoteEvent>> = BTreeMap::new();
            for note in &a.notes {
                groups.entry(note.line).or_default().push(note);
            }
            let pb = progress(groups.len() as u64, !no_progress);
            if let Some(pb) = &pb {
                pb.set_message("samples por línea");
            }
            for (line, notes) in &groups {
                ensure_not_canceled()?;
                let buffer = mix_notes_mono(notes, ctx.music.sample_rate, spb);
                let name = format!("line-{line:05}.wav");
                let path = out_dir.join(&name);
                write_wav_atomic(&buffer, &path, force)?;
                bytes += std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                written += 1;
                if let Some(pb) = &pb {
                    pb.inc(1);
                }
            }
            if let Some(pb) = pb {
                pb.finish_and_clear();
            }
        }
        GroupBy::Event => {
            let pb = progress(a.notes.len() as u64, !no_progress);
            if let Some(pb) = &pb {
                pb.set_message("samples por evento");
            }
            for note in &a.notes {
                ensure_not_canceled()?;
                let inst = instrument_for(&note.timbre);
                let mono = render_sample_at(note, &inst, ctx.music.sample_rate, spb);
                let buffer = AudioBuffer {
                    sample_rate: ctx.music.sample_rate,
                    channels: 1,
                    data: mono,
                };
                let name = format!("{:05}-{}.wav", note.index, safe_name(&note.timbre));
                let path = out_dir.join(name);
                write_wav_atomic(&buffer, &path, force)?;
                bytes += std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                written += 1;
                if let Some(pb) = &pb {
                    pb.inc(1);
                }
            }
            if let Some(pb) = pb {
                pb.finish_and_clear();
            }
        }
    }

    println!(
        "{} samples: {} archivos ({}) en {}",
        ui::ok("✔"),
        written,
        human_bytes(bytes),
        out_dir.display()
    );
    println!(
        "notas: {} | eventos: {} | tokens: {}",
        a.notes.len(),
        a.events.len(),
        a.tokens.len()
    );
    Ok(())
}

fn mix_notes_mono(notes: &[&NoteEvent], sample_rate: u32, seconds_per_beat: f64) -> AudioBuffer {
    let start = notes.iter().map(|n| n.start).fold(f64::MAX, f64::min);
    let start = if start.is_finite() { start } else { 0.0 };
    let end = notes
        .iter()
        .map(|n| n.start + n.duration)
        .fold(0.0f64, f64::max);
    let frames = (((end - start) * seconds_per_beat + 0.6) * sample_rate as f64)
        .ceil()
        .max(1.0) as usize;
    let mut data = vec![0.0f32; frames];
    for note in notes {
        let inst = instrument_for(&note.timbre);
        let mono = render_sample_at(note, &inst, sample_rate, seconds_per_beat);
        let offset =
            ((note.start - start) * seconds_per_beat * sample_rate as f64).round() as usize;
        for (i, sample) in mono.iter().enumerate() {
            let idx = offset + i;
            if idx >= data.len() {
                break;
            }
            data[idx] += sample;
        }
    }
    for sample in &mut data {
        *sample = (*sample * 1.05).tanh();
    }
    AudioBuffer {
        sample_rate,
        channels: 1,
        data,
    }
}

pub fn cmd_base(
    file: &Path,
    out_dir: &Path,
    force: bool,
    loop_bars: Option<u32>,
    ctx: &Context,
    no_progress: bool,
) -> Result<()> {
    let mut ctx = ctx.clone();
    if let Some(bars) = loop_bars {
        ctx.arrange.loop_bars = bars;
        ctx.arrange.validate()?;
    }
    let a = analyze_file(file, Lang::Auto, &ctx)?;
    util::validate_output_path(out_dir)?;
    prepare_dir(out_dir)?;
    let bases = build_bases(&a.structure, &a.notes, &ctx.arrange);
    let renderable: Vec<_> = bases
        .iter()
        .filter(|b| b.kind != BaseKind::Melody)
        .collect();
    if renderable.is_empty() {
        bail!("no se generó ninguna base");
    }
    let pb = progress(renderable.len() as u64, !no_progress);
    if let Some(pb) = &pb {
        pb.set_message("bases");
    }
    let mut bytes = 0u64;
    for base in &renderable {
        ensure_not_canceled()?;
        let buffer = render_all(&base.notes, &ctx.music);
        let name = format!("{}.wav", safe_name(&base.name));
        let path = out_dir.join(name);
        write_wav_atomic(&buffer, &path, force)?;
        bytes += std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        if let Some(pb) = &pb {
            pb.inc(1);
        }
    }
    if let Some(pb) = pb {
        pb.finish_and_clear();
    }
    println!(
        "{} bases: {} archivos ({}) en {}",
        ui::ok("✔"),
        renderable.len(),
        human_bytes(bytes),
        out_dir.display()
    );
    for base in &renderable {
        println!(
            "  {} [{}] loop={:.2} negras, capas={}, notas={}",
            base.name,
            format!("{:?}", base.kind).to_lowercase(),
            base.loop_beats,
            base.layers,
            base.notes.len()
        );
    }
    Ok(())
}

#[derive(Serialize)]
struct ComposeSummary {
    output: String,
    duration_secs: f64,
    size_bytes: u64,
    sample_rate: u32,
    tempo: u32,
    sections: usize,
    bases: usize,
    events: usize,
    notes: usize,
    audio_hash: String,
    midi: Option<String>,
}

#[allow(clippy::too_many_arguments)]
pub fn cmd_compose(
    file: &Path,
    out: &Path,
    midi: Option<&Path>,
    force: bool,
    ctx: &Context,
    no_progress: bool,
    json: bool,
) -> Result<()> {
    util::validate_output_path(out)?;
    if let Some(midi) = midi {
        util::validate_output_path(midi)?;
        if midi.exists() && !force {
            bail!("la salida MIDI {} ya existe; usa --force", midi.display());
        }
    }
    let pb = progress(4, !no_progress);
    if let Some(pb) = &pb {
        pb.set_message("analizando");
    }
    let a = analyze_file(file, Lang::Auto, ctx)?;
    if let Some(pb) = &pb {
        pb.inc(1);
        pb.set_message("generando bases");
    }
    let bases = build_bases(&a.structure, &a.notes, &ctx.arrange);
    ensure_not_canceled()?;
    if let Some(pb) = &pb {
        pb.inc(1);
        pb.set_message("armando arreglo");
    }
    let arrangement = build_arrangement(&bases, &a.structure, &ctx.arrange);
    ensure_not_canceled()?;
    if let Some(pb) = &pb {
        pb.inc(1);
        pb.set_message("renderizando");
    }
    let buffer = render_arrangement(&arrangement, &ctx.music);
    ensure_not_canceled()?;
    if let Some(pb) = &pb {
        pb.inc(1);
        pb.set_message("escribiendo");
    }
    let written = write_wav_atomic(&buffer, out, force)?;
    if let Some(midi_path) = midi {
        export_midi(&arrangement, midi_path, ctx.music.tempo)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
    }
    if let Some(pb) = pb {
        pb.finish_and_clear();
    }
    let size = std::fs::metadata(&written)?.len();
    let audio_duration = buffer.duration_secs();
    let summary = ComposeSummary {
        output: written.display().to_string(),
        duration_secs: audio_duration,
        size_bytes: size,
        sample_rate: buffer.sample_rate,
        tempo: ctx.music.tempo,
        sections: arrangement.sections.len(),
        bases: bases.len(),
        events: a.events.len(),
        notes: a.notes.len(),
        audio_hash: format!("{:016x}", buffer.hash()),
        midi: midi.map(|p| p.display().to_string()),
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&summary)?);
    } else {
        println!(
            "{} música: {} ({}, {}, {} Hz, {} secciones, {} bases)",
            ui::ok("✔"),
            written.display(),
            format_secs(audio_duration),
            human_bytes(size),
            summary.sample_rate,
            summary.sections,
            summary.bases
        );
        println!(
            "eventos: {} | notas: {} | hash: {}",
            summary.events, summary.notes, summary.audio_hash
        );
    }
    Ok(())
}

#[derive(Serialize)]
struct BenchReport {
    file: String,
    elapsed_ms: u64,
    audio_secs: f64,
    realtime_factor: f64,
    peak_rss_kb: Option<u64>,
    audio_hash: String,
    sections: usize,
    bases: usize,
}

pub fn cmd_bench(
    file: &Path,
    ctx: &Context,
    max_ms: Option<u64>,
    max_rss_kb: Option<u64>,
    json: bool,
) -> Result<()> {
    if !file.is_file() {
        bail!(
            "código de referencia no encontrado: {} (créalo o pasa otra ruta)",
            file.display()
        );
    }
    let started = Instant::now();
    let a = analyze_file(file, Lang::Auto, ctx)?;
    let bases = build_bases(&a.structure, &a.notes, &ctx.arrange);
    let arrangement = build_arrangement(&bases, &a.structure, &ctx.arrange);
    let buffer = render_arrangement(&arrangement, &ctx.music);
    let elapsed = started.elapsed();
    let elapsed_ms = elapsed.as_millis() as u64;
    let audio_secs = buffer.duration_secs();
    let report = BenchReport {
        file: file.display().to_string(),
        elapsed_ms,
        audio_secs,
        realtime_factor: if audio_secs > 0.0 {
            elapsed.as_secs_f64() / audio_secs
        } else {
            0.0
        },
        peak_rss_kb: peak_rss_kb(),
        audio_hash: format!("{:016x}", buffer.hash()),
        sections: arrangement.sections.len(),
        bases: bases.len(),
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{} {}", ui::accent("bench"), report.file);
        println!("  tiempo: {} ms", report.elapsed_ms);
        println!(
            "  audio: {} ({:.0}x tiempo real)",
            format_secs(audio_secs),
            1.0 / report.realtime_factor.max(1e-9)
        );
        if let Some(rss) = report.peak_rss_kb {
            println!("  pico RSS: {:.1} MiB", rss as f64 / 1024.0);
        }
        println!("  hash: {}", report.audio_hash);
    }
    if let Some(limit) = max_ms {
        if report.elapsed_ms > limit {
            return Err(ExitError::new(
                1,
                format!(
                    "presupuesto de rendimiento excedido: {} ms > {} ms",
                    report.elapsed_ms, limit
                ),
            )
            .into());
        }
    }
    if let (Some(limit), Some(rss)) = (max_rss_kb, report.peak_rss_kb) {
        if rss > limit {
            return Err(ExitError::new(
                1,
                format!("pico de RSS excedido: {} KiB > {} KiB", rss, limit),
            )
            .into());
        }
    }
    Ok(())
}

fn peak_rss_kb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            let kb = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb);
        }
    }
    None
}

pub fn cmd_play(file: &Path, ctx: &Context, no_progress: bool) -> Result<()> {
    let a = analyze_file(file, Lang::Auto, ctx)?;
    let bases = build_bases(&a.structure, &a.notes, &ctx.arrange);
    let arrangement = build_arrangement(&bases, &a.structure, &ctx.arrange);
    let notes = codetune_arrange::flatten_arrangement(&arrangement);
    crate::play::play_notes(&notes, &ctx.music, no_progress)
}
