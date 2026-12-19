//! Menú interactivo con dialoguer: acciones agrupadas y ajustes en sesión.

use crate::commands;
use crate::config::{self, Context, MusicOverrides};
use crate::ui;
use crate::util::{self, format_secs};
use anyhow::{Context as _, Result};
use codetune_core::Lang;
use dialoguer::{Confirm, Input, Select};
use std::path::{Path, PathBuf};

const SCALES: &[&str] = &[
    "minor",
    "major",
    "harmonic_minor",
    "melodic_minor",
    "dorian",
    "phrygian",
    "lydian",
    "mixolydian",
    "locrian",
    "pentatonic_minor",
    "pentatonic_major",
    "blues",
    "whole_tone",
    "chromatic",
];

/// Configuración musical editable durante la sesión del menú.
#[derive(Debug, Clone)]
struct Settings {
    key: String,
    scale: String,
    tempo: u32,
    sample_rate: u32,
    seed: u64,
    duration: Option<f64>,
}

impl Settings {
    fn from_ctx(ctx: &Context) -> Self {
        Self {
            key: ctx.music.key.clone(),
            scale: ctx.music.scale.clone(),
            tempo: ctx.music.tempo,
            sample_rate: ctx.music.sample_rate,
            seed: ctx.music.seed,
            duration: ctx.arrange.target_seconds,
        }
    }

    fn overrides(&self) -> MusicOverrides {
        MusicOverrides {
            key: Some(self.key.clone()),
            scale: Some(self.scale.clone()),
            tempo: Some(self.tempo),
            sample_rate: Some(self.sample_rate),
            duration_secs: self.duration,
        }
    }
}

fn load(config_path: Option<&Path>, embedded: bool, settings: &Settings) -> Result<Context> {
    if embedded {
        config::embedded_context(Some(settings.seed), &settings.overrides())
    } else {
        config::load_context(config_path, Some(settings.seed), &settings.overrides())
    }
}

fn profile_label(ctx: &Context, embedded: bool) -> String {
    if embedded {
        return "embebido (respaldo)".to_string();
    }
    ctx.config_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "embebido (default)".to_string())
}

fn item(title: &str, desc: &str) -> String {
    format!("{title:<28} {}", ui::dim(desc))
}

fn main_menu() -> Vec<String> {
    vec![
        item("Analizar", "tokens, estructura y eventos sonoros"),
        item("Generar samples", "un WAV corto por evento o por línea"),
        item("Generar bases", "loops rítmicos y armónicos"),
        item("Componer pieza", "WAV completo + MIDI opcional"),
        item("Reproducir en vivo", "WAV en tiempo real (feature live)"),
        item("Ajustes", "tonalidad, escala, tempo, semilla…"),
        item("Ayuda", "capas, perfiles y atajos"),
        "Salir".to_string(),
    ]
}

fn pick_file() -> Result<Option<PathBuf>> {
    const SOURCE_EXTS: [&str; 26] = [
        "c", "cc", "cjs", "cpp", "cs", "cxx", "go", "h", "hh", "hpp", "java", "js", "jsx", "kt",
        "kts", "lua", "mjs", "php", "py", "pyi", "rb", "rs", "scala", "swift", "ts", "tsx",
    ];
    let mut files: Vec<PathBuf> = Vec::new();
    for (dir, source_only) in [("input", false), ("examples", true)] {
        if !Path::new(dir).is_dir() {
            continue;
        }
        for entry in std::fs::read_dir(dir).with_context(|| format!("no se pudo listar {dir}/"))? {
            let path = entry?.path();
            let hidden = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with('.'));
            let source = path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| SOURCE_EXTS.contains(&ext));
            if path.is_file() && !hidden && (!source_only || source) {
                files.push(path);
            }
        }
    }
    files.sort();
    files.dedup();

    let mut labels: Vec<String> = files.iter().map(|p| p.display().to_string()).collect();
    labels.push(ui::dim("Escribir otra ruta…").to_string());
    let idx = Select::new()
        .with_prompt("Archivo de entrada")
        .items(&labels)
        .default(0)
        .interact_opt()?;
    let Some(idx) = idx else {
        return Ok(None);
    };
    if idx == files.len() {
        let raw: String = Input::new()
            .with_prompt("Ruta del archivo de código")
            .default("examples/reference.rs".to_string())
            .interact_text()?;
        Ok(Some(PathBuf::from(raw)))
    } else {
        Ok(Some(files[idx].clone()))
    }
}

