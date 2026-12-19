//! CLI de `codetune`.

mod commands;
mod config;
mod menu;
mod play;
mod ui;
mod util;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use codetune_core::Lang;
use std::io::IsTerminal;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "codetune",
    version,
    about = "Convierte código fuente en música instrumental determinista (sin voz).",
    long_about = "Convierte código fuente en música instrumental determinista (sin voz).\n\n\
Analiza el código como texto (nunca lo ejecuta) y lo traduce a eventos musicales\n\
en cuatro capas: sonidos puntuales, samples, bases (loops) y música completa.",
    after_help = "Ejemplos:\n  \
codetune menu\n  \
codetune analyze examples/reference.rs\n  \
codetune compose examples/reference.rs --duration 90s -o output/music.wav\n  \
codetune sample examples/reference.rs --group-by line\n  \
codetune rules scaffold --profile chiptune\n  \
codetune bench examples/reference.rs --max-ms 5000\n\n\
Códigos de salida: 0 éxito · 1 error · 2 uso incorrecto · 3 herramienta faltante · 130 cancelado."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// Archivo de configuración TOML/JSON (alias: --rules).
    #[arg(long, global = true, value_name = "FILE", alias = "rules")]
    config: Option<PathBuf>,

    /// Semilla explícita para reproducibilidad (sobrescribe la configuración).
    #[arg(long, global = true)]
    seed: Option<u64>,

    /// Salida JSON donde el comando lo soporte.
    #[arg(long, global = true)]
    json: bool,

    /// Desactiva la barra de progreso.
    #[arg(long, global = true)]
    no_progress: bool,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Analiza el código y muestra los eventos sonoros resueltos.
    Analyze {
        file: PathBuf,
        #[arg(long, value_enum, default_value = "auto")]
        lang: LangArg,
    },
    /// Valida o crea perfiles de reglas.
    Rules {
        #[command(subcommand)]
        cmd: RulesCmd,
    },
    /// Genera un WAV por evento o por línea.
    Sample {
        file: PathBuf,
        #[arg(short, long, default_value = "output/samples")]
        out: PathBuf,
        #[arg(long, value_enum, default_value = "event")]
        group_by: commands::GroupBy,
        #[arg(long)]
        force: bool,
        #[command(flatten)]
        music: MusicArgs,
    },
    /// Genera las bases (loops) por separado.
    Base {
        file: PathBuf,
        #[arg(short, long, default_value = "output/bases")]
        out: PathBuf,
        #[arg(long)]
        loop_bars: Option<u32>,
        #[arg(long)]
        force: bool,
        #[command(flatten)]
        music: MusicArgs,
    },
    /// Compone y renderiza la pieza completa (WAV y MIDI opcional).
    Compose {
        file: PathBuf,
        #[arg(short, long, default_value = "output/music.wav")]
        out: PathBuf,
        #[arg(long)]
        midi: Option<PathBuf>,
        #[arg(long)]
        force: bool,
        #[command(flatten)]
        music: MusicArgs,
    },
    /// Reproduce en vivo (requiere compilar con --features live).
    Play {
        file: PathBuf,
        #[command(flatten)]
        music: MusicArgs,
    },
    /// Ejecuta el caso de referencia y verifica el presupuesto de rendimiento.
    Bench {
        #[arg(default_value = "examples/reference.rs")]
        file: PathBuf,
        /// Límite de tiempo en ms (0 = sin límite).
        #[arg(long, default_value_t = 5000)]
        max_ms: u64,
        /// Límite de pico RSS en KiB (0 = sin límite).
        #[arg(long, default_value_t = 262_144)]
        max_rss_kb: u64,
        #[command(flatten)]
        music: MusicArgs,
    },
    /// Abre el menú interactivo.
    Menu,
}

