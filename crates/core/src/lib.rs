//! `codetune-core`: análisis léxico/estructural y motor de reglas de sonorización.
//!
//! El código fuente **nunca se ejecuta**: solo se lee como texto y se tokeniza.
//! Todas las funciones de resolución son puras y deterministas.

pub mod lang;
pub mod rules;
pub mod structure;
pub mod tokenizer;

pub use lang::Lang;
pub use rules::{
    load_rules, parse_rules, resolve, MatchSource, RuleError, RuleSet, SoundEvent, SoundSpec,
    CATEGORIES, PROFILE_CHIPTUNE, PROFILE_DEFAULT,
};
pub use structure::{analyze_structure, CodeStructure, FunctionInfo, Span, SpanKind};
pub use tokenizer::{tokenize, Token, TokenKind};

/// Límite de tamaño por defecto para leer código fuente (1 MiB).
pub const DEFAULT_MAX_INPUT_BYTES: u64 = 1024 * 1024;

/// Lee un archivo de código como texto, con límite de tamaño y sin ejecutarlo.
pub fn read_source(path: &std::path::Path, max_bytes: u64) -> Result<String, ReadSourceError> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        return Err(ReadSourceError::Symlink(path.to_path_buf()));
    }
    if !meta.is_file() {
        return Err(ReadSourceError::NotAFile(path.to_path_buf()));
    }
    if meta.len() > max_bytes {
        return Err(ReadSourceError::TooLarge {
            path: path.to_path_buf(),
            size: meta.len(),
            max: max_bytes,
        });
    }
    Ok(std::fs::read_to_string(path)?)
}

#[derive(Debug, thiserror::Error)]
pub enum ReadSourceError {
    #[error("la entrada no puede ser un symlink: {0}")]
    Symlink(std::path::PathBuf),
    #[error("la entrada no es un archivo regular: {0}")]
    NotAFile(std::path::PathBuf),
    #[error("el archivo supera el límite de {max} bytes ({size} bytes): {path}")]
    TooLarge {
        path: std::path::PathBuf,
        size: u64,
        max: u64,
    },
    #[error("no se pudo leer la entrada: {0}")]
    Io(#[from] std::io::Error),
}
