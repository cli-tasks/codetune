//! Identificación de familias de lenguaje y palabras clave.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Familia léxica usada por el tokenizador y el analizador estructural.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Auto,
    Generic,
    #[serde(alias = "c-like", alias = "clike")]
    CLike,
    Python,
    Rust,
}

impl Lang {
    pub fn as_str(self) -> &'static str {
        match self {
            Lang::Auto => "auto",
            Lang::Generic => "generic",
            Lang::CLike => "clike",
            Lang::Python => "python",
            Lang::Rust => "rust",
        }
    }

    /// Resuelve `Auto` por extensión y, si no hay extensión conocida, por contenido.
    pub fn resolve(self, path: Option<&Path>, source: &str) -> Lang {
        if self != Lang::Auto {
            return self;
        }
        if let Some(path) = path {
            if let Some(lang) = Self::from_extension(path) {
                return lang;
            }
        }
        Self::detect(source)
    }

    pub fn from_extension(path: &Path) -> Option<Lang> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match ext.as_str() {
            "rs" => Lang::Rust,
            "py" | "pyi" => Lang::Python,
            "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "hh" | "java" | "js" | "mjs" | "cjs"
            | "ts" | "tsx" | "jsx" | "cs" | "go" | "kt" | "kts" | "swift" | "scala" | "php" => {
                Lang::CLike
            }
            "toml" | "json" | "yaml" | "yml" | "sh" | "bash" | "zsh" | "rb" | "lua" | "sql"
            | "md" | "txt" => Lang::Generic,
            _ => return None,
        })
    }

    /// Detección heurística por rasgos del texto.
    pub fn detect(source: &str) -> Lang {
        let sample = &source[..source.len().min(8192)];
        let rust_markers = ["fn ", "let mut ", "impl ", "use std::", "pub fn ", "-> "];
        if rust_markers.iter().any(|m| sample.contains(m)) {
            return Lang::Rust;
        }
        let python_markers = ["def ", "elif ", "import ", "None", "self.", "print("];
        let py_lines = sample
            .lines()
            .filter(|l| l.trim_start().starts_with('#'))
            .count();
        if python_markers.iter().any(|m| sample.contains(m)) || py_lines > 0 {
            return Lang::Python;
        }
        let c_markers = [
            "#include",
            "int main",
            "public class",
            "function ",
            "=>",
            "const ",
        ];
        if c_markers.iter().any(|m| sample.contains(m)) {
            return Lang::CLike;
        }
        Lang::Generic
    }

    pub fn keywords(self) -> &'static [&'static str] {
        match self {
            Lang::Auto | Lang::Generic => GENERIC_KEYWORDS,
            Lang::CLike => CLIKE_KEYWORDS,
            Lang::Python => PYTHON_KEYWORDS,
            Lang::Rust => RUST_KEYWORDS,
        }
    }

    /// `true` si el prefijo inicia un comentario de línea.
    pub fn starts_line_comment(self, source: &[char], i: usize) -> bool {
        match self {
            Lang::Python => source.get(i) == Some(&'#'),
            Lang::Rust | Lang::CLike => {
                source.get(i) == Some(&'/') && source.get(i + 1) == Some(&'/')
            }
            Lang::Auto | Lang::Generic => {
                (source.get(i) == Some(&'/') && source.get(i + 1) == Some(&'/'))
                    || source.get(i) == Some(&'#')
            }
        }
    }

    /// `true` si el prefijo inicia un comentario de bloque.
    pub fn starts_block_comment(self, source: &[char], i: usize) -> bool {
        !matches!(self, Lang::Python)
            && source.get(i) == Some(&'/')
            && source.get(i + 1) == Some(&'*')
    }
}

pub fn is_boolean_literal(word: &str) -> bool {
    matches!(word, "true" | "false" | "True" | "False" | "TRUE" | "FALSE")
}

pub fn is_null_literal(word: &str) -> bool {
    matches!(
        word,
        "null" | "nil" | "None" | "NULL" | "undefined" | "NoneType"
    )
}

pub const GENERIC_KEYWORDS: &[&str] = &[
    "and",
    "as",
    "async",
    "await",
    "begin",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "def",
    "default",
    "do",
    "elif",
    "else",
    "end",
    "enum",
    "except",
    "export",
    "extern",
    "false",
    "finally",
    "fn",
    "for",
    "from",
    "func",
    "function",
    "goto",
    "if",
    "impl",
    "import",
    "in",
    "interface",
    "let",
    "loop",
    "match",
    "mod",
    "module",
    "mut",
    "namespace",
    "new",
    "nil",
    "None",
    "not",
    "null",
    "or",
    "pass",
    "private",
    "protected",
    "pub",
    "public",
    "raise",
    "return",
    "self",
    "static",
    "struct",
    "switch",
    "throw",
    "trait",
    "true",
    "try",
    "type",
    "union",
    "use",
    "var",
    "virtual",
    "void",
    "while",
    "with",
    "yield",
    "true",
    "false",
];

pub const CLIKE_KEYWORDS: &[&str] = &[
    "abstract",
    "auto",
    "bool",
    "break",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "delete",
    "do",
    "double",
    "else",
    "enum",
    "extern",
    "false",
    "final",
    "finally",
    "float",
    "for",
    "friend",
    "goto",
    "if",
    "implements",
    "import",
    "inline",
    "instanceof",
    "int",
    "interface",
    "let",
    "long",
    "namespace",
    "new",
    "null",
    "operator",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "struct",
    "super",
    "switch",
    "template",
    "this",
    "throw",
    "true",
    "try",
    "typedef",
    "typename",
    "union",
    "unsigned",
    "using",
    "var",
    "virtual",
    "void",
    "volatile",
    "while",
    "function",
    "constexpr",
];

pub const PYTHON_KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "False", "finally", "for", "from", "global", "if", "import", "in", "is",
    "lambda", "None", "nonlocal", "not", "or", "pass", "raise", "return", "True", "try", "while",
    "with", "yield", "match", "case",
];

pub const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "yield", "union",
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn resolves_by_extension_and_content() {
        assert_eq!(
            Lang::from_extension(&PathBuf::from("a.rs")),
            Some(Lang::Rust)
        );
        assert_eq!(
            Lang::from_extension(&PathBuf::from("a.py")),
            Some(Lang::Python)
        );
        assert_eq!(
            Lang::from_extension(&PathBuf::from("a.go")),
            Some(Lang::CLike)
        );
        assert_eq!(Lang::detect("fn main() { let x = 1; }"), Lang::Rust);
        assert_eq!(Lang::detect("def f():\n    return None\n"), Lang::Python);
    }
}
