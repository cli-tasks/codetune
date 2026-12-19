//! Tokenizador léxico ligero, independiente del lenguaje y sin ejecutar el código.

use crate::lang::{is_boolean_literal, is_null_literal, Lang};
use serde::{Deserialize, Serialize};

/// Categoría léxica de un token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "lowercase")]
pub enum TokenKind {
    Keyword,
    Identifier,
    Operator,
    Number,
    String,
    Bool,
    Null,
    Comment,
    Delimiter,
    Newline,
}

impl TokenKind {
    pub fn group(self) -> &'static str {
        match self {
            TokenKind::Keyword => "keyword",
            TokenKind::Identifier => "identifier",
            TokenKind::Operator => "operator",
            TokenKind::Number | TokenKind::String | TokenKind::Bool | TokenKind::Null => "literal",
            TokenKind::Comment => "comment",
            TokenKind::Delimiter => "delimiter",
            TokenKind::Newline => "newline",
        }
    }

    /// Clave de categoría usada en `[by_term]` y `[defaults]`.
    pub fn category(self) -> &'static str {
        match self {
            TokenKind::Number => "literal:number",
            TokenKind::String => "literal:string",
            TokenKind::Bool => "literal:bool",
            TokenKind::Null => "literal:null",
            other => other.group(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Token {
    pub kind: TokenKind,
    pub text: String,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(kind: TokenKind, text: impl Into<String>, line: usize, column: usize) -> Self {
        Self {
            kind,
            text: text.into(),
            line,
            column,
        }
    }

    /// Claves que el motor prueba en `[by_term]`, de la más específica a la más general.
    pub fn term_keys(&self) -> Vec<String> {
        let mut keys = Vec::with_capacity(3);
        match self.kind {
            TokenKind::Keyword => keys.push(format!("keyword:{}", self.text)),
            TokenKind::Operator => keys.push(format!("operator:{}", self.text)),
            TokenKind::Delimiter => keys.push(format!("delimiter:{}", self.text)),
            _ => {}
        }
        keys.push(self.kind.category().to_string());
        if self.kind.group() != self.kind.category() {
            keys.push(self.kind.group().to_string());
        }
        keys
    }
}

const DELIMITERS: &[char] = &['{', '}', '(', ')', '[', ']'];
const SINGLE_OPERATORS: &[char] = &[
    '+', '-', '*', '/', '%', '=', '<', '>', '!', '&', '|', '^', '~', '?', ':', '.', '@', ',', ';',
    '\\',
];

const MULTI_OPERATORS: &[&str] = &[
    "..=", "...", "===", "!==", "<<=", ">>=", "**=", "&&=", "||=", "=>", "->", "::", "==", "!=",
    "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "**", "<<", ">>", "..", "??", "?.", "?:",
    "|>", "<-", "->", "++", "--",
];

/// Tokeniza el texto como léxico puro. Nunca interpreta ni evalúa el contenido.
pub fn tokenize(source: &str, lang: Lang) -> Vec<Token> {
    let lang = if lang == Lang::Auto {
        Lang::detect(source)
    } else {
        lang
    };
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut col = 1usize;

    while i < chars.len() {
        let c = chars[i];

        if c == '\n' {
            tokens.push(Token::new(TokenKind::Newline, "\n", line, col));
            i += 1;
            line += 1;
            col = 1;
            continue;
        }
        if c == '\r' {
            i += 1;
            continue;
        }
        if c == ' ' || c == '\t' || c == '\u{000C}' {
            i += 1;
            col += 1;
            continue;
        }

        if lang.starts_line_comment(&chars, i) {
            let start_line = line;
            let start_col = col;
            let mut text = String::new();
            while i < chars.len() && chars[i] != '\n' {
                text.push(chars[i]);
                i += 1;
                col += 1;
            }
            tokens.push(Token::new(TokenKind::Comment, text, start_line, start_col));
            continue;
        }

        if lang.starts_block_comment(&chars, i) {
            let start_line = line;
            let start_col = col;
            let mut text = String::new();
            let mut depth = 0usize;
            while i < chars.len() {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    text.push('/');
                    text.push('*');
                    i += 2;
                    col += 2;
                    continue;
                }
                if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth = depth.saturating_sub(1);
                    text.push('*');
                    text.push('/');
                    i += 2;
                    col += 2;
                    if depth == 0 {
                        break;
                    }
                    continue;
                }
                let ch = chars[i];
                text.push(ch);
                i += 1;
                if ch == '\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
            }
            tokens.push(Token::new(TokenKind::Comment, text, start_line, start_col));
            continue;
        }

        if lang == Lang::Rust && c == 'r' {
            if let Some((text, next, lines, new_col)) = try_scan_raw_string(&chars, i, line, col) {
                tokens.push(Token::new(TokenKind::String, text, line, col));
                i = next;
                line = lines;
                col = new_col;
                continue;
            }
        }

        if c == '"' || c == '\'' || c == '`' {
            let start_line = line;
            let start_col = col;
            let (text, next, lines, new_col) = scan_string(&chars, i, line, col, lang);
            tokens.push(Token::new(TokenKind::String, text, start_line, start_col));
            i = next;
            line = lines;
            col = new_col;
            continue;
        }

        if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit()))
        {
            let start_line = line;
            let start_col = col;
            let (text, next) = scan_number(&chars, i);
            let consumed = next - i;
            tokens.push(Token::new(TokenKind::Number, text, start_line, start_col));
            i = next;
            col += consumed;
            continue;
        }

        if is_ident_start(c) {
            let start_line = line;
            let start_col = col;
            let mut text = String::new();
            while i < chars.len() && is_ident_continue(chars[i]) {
                text.push(chars[i]);
                i += 1;
                col += 1;
            }
            let kind = if is_boolean_literal(&text) {
                TokenKind::Bool
            } else if is_null_literal(&text) {
                TokenKind::Null
            } else if lang.keywords().contains(&text.as_str()) {
                TokenKind::Keyword
            } else {
                TokenKind::Identifier
            };
            tokens.push(Token::new(kind, text, start_line, start_col));
            continue;
        }

        if DELIMITERS.contains(&c) {
            tokens.push(Token::new(TokenKind::Delimiter, c.to_string(), line, col));
            i += 1;
            col += 1;
            continue;
        }

        let mut matched = None;
        for op in MULTI_OPERATORS {
            if starts_with_at(&chars, i, op) {
                matched = Some(*op);
                break;
            }
        }
        if let Some(op) = matched {
            let len = op.chars().count();
            tokens.push(Token::new(TokenKind::Operator, op, line, col));
            i += len;
            col += len;
            continue;
        }

        if SINGLE_OPERATORS.contains(&c) {
            tokens.push(Token::new(TokenKind::Operator, c.to_string(), line, col));
            i += 1;
            col += 1;
            continue;
        }

        // Carácter no clasificado: se conserva como operador para que nada se pierda.
        tokens.push(Token::new(TokenKind::Operator, c.to_string(), line, col));
        i += 1;
        col += 1;
    }

    tokens
}