#[derive(Debug, Subcommand)]
enum RulesCmd {
    /// Valida el archivo de reglas sin generar nada.
    Check,
    /// Escribe un perfil de reglas incluido en el binario.
    Scaffold {
        #[arg(long, default_value = "default")]
        profile: String,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        force: bool,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum LangArg {
    Auto,
    Generic,
    Clike,
    Python,
    Rust,
}

impl From<LangArg> for Lang {
    fn from(value: LangArg) -> Self {
        match value {
            LangArg::Auto => Lang::Auto,
            LangArg::Generic => Lang::Generic,
            LangArg::Clike => Lang::CLike,
            LangArg::Python => Lang::Python,
            LangArg::Rust => Lang::Rust,
        }
    }
}

#[derive(Debug, Default, clap::Args)]
struct MusicArgs {
    #[arg(long)]
    key: Option<String>,
    #[arg(long)]
    scale: Option<String>,
    #[arg(long)]
    tempo: Option<u32>,
    #[arg(long)]
    sample_rate: Option<u32>,
    /// Duración objetivo: 90, 90s, 1m30s, 1.5m.
    #[arg(long)]
    duration: Option<String>,
}

impl MusicArgs {
    fn overrides(&self) -> Result<config::MusicOverrides> {
        let duration_secs = match self.duration.as_deref() {
            Some(raw) => {
                let value = util::parse_duration(raw)?;
                if !(1.0..=3600.0).contains(&value) {
                    anyhow::bail!("la duración debe estar entre 1s y 1h (recibido: {raw})");
                }
                Some(value)
            }
            None => None,
        };
        Ok(config::MusicOverrides {
            key: self.key.clone(),
            scale: self.scale.clone(),
            tempo: self.tempo,
            sample_rate: self.sample_rate,
            duration_secs,
        })
    }
}

fn main() {
    util::install_ctrlc();
    let cli = Cli::parse();
    let code = match run(cli) {
        Ok(()) => 0,
        Err(err) => {
            if err.downcast_ref::<util::Canceled>().is_some() {
                eprintln!("cancelado");
                130
            } else if let Some(exit) = err.downcast_ref::<util::ExitError>() {
                eprintln!("error: {}", exit.message);
                exit.code
            } else {
                eprintln!("error: {err:#}");
                1
            }
        }
    };
    std::process::exit(code);
}

fn run(cli: Cli) -> Result<()> {
    let Cli {
        command,
        config,
        seed,
        json,
        no_progress,
    } = cli;

    let command = match command {
        Some(Command::Menu) => None,
        Some(Command::Rules { cmd }) => match cmd {
            RulesCmd::Scaffold {
                profile,
                out,
                force,
            } => return commands::cmd_rules_scaffold(&profile, out.as_deref(), force),
            RulesCmd::Check => {
                let ctx = config::load_context(config.as_deref(), seed, &Default::default())?;
                return commands::cmd_rules_check(&ctx, json);
            }
        },
        other => other,
    };

    let Some(command) = command else {
        if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
            return menu::run_menu(config.as_deref(), seed);
        }
        let mut cmd = Cli::command();
        cmd.print_help()?;
        println!();
        return Ok(());
    };

    let overrides = match &command {
        Command::Sample { music, .. }
        | Command::Base { music, .. }
        | Command::Compose { music, .. }
        | Command::Play { music, .. }
        | Command::Bench { music, .. } => music.overrides()?,
        _ => Default::default(),
    };
    let ctx = config::load_context(config.as_deref(), seed, &overrides)?;

    match command {
        Command::Analyze { file, lang } => commands::cmd_analyze(&file, lang.into(), &ctx, json),
        Command::Sample {
            file,
            out,
            group_by,
            force,
            ..
        } => commands::cmd_sample(&file, &out, group_by, force, &ctx, no_progress),
        Command::Base {
            file,
            out,
            loop_bars,
            force,
            ..
        } => commands::cmd_base(&file, &out, force, loop_bars, &ctx, no_progress),
        Command::Compose {
            file,
            out,
            midi,
            force,
            ..
        } => commands::cmd_compose(&file, &out, midi.as_deref(), force, &ctx, no_progress, json),
        Command::Play { file, .. } => commands::cmd_play(&file, &ctx, no_progress),
        Command::Bench {
            file,
            max_ms,
            max_rss_kb,
            ..
        } => commands::cmd_bench(
            &file,
            &ctx,
            if max_ms == 0 { None } else { Some(max_ms) },
            if max_rss_kb == 0 {
                None
            } else {
                Some(max_rss_kb)
            },
            json,
        ),
        Command::Rules { .. } | Command::Menu => unreachable!("ya tratados arriba"),
    }
}