fn edit_settings(settings: &mut Settings, profile: &str) -> Result<()> {
    loop {
        let items = vec![
            format!("{:<18} {}", "Tonalidad", ui::accent(&settings.key)),
            format!("{:<18} {}", "Escala", ui::accent(&settings.scale)),
            format!(
                "{:<18} {} BPM",
                "Tempo",
                ui::accent(&settings.tempo.to_string())
            ),
            format!(
                "{:<18} {}",
                "Duración",
                ui::accent(
                    &settings
                        .duration
                        .map(format_secs)
                        .unwrap_or_else(|| "pasada completa".to_string())
                )
            ),
            format!(
                "{:<18} {} Hz",
                "Frecuencia",
                ui::accent(&settings.sample_rate.to_string())
            ),
            format!("{:<18} {}", "Perfil de reglas", ui::accent(profile)),
            format!(
                "{:<18} {}",
                "Semilla",
                ui::accent(&settings.seed.to_string())
            ),
            ui::dim("Volver").to_string(),
        ];
        let choice = Select::new()
            .with_prompt("Ajustes de la sesión")
            .items(&items)
            .default(0)
            .interact_opt()?;
        let Some(choice) = choice else {
            return Ok(());
        };
        match choice {
            0 => {
                let key: String = Input::new()
                    .with_prompt("Tonalidad (C, F#, Bb…)")
                    .default(settings.key.clone())
                    .validate_with(|value: &String| valid_key(value))
                    .interact_text()?;
                settings.key = key;
            }
            1 => {
                let default = SCALES
                    .iter()
                    .position(|s| *s == settings.scale)
                    .unwrap_or(0);
                let idx = Select::new()
                    .with_prompt("Escala")
                    .items(SCALES)
                    .default(default)
                    .interact()?;
                settings.scale = SCALES[idx].to_string();
            }
            2 => {
                settings.tempo = Input::new()
                    .with_prompt("Tempo (20–300 BPM)")
                    .default(settings.tempo)
                    .validate_with(|value: &u32| range(*value, 20, 300, "tempo"))
                    .interact_text()?;
            }
            3 => {
                let current = settings.duration.map(format_secs).unwrap_or_default();
                let raw: String = Input::new()
                    .with_prompt("Duración objetivo (vacío = pasada completa; 90s, 1m30s…)")
                    .default(current)
                    .allow_empty(true)
                    .validate_with(|value: &String| valid_duration(value.as_str()))
                    .interact_text()?;
                settings.duration = if raw.trim().is_empty() {
                    None
                } else {
                    Some(util::parse_duration(&raw)?)
                };
            }
            4 => {
                settings.sample_rate = Input::new()
                    .with_prompt("Frecuencia de muestreo (8000–192000 Hz)")
                    .default(settings.sample_rate)
                    .validate_with(|value: &u32| range(*value, 8_000, 192_000, "frecuencia"))
                    .interact_text()?;
            }
            5 => {
                let options = [
                    "Mantener el perfil actual",
                    "Crear perfil default en codetune.toml",
                    "Crear perfil chiptune en codetune.toml",
                ];
                let idx = Select::new()
                    .with_prompt("Perfil de reglas")
                    .items(options)
                    .default(0)
                    .interact()?;
                match idx {
                    1 => scaffold_profile("default")?,
                    2 => scaffold_profile("chiptune")?,
                    _ => {}
                }
            }
            6 => {
                settings.seed = Input::new()
                    .with_prompt("Semilla (determinismo)")
                    .default(settings.seed)
                    .interact_text()?;
            }
            _ => return Ok(()),
        }
    }
}

fn valid_key(value: &String) -> Result<(), String> {
    if codetune_theory::parse_key(value).is_some() {
        Ok(())
    } else {
        Err(format!("tonalidad desconocida: {value}"))
    }
}

fn valid_duration(value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Ok(());
    }
    match util::parse_duration(value) {
        Ok(secs) if (1.0..=3600.0).contains(&secs) => Ok(()),
        Ok(_) => Err("la duración debe estar entre 1s y 1h".to_string()),
        Err(err) => Err(err.to_string()),
    }
}

fn range(value: u32, min: u32, max: u32, label: &str) -> Result<(), String> {
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(format!("{label} debe estar en {min}..={max}"))
    }
}

/// Ejecuta una acción, informa del resultado y espera antes de volver al menú.
fn finish(result: Result<()>) -> Result<()> {
    match result {
        Ok(()) => ui::success("hecho"),
        Err(err) => ui::failure(&format!("{err:#}")),
    }
    ui::pause()
}

fn show_help() {
    ui::section("Capas de salida");
    ui::bullet(
        "Sonidos puntuales",
        "un evento por token resuelto (analyze)",
    );
    ui::bullet("Samples", "un WAV corto con envolvente por evento o línea");
    ui::bullet(
        "Bases",
        "loops rítmicos/armónicos derivados de la estructura",
    );
    ui::bullet("Música", "arreglo completo en secciones, instrumental");

    ui::section("Perfiles de reglas");
    println!(
        "  {:<12} mapeo equilibrado: melodía + armonía",
        ui::accent("default")
    );
    println!(
        "  {:<12} estética 8-bit, más percusión",
        ui::accent("chiptune")
    );
    ui::hint("Crea un perfil con `codetune rules scaffold --profile chiptune` y edítalo.");
    ui::hint("Se carga automáticamente si está en ./codetune.toml.");

    ui::section("Atajos y entorno");
    ui::hint("↑/↓ mover · Enter elegir · Esc volver · Ctrl+C cancelar");
    ui::hint("NO_COLOR=1 desactiva el color; --no-progress oculta las barras.");
    ui::hint("El modo en vivo necesita compilar con --features live.");
}

