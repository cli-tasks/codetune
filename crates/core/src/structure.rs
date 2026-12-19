//! Análisis estructural heurístico a partir de tokens (sin ejecutar el código).
//!
//! Detecta funciones, bucles, condicionales y bloques por llaves o indentación.
//! Es el respaldo siempre disponible del modo léxico; `tree-sitter` podría
//! sustituirlo en el futuro sin cambiar esta API.

use crate::tokenizer::{Token, TokenKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpanKind {
    Block,
    Loop,
    Conditional,
    Function,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Span {
    pub kind: SpanKind,
    pub start_line: usize,
    pub end_line: usize,
    /// Profundidad de llaves/indentación en el punto de inicio.
    pub depth: usize,
    /// Etiqueta legible: nombre de función o palabra clave detectada.
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionInfo {
    pub name: String,
    pub start_line: usize,
    pub end_line: usize,
    pub depth: usize,
    pub is_entry: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CodeStructure {
    pub total_lines: usize,
    pub max_depth: usize,
    pub blocks: Vec<Span>,
    pub loops: Vec<Span>,
    pub conditionals: Vec<Span>,
    pub functions: Vec<FunctionInfo>,
}

impl CodeStructure {
    pub fn loop_at(&self, line: usize) -> Option<&Span> {
        self.loops
            .iter()
            .filter(|s| s.start_line <= line && line <= s.end_line)
            .max_by_key(|s| s.depth)
    }

    pub fn function_at(&self, line: usize) -> Option<&FunctionInfo> {
        self.functions
            .iter()
            .filter(|f| f.start_line <= line && line <= f.end_line)
            .max_by_key(|f| f.depth)
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
            && self.loops.is_empty()
            && self.conditionals.is_empty()
            && self.functions.is_empty()
    }
}

/// Analiza la estructura del código a partir de sus tokens.
pub fn analyze_structure(tokens: &[Token]) -> CodeStructure {
    let mut structure = CodeStructure {
        total_lines: tokens.iter().map(|t| t.line).max().unwrap_or(0),
        ..Default::default()
    };
    if tokens.is_empty() {
        return structure;
    }

    // Profundidad de llaves antes de cada token.
    let mut depth_before = vec![0usize; tokens.len()];
    let mut block_pairs: BTreeMap<usize, usize> = BTreeMap::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut depth = 0usize;
    for (i, token) in tokens.iter().enumerate() {
        depth_before[i] = depth;
        if token.kind == TokenKind::Delimiter {
            match token.text.as_str() {
                "{" => {
                    stack.push(i);
                    depth += 1;
                    structure.max_depth = structure.max_depth.max(depth);
                }
                "}" => {
                    if let Some(open) = stack.pop() {
                        block_pairs.insert(open, i);
                    }
                    depth = depth.saturating_sub(1);
                }
                _ => {}
            }
        }
    }

    // Bloques por llaves.
    for (&open, &close) in &block_pairs {
        structure.blocks.push(Span {
            kind: SpanKind::Block,
            start_line: tokens[open].line,
            end_line: tokens[close].line,
            depth: depth_before[open],
            label: "block".to_string(),
        });
    }

    // Indentación por línea (columna del primer token no nueva).
    let mut indent: BTreeMap<usize, usize> = BTreeMap::new();
    for token in tokens {
        if token.kind != TokenKind::Newline {
            indent
                .entry(token.line)
                .and_modify(|c| *c = (*c).min(token.column.saturating_sub(1)))
                .or_insert(token.column.saturating_sub(1));
        }
    }

    for (i, token) in tokens.iter().enumerate() {
        if token.kind != TokenKind::Keyword {
            continue;
        }
        let word = token.text.as_str();
        let (kind, label) = if matches!(word, "for" | "while" | "loop") {
            (Some(SpanKind::Loop), word.to_string())
        } else if matches!(word, "if" | "else" | "elif" | "switch" | "match") {
            (Some(SpanKind::Conditional), word.to_string())
        } else if matches!(word, "fn" | "def" | "function" | "func") {
            (Some(SpanKind::Function), word.to_string())
        } else {
            (None, String::new())
        };
        let Some(kind) = kind else { continue };

        let (end_line, function_name, is_entry) = if kind == SpanKind::Function {
            match next_identifier(tokens, i) {
                Some((name, idx)) => {
                    let (end, _) = find_span_end(tokens, idx, token.line, &indent, &block_pairs);
                    let is_entry = matches!(name.as_str(), "main" | "__main__" | "Main");
                    (end, Some(name), is_entry)
                }
                None => continue,
            }
        } else {
            let (end, _) = find_span_end(tokens, i, token.line, &indent, &block_pairs);
            (end, None, false)
        };

        let span = Span {
            kind,
            start_line: token.line,
            end_line,
            depth: depth_before[i],
            label,
        };
        match kind {
            SpanKind::Loop => structure.loops.push(span),
            SpanKind::Conditional => structure.conditionals.push(span),
            SpanKind::Function => {
                let name = function_name.unwrap_or_else(|| "<anon>".to_string());
                structure.functions.push(FunctionInfo {
                    name: name.clone(),
                    start_line: span.start_line,
                    end_line: span.end_line,
                    depth: span.depth,
                    is_entry,
                });
            }
            SpanKind::Block => {}
        }
    }

    // Orden estable y deduplicado por posición.
    structure
        .loops
        .sort_by_key(|s| (s.start_line, s.end_line, s.depth));
    structure
        .conditionals
        .sort_by_key(|s| (s.start_line, s.end_line, s.depth));
    structure
        .functions
        .sort_by_key(|f| (f.start_line, f.end_line, f.depth));
    structure
        .blocks
        .sort_by_key(|s| (s.start_line, s.end_line, s.depth));

    structure
}

fn next_identifier(tokens: &[Token], from: usize) -> Option<(String, usize)> {
    for (j, token) in tokens.iter().enumerate().skip(from + 1).take(8) {
        match token.kind {
            TokenKind::Identifier => return Some((token.text.clone(), j)),
            TokenKind::Keyword => continue,
            TokenKind::Newline => {
                if j > from + 1 {
                    return None;
                }
            }
            _ => return None,
        }
    }
    None
}

fn find_span_end(
    tokens: &[Token],
    marker_idx: usize,
    start_line: usize,
    indent: &BTreeMap<usize, usize>,
    block_pairs: &BTreeMap<usize, usize>,
) -> (usize, usize) {
    // Preferir un bloque de llaves cercano (misma línea o siguiente).
    let mut brace_open = None;
    for (j, token) in tokens.iter().enumerate().skip(marker_idx + 1).take(12) {
        if token.line > start_line + 1 {
            break;
        }
        if token.kind == TokenKind::Delimiter && token.text == "{" {
            brace_open = Some(j);
            break;
        }
        if token.kind == TokenKind::Newline && j > marker_idx + 1 {
            // continuar una línea más por si la llave va en la línea siguiente
        }
    }
    if let Some(open) = brace_open {
        if let Some(&close) = block_pairs.get(&open) {
            return (tokens[close].line, close);
        }
    }

    // Respaldo por indentación (Python y bloques sin llaves).
    let base_indent = indent.get(&start_line).copied().unwrap_or(0);
    let mut end_line = tokens.last().map(|t| t.line).unwrap_or(start_line);
    let mut end_idx = tokens.len().saturating_sub(1);
    let mut seen_next_line = false;
    for (j, token) in tokens.iter().enumerate().skip(marker_idx + 1) {
        if token.line <= start_line {
            continue;
        }
        if token.kind == TokenKind::Newline {
            seen_next_line = true;
            continue;
        }
        if seen_next_line {
            let line_indent = token.column.saturating_sub(1);
            if line_indent <= base_indent {
                end_line = token.line.saturating_sub(1).max(start_line);
                end_idx = j.saturating_sub(1);
                return (end_line, end_idx);
            }
            seen_next_line = false;
        }
    }
    (end_line, end_idx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Lang;
    use crate::tokenizer::tokenize;

    #[test]
    fn detects_rust_loops_conditionals_and_functions() {
        let src = r#"
fn helper(x: i32) -> i32 {
    if x > 0 {
        return x;
    }
    for i in 0..x {
        while i > 1 {
            println!("{}", i);
        }
    }
    x
}

fn main() {
    helper(3);
}
"#;
        let structure = analyze_structure(&tokenize(src, Lang::Rust));
        assert_eq!(structure.functions.len(), 2);
        assert!(structure
            .functions
            .iter()
            .any(|f| f.name == "main" && f.is_entry));
        assert!(structure.loops.len() >= 2);
        assert!(!structure.conditionals.is_empty());
        assert!(structure.max_depth >= 3);
        assert!(structure.function_at(4).is_some());
    }

    #[test]
    fn detects_python_function_by_indentation() {
        let src = "def f(x):\n    if x:\n        return 1\n    return 0\n\ndef g():\n    pass\n";
        let structure = analyze_structure(&tokenize(src, Lang::Python));
        assert_eq!(structure.functions.len(), 2);
        assert!(structure.functions.iter().any(|f| f.name == "f"));
        assert!(!structure.conditionals.is_empty());
    }

    #[test]
    fn empty_and_plain_code_do_not_panic() {
        assert!(analyze_structure(&[]).is_empty());
        let s = analyze_structure(&tokenize("x = 1\n", Lang::Generic));
        assert_eq!(s.functions.len(), 0);
        assert_eq!(s.loops.len(), 0);
    }
}