fn starts_with_at(chars: &[char], i: usize, pattern: &str) -> bool {
    let mut j = i;
    for pc in pattern.chars() {
        if chars.get(j) != Some(&pc) {
            return false;
        }
        j += 1;
    }
    true
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '$'
}

fn is_ident_continue(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

fn scan_number(chars: &[char], start: usize) -> (String, usize) {
    let mut i = start;
    let mut text = String::new();

    if chars[i] == '0' && matches!(chars.get(i + 1), Some('x' | 'X' | 'b' | 'B' | 'o' | 'O')) {
        text.push(chars[i]);
        text.push(chars[i + 1]);
        i += 2;
        while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
            text.push(chars[i]);
            i += 1;
        }
        return (text, i);
    }

    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '_') {
        text.push(chars[i]);
        i += 1;
    }
    if chars.get(i) == Some(&'.') && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
        text.push('.');
        i += 1;
        while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '_') {
            text.push(chars[i]);
            i += 1;
        }
    }
    if matches!(chars.get(i), Some('e' | 'E')) {
        let mut j = i + 1;
        if matches!(chars.get(j), Some('+' | '-')) {
            j += 1;
        }
        if chars.get(j).is_some_and(|c| c.is_ascii_digit()) {
            text.push(chars[i]);
            i += 1;
            if matches!(chars.get(i), Some('+' | '-')) {
                text.push(chars[i]);
                i += 1;
            }
            while i < chars.len() && chars[i].is_ascii_digit() {
                text.push(chars[i]);
                i += 1;
            }
        }
    }
    // Sufijos típicos: 1u32, 1.0f64, 10L, 0.5f (máximo 4 caracteres).
    let mut suffix = 0usize;
    while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') && suffix < 4 {
        text.push(chars[i]);
        i += 1;
        suffix += 1;
    }
    (text, i)
}