fn scaffold_profile(name: &str) -> Result<()> {
    let force = Path::new("codetune.toml").exists()
        && Confirm::new()
            .with_prompt("codetune.toml ya existe, ¿sobrescribir?")
            .default(false)
            .interact()?;
    commands::cmd_rules_scaffold(name, Some(Path::new("codetune.toml")), force)
}

pub fn run_menu(config_path: Option<&Path>, seed: Option<u64>) -> Result<()> {
    let mut config_path = config_path.map(Path::to_path_buf);
    if config_path.is_none() && Path::new("codetune.toml").is_file() {
        config_path = Some(PathBuf::from("codetune.toml"));
    }

    let mut embedded = false;
    let mut ctx = match config::load_context(config_path.as_deref(), seed, &Default::default()) {
        Ok(ctx) => ctx,
        Err(err) => {
            ui::failure(&format!("{err:#}"));
            ui::hint("se usará el perfil embebido; corrige o elimina codetune.toml para cargarlo");
            embedded = true;
            config_path = None;
            config::embedded_context(seed, &Default::default())?
        }
    };
    let mut settings = Settings::from_ctx(&ctx);
    if let Some(seed) = seed {
        settings.seed = seed;
    }

    ui::banner();

    loop {
        ui::status(
            &ctx.music.key,
            &ctx.music.scale,
            ctx.music.tempo,
            ctx.music.sample_rate,
            settings.seed,
            ctx.arrange.target_seconds,
            &profile_label(&ctx, embedded),
        );

        let choice = Select::new()
            .with_prompt("¿Qué quieres hacer?")
            .items(main_menu())
            .default(0)
            .interact_opt()?;
        let Some(choice) = choice else {
            break;
        };

        match choice {
            0 => {
                if let Some(file) = pick_file()? {
                    finish(commands::cmd_analyze(&file, Lang::Auto, &ctx, false))?;
                }
            }
            1 => {
                if let Some(file) = pick_file()? {
                    let groups = ["Por evento", "Por línea"];
                    let group = Select::new()
                        .with_prompt("Agrupar samples")
                        .items(groups)
                        .default(0)
                        .interact()?;
                    let group_by = if group == 0 {
                        commands::GroupBy::Event
                    } else {
                        commands::GroupBy::Line
                    };
                    let force = Confirm::new()
                        .with_prompt("¿Sobrescribir samples existentes?")
                        .default(false)
                        .interact()?;
                    finish(commands::cmd_sample(
                        &file,
                        Path::new("output/samples"),
                        group_by,
                        force,
                        &ctx,
                        false,
                    ))?;
                }
            }
            2 => {
                if let Some(file) = pick_file()? {
                    let loop_bars: u32 = Input::new()
                        .with_prompt("Compases por loop")
                        .default(ctx.arrange.loop_bars)
                        .validate_with(|value: &u32| range(*value, 1, 64, "compases por loop"))
                        .interact_text()?;
                    let force = Confirm::new()
                        .with_prompt("¿Sobrescribir bases existentes?")
                        .default(false)
                        .interact()?;
                    finish(commands::cmd_base(
                        &file,
                        Path::new("output/bases"),
                        force,
                        Some(loop_bars),
                        &ctx,
                        false,
                    ))?;
                }
            }
            3 => {
                if let Some(file) = pick_file()? {
                    let midi = Confirm::new()
                        .with_prompt("¿Exportar también MIDI?")
                        .default(false)
                        .interact()?;
                    let force = Confirm::new()
                        .with_prompt("¿Sobrescribir la salida existente?")
                        .default(false)
                        .interact()?;
                    finish(commands::cmd_compose(
                        &file,
                        Path::new("output/music.wav"),
                        if midi {
                            Some(Path::new("output/music.mid"))
                        } else {
                            None
                        },
                        force,
                        &ctx,
                        false,
                        false,
                    ))?;
                }
            }
            4 => {
                if let Some(file) = pick_file()? {
                    finish(commands::cmd_play(&file, &ctx, false))?;
                }
            }
            5 => {
                edit_settings(&mut settings, &profile_label(&ctx, embedded))?;
                if embedded && Path::new("codetune.toml").is_file() {
                    embedded = false;
                    config_path = Some(PathBuf::from("codetune.toml"));
                }
                match load(config_path.as_deref(), embedded, &settings) {
                    Ok(next) => {
                        ctx = next;
                        ui::success("ajustes aplicados");
                    }
                    Err(err) => {
                        ui::failure(&format!("{err:#}"));
                        if !embedded {
                            embedded = true;
                            config_path = None;
                            match load(None, true, &settings) {
                                Ok(next) => {
                                    ctx = next;
                                    ui::hint("seguimos con el perfil embebido");
                                }
                                Err(err) => ui::failure(&format!("{err:#}")),
                            }
                        }
                    }
                }
                ui::pause()?;
            }
            6 => {
                show_help();
                ui::pause()?;
            }
            _ => break,
        }

        if util::is_canceled() {
            ui::failure("cancelado");
            break;
        }
    }

    println!();
    println!("{}", ui::dim("hasta luego · codetune"));
    Ok(())
}
