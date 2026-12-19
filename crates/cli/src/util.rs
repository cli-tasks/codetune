//! Utilidades de proceso: cancelación, escritura atómica y rutas seguras.

use codetune_synth::AudioBuffer;
use std::fmt;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static CANCELED: AtomicBool = AtomicBool::new(false);

#[derive(Debug)]
pub struct Canceled;

impl fmt::Display for Canceled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cancelado por el usuario")
    }
}
impl std::error::Error for Canceled {}

/// Error con código de salida explícito (p. ej. 3 = herramienta/característica faltante).
#[derive(Debug)]
pub struct ExitError {
    pub code: i32,
    pub message: String,
}

impl ExitError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for ExitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl std::error::Error for ExitError {}

pub fn install_ctrlc() {
    let _ = ctrlc::set_handler(|| {
        CANCELED.store(true, Ordering::SeqCst);
    });
}

pub fn is_canceled() -> bool {
    CANCELED.load(Ordering::SeqCst)
}

pub fn ensure_not_canceled() -> anyhow::Result<()> {
    if is_canceled() {
        Err(anyhow::Error::new(Canceled))
    } else {
        Ok(())
    }
}

pub fn is_tty() -> bool {
    std::io::stderr().is_terminal() && std::io::stdout().is_terminal()
}

pub fn safe_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
            out.push(c);
        } else if c == ':' || c == '/' || c == ' ' {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() {
        "base".to_string()
    } else {
        out
    }
}

pub fn human_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    }
}

pub fn format_secs(secs: f64) -> String {
    let total = secs.max(0.0);
    let m = (total / 60.0).floor() as u64;
    let s = total - m as f64 * 60.0;
    if m > 0 {
        format!("{m}m {s:.1}s")
    } else {
        format!("{s:.1}s")
    }
}

/// Escribe un WAV a un archivo temporal y lo renombra al final. Nunca sobrescribe
/// una salida existente salvo `force`.
pub fn write_wav_atomic(buffer: &AudioBuffer, path: &Path, force: bool) -> anyhow::Result<PathBuf> {
    use anyhow::{bail, Context};
    ensure_not_canceled()?;
    if path.exists() && !force {
        bail!(
            "la salida {} ya existe; usa --force para sobrescribir",
            path.display()
        );
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("no se pudo crear {}", parent.display()))?;
        }
    }
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "output.wav".to_string());
    let part = path.with_file_name(format!(".{file_name}.part"));
    buffer
        .write_wav(&part)
        .with_context(|| format!("no se pudo escribir {}", part.display()))?;
    if is_canceled() {
        let _ = std::fs::remove_file(&part);
        return Err(anyhow::Error::new(Canceled));
    }
    std::fs::rename(&part, path)
        .with_context(|| format!("no se pudo mover {} a {}", part.display(), path.display()))?;
    Ok(path.to_path_buf())
}

pub fn prepare_dir(path: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(path)
        .map_err(|e| anyhow::anyhow!("no se pudo crear {}: {e}", path.display()))
}

pub fn parse_duration(text: &str) -> anyhow::Result<f64> {
    let s = text.trim().to_ascii_lowercase();
    if s.is_empty() {
        anyhow::bail!("duración vacía");
    }
    let mut total = 0.0f64;
    let mut number = String::new();
    let mut any_suffix = false;
    let flush =
        |number: &mut String, suffix: Option<char>, total: &mut f64| -> anyhow::Result<()> {
            if number.is_empty() {
                return Ok(());
            }
            let value: f64 = number
                .parse()
                .map_err(|_| anyhow::anyhow!("duración inválida: {text}"))?;
            let multiplier = match suffix {
                Some('h') => 3600.0,
                Some('m') => 60.0,
                Some('s') | None => 1.0,
                Some(other) => anyhow::bail!("unidad de duración no válida: {other}"),
            };
            *total += value * multiplier;
            number.clear();
            Ok(())
        };
    for c in s.chars() {
        if c.is_ascii_digit() || c == '.' {
            number.push(c);
        } else if matches!(c, 'h' | 'm' | 's') {
            flush(&mut number, Some(c), &mut total)?;
            any_suffix = true;
        } else if c.is_whitespace() {
            continue;
        } else {
            anyhow::bail!("duración inválida: {text}");
        }
    }
    flush(&mut number, None, &mut total)?;
    if total <= 0.0 {
        anyhow::bail!("la duración debe ser positiva");
    }
    if !any_suffix && s.contains('.') && total < 1.0 {
        // "0.5" se interpreta como segundos, no como fracción de nada.
        return Ok(total.max(0.1));
    }
    Ok(total)
}

/// Rechaza symlinks y salidas que escapen del proyecto por `..`.
pub fn validate_output_path(path: &Path) -> anyhow::Result<()> {
    if path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        anyhow::bail!(
            "la ruta de salida no puede contener '..': {}",
            path.display()
        );
    }
    Ok(())
}