fn scan_string(
    chars: &[char],
    start: usize,
    mut line: usize,
    mut col: usize,
    lang: Lang,
) -> (String, usize, usize, usize) {
    let quote = chars[start];
    let triple = lang == Lang::Python
        && chars.get(start + 1) == Some(&quote)
        && chars.get(start + 2) == Some(&quote);
    let delim_len = if triple { 3 } else { 1 };
    let mut text = String::new();
    let mut i = start;
    for _ in 0..delim_len {
        text.push(chars[i]);
        i += 1;
        col += 1;
    }
    while i < chars.len() {
        if chars[i] == '\\' {
            text.push(chars[i]);
            i += 1;
            col += 1;
            if let Some(&escaped) = chars.get(i) {
                text.push(escaped);
                i += 1;
                if escaped == '\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
            }
            continue;
        }
        if triple {
            if chars[i] == quote
                && chars.get(i + 1) == Some(&quote)
                && chars.get(i + 2) == Some(&quote)
            {
                for _ in 0..3 {
                    text.push(chars[i]);
                    i += 1;
                    col += 1;
                }
                break;
            }
        } else if chars[i] == quote {
            text.push(chars[i]);
            i += 1;
            col += 1;
            break;
        }
        let ch = chars[i];
        text.push(ch);
        i += 1;
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (text, i, line, col)
}

fn try_scan_raw_string(
    chars: &[char],
    start: usize,
    mut line: usize,
    mut col: usize,
) -> Option<(String, usize, usize, usize)> {
    let mut i = start + 1;
    let mut hashes = 0usize;
    while chars.get(i) == Some(&'#') {
        hashes += 1;
        i += 1;
    }
    if chars.get(i) != Some(&'"') {
        return None;
    }
    let mut text = chars[start..=i].iter().collect::<String>();
    let consumed_prefix = i - start + 1;
    i += 1;
    col += consumed_prefix;

    loop {
        if i >= chars.len() {
            break;
        }
        if chars[i] == '"' {
            let mut ok = true;
            for k in 1..=hashes {
                if chars.get(i + k) != Some(&'#') {
                    ok = false;
                    break;
                }
            }
            if ok {
                let total = 1 + hashes;
                for _ in 0..total {
                    text.push(chars[i]);
                    i += 1;
                }
                col += total;
                break;
            }
        }
        let ch = chars[i];
        text.push(ch);
        i += 1;
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    Some((text, i, line, col))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str, lang: Lang) -> Vec<TokenKind> {
        tokenize(source, lang).into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn tokenizes_rust_family_with_nested_comments_and_raw_strings() {
        let src = r##"
fn main() {
    /* nivel /* anidado */ sigue */
    let s = r#"texto "con comillas" # interno"#;
    let n = 1_000u32;
    if n > 2 { println!("ok"); }
}
"##;
        let tokens = tokenize(src, Lang::Rust);
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::Keyword && t.text == "fn"));
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::Number && t.text == "1_000u32"));
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::String && t.text.contains("interno")));
        let comment = tokens
            .iter()
            .find(|t| t.kind == TokenKind::Comment)
            .unwrap();
        assert!(comment.text.contains("sigue"));
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::Delimiter && t.text == "{"));
    }

    #[test]
    fn tokenizes_python_indentation_strings_and_comments() {
        let src = "def f(x):\n    # comentario\n    return \"a\\\"b\" + str(x)\n";
        let tokens = tokenize(src, Lang::Python);
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::Keyword && t.text == "def"));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Comment));
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::Keyword && t.text == "return"));
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::String && t.text == "\"a\\\"b\""));
        assert_eq!(
            tokens
                .iter()
                .filter(|t| t.kind == TokenKind::Newline)
                .count(),
            3
        );
    }

    #[test]
    fn tokenizes_c_like_operators_multichar_and_literals() {
        let src = "int main(void) { if (x >= 0x1F && y != 2.5e-3f) return true; }";
        let tokens = tokenize(src, Lang::CLike);
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::Operator && t.text == ">="));
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::Operator && t.text == "&&"));
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::Number && t.text == "0x1F"));
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::Number && t.text == "2.5e-3f"));
        assert!(tokens
            .iter()
            .any(|t| t.kind == TokenKind::Bool && t.text == "true"));
    }

    #[test]
    fn line_and_column_track_after_multiline_comment() {
        let tokens = tokenize("/* a\nb */\nlet x = 1;", Lang::Rust);
        let let_token = tokens.iter().find(|t| t.text == "let").unwrap();
        assert_eq!((let_token.line, let_token.column), (3, 1));
    }

    #[test]
    fn no_panic_on_arbitrary_bytes() {
        let src = "π = 'cadena sin cerrar\n/* comentario sin cerrar";
        let _ = tokenize(src, Lang::Generic);
        let kinds = kinds("", Lang::Generic);
        assert!(kinds.is_empty());
    }
}
