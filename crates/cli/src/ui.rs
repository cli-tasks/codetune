//! Presentación de terminal: banner, secciones y estilos con color opcional.
//!
//! El color se desactiva automáticamente cuando la salida no es un TTY, cuando
//! `TERM=dumb` o cuando el usuario define `NO_COLOR` (https://no-color.org/).

use anyhow::Result;
use console::{Style, Term};
use std::sync::OnceLock;

fn color_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var_os("NO_COLOR").is_none()
            && std::env::var("TERM").map(|t| t != "dumb").unwrap_or(true)
            && console::colors_enabled()
    })
}

fn paint(style: Style, text: &str) -> String {
    if color_enabled() {
        style.apply_to(text).to_string()
    } else {
        text.to_string()
    }
}

pub fn bold(text: &str) -> String {
    paint(Style::new().bold(), text)
}

pub fn dim(text: &str) -> String {
    paint(Style::new().dim(), text)
}

pub fn accent(text: &str) -> String {
    paint(Style::new().cyan().bold(), text)
}

pub fn ok(text: &str) -> String {
    paint(Style::new().green().bold(), text)
}

pub fn bad(text: &str) -> String {
    paint(Style::new().red().bold(), text)
}

/// Ancho útil para reglas y cajas (máx. 78 columnas).
fn width() -> usize {
    let (_, cols) = Term::stdout().size();
    (cols as usize).clamp(44, 78)
}

fn rule() -> String {
    "─".repeat(width())
}

pub fn banner() {
    let version = env!("CARGO_PKG_VERSION");
    println!();
    println!("{}", dim(&rule()));
    println!(
        "  {}  {}",
        accent("◆ codetune"),
        dim(&format!("v{version}"))
    );
    println!(
        "  {}",
        bold("código fuente → música instrumental determinista (sin voz)")
    );
    println!("{}", dim(&rule()));
}

pub fn section(title: &str) {
    println!();
    println!("{} {}", accent("▸"), bold(title));
}

/// Línea de estado con la configuración musical efectiva.
pub fn status(
    key: &str,
    scale: &str,
    tempo: u32,
    sample_rate: u32,
    seed: u64,
    duration: Option<f64>,
    profile: &str,
) {
    println!();
    println!(
        "  {} {}   {} {}   {} {} BPM",
        dim("tonalidad"),
        accent(key),
        dim("escala"),
        accent(scale),
        dim("tempo"),
        accent(&tempo.to_string())
    );
    println!(
        "  {} {} Hz   {} {}   {} {}",
        dim("frecuencia"),
        accent(&sample_rate.to_string()),
        dim("semilla"),
        accent(&seed.to_string()),
        dim("duración"),
        accent(
            &duration
                .map(crate::util::format_secs)
                .unwrap_or_else(|| "pasada completa".into())
        )
    );
    println!("  {} {}", dim("perfil"), accent(profile));
    println!("{}", dim(&rule()));
}

pub fn hint(text: &str) {
    println!("  {}", dim(text));
}

pub fn bullet(label: &str, value: &str) {
    println!("  {} {} {}", accent("•"), bold(label), value);
}

pub fn success(text: &str) {
    println!("{} {}", ok("✔"), text);
}

pub fn failure(text: &str) {
    eprintln!("{} {}", bad("✖"), text);
}

/// Espera a que el usuario pulse Enter para volver al menú.
pub fn pause() -> Result<()> {
    println!();
    dialoguer::Input::<String>::new()
        .with_prompt(dim("Enter para volver al menú"))
        .allow_empty(true)
        .interact_text()?;
    Ok(())
}
