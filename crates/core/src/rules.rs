//! Motor de reglas de sonorización con prioridad valor → término → defecto.

use crate::tokenizer::{Token, TokenKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use thiserror::Error;

pub const PROFILE_DEFAULT: &str = include_str!("../assets/default.toml");
pub const PROFILE_CHIPTUNE: &str = include_str!("../assets/chiptune.toml");

/// Especificación abstracta de sonido. Las capas posteriores interpretan `timbre`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SoundSpec {
    #[serde(default = "half")]
    pub pitch: f32,
    #[serde(default = "quarter")]
    pub duration: f32,
    #[serde(default = "default_velocity")]
    pub velocity: f32,
    #[serde(default = "lead_timbre")]
    pub timbre: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn half() -> f32 {
    0.5
}
fn quarter() -> f32 {
    0.25
}
fn default_velocity() -> f32 {
    0.6
}
fn lead_timbre() -> String {
    "lead".to_string()
}

/// Origen de la regla que ganó para un token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MatchSource {
    Value,
    Term,
    Default,
    Builtin,
}

/// Evento sonoro abstracto resuelto para un token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundEvent {
    pub index: usize,
    pub text: String,
    pub category: String,
    pub line: usize,
    pub column: usize,
    pub pitch_hint: f32,
    pub duration_hint: f32,
    pub velocity_hint: f32,
    pub timbre_hint: String,
    pub tags: Vec<String>,
    pub source: MatchSource,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct RuleSet {
    /// Coincidencia por texto literal exacto (máxima prioridad).
    #[serde(default)]
    pub by_value: BTreeMap<String, SoundSpec>,
    /// Coincidencia por término/categoría: `keyword:if`, `operator:+`, `literal:number`.
    #[serde(default)]
    pub by_term: BTreeMap<String, SoundSpec>,
    /// Defectos por categoría o grupo (`literal`) que reemplazan al builtin.
    #[serde(default)]
    pub defaults: BTreeMap<String, SoundSpec>,
}

#[derive(Debug, Error)]
pub enum RuleError {
    #[error("E_RULE_SCHEMA: {0}")]
    Schema(String),
    #[error("E_DUPLICATE_RULE: {0}")]
    Duplicate(String),
    #[error("E_UNKNOWN_CATEGORY: {0}")]
    UnknownCategory(String),
    #[error("E_IO: {0}")]
    Io(#[from] std::io::Error),
}

impl RuleError {
    pub fn code(&self) -> &'static str {
        match self {
            RuleError::Schema(_) => "E_RULE_SCHEMA",
            RuleError::Duplicate(_) => "E_DUPLICATE_RULE",
            RuleError::UnknownCategory(_) => "E_UNKNOWN_CATEGORY",
            RuleError::Io(_) => "E_IO",
        }
    }
}

pub const CATEGORIES: &[&str] = &[
    "keyword",
    "identifier",
    "operator",
    "literal:number",
    "literal:string",
    "literal:bool",
    "literal:null",
    "comment",
    "delimiter",
    "newline",
];

const TERM_PREFIXES: &[&str] = &["keyword", "operator", "delimiter", "literal"];

fn builtin_specs() -> BTreeMap<&'static str, SoundSpec> {
    let mut m = BTreeMap::new();
    m.insert(
        "keyword",
        SoundSpec {
            pitch: 0.66,
            duration: 0.35,
            velocity: 0.82,
            timbre: "lead".into(),
            tags: vec!["keyword".into()],
        },
    );
    m.insert(
        "identifier",
        SoundSpec {
            pitch: 0.44,
            duration: 0.3,
            velocity: 0.56,
            timbre: "pluck".into(),
            tags: vec!["identifier".into()],
        },
    );
    m.insert(
        "operator",
        SoundSpec {
            pitch: 0.3,
            duration: 0.18,
            velocity: 0.62,
            timbre: "pluck".into(),
            tags: vec!["operator".into()],
        },
    );
    m.insert(
        "literal:number",
        SoundSpec {
            pitch: 0.76,
            duration: 0.25,
            velocity: 0.68,
            timbre: "lead".into(),
            tags: vec!["number".into()],
        },
    );
    m.insert(
        "literal:string",
        SoundSpec {
            pitch: 0.86,
            duration: 0.5,
            velocity: 0.54,
            timbre: "pad".into(),
            tags: vec!["string".into()],
        },
    );
    m.insert(
        "literal:bool",
        SoundSpec {
            pitch: 0.92,
            duration: 0.2,
            velocity: 0.72,
            timbre: "lead".into(),
            tags: vec!["bool".into()],
        },
    );
    m.insert(
        "literal:null",
        SoundSpec {
            pitch: 0.18,
            duration: 0.4,
            velocity: 0.4,
            timbre: "pad".into(),
            tags: vec!["null".into()],
        },
    );
    m.insert(
        "comment",
        SoundSpec {
            pitch: 0.1,
            duration: 0.6,
            velocity: 0.25,
            timbre: "pad".into(),
            tags: vec!["comment".into()],
        },
    );
    m.insert(
        "delimiter",
        SoundSpec {
            pitch: 0.5,
            duration: 0.14,
            velocity: 0.46,
            timbre: "pluck".into(),
            tags: vec!["delimiter".into()],
        },
    );
    m.insert(
        "newline",
        SoundSpec {
            pitch: 0.4,
            duration: 0.4,
            velocity: 0.14,
            timbre: "pad".into(),
            tags: vec!["newline".into()],
        },
    );
    m
}

impl RuleSet {
    /// Conjunto sin reglas de usuario: todo resuelve al builtin.
    pub fn builtin() -> Self {
        Self::default()
    }

    /// Valida que exista un defecto resoluble para toda categoría conocida y
    /// que las claves de `by_term`/`defaults` pertenezcan a categorías válidas.
    pub fn validate(&self) -> Result<(), RuleError> {
        for (key, spec) in &self.by_value {
            if key.trim().is_empty() {
                return Err(RuleError::Schema("clave vacía en [by_value]".to_string()));
            }
            validate_spec(spec, &format!("by_value.{key}"))?;
        }
        for (key, spec) in &self.by_term {
            validate_term_key(key)?;
            validate_spec(spec, &format!("by_term.{key}"))?;
        }
        for (key, spec) in &self.defaults {
            validate_default_key(key)?;
            validate_spec(spec, &format!("defaults.{key}"))?;
        }
        for category in CATEGORIES {
            if self.default_for(category, None).is_none() {
                return Err(RuleError::Schema(format!(
                    "falta un valor por defecto para la categoría {category}"
                )));
            }
        }
        Ok(())
    }

    pub fn default_for(&self, category: &str, kind: Option<TokenKind>) -> Option<SoundSpec> {
        if let Some(spec) = self.defaults.get(category) {
            return Some(spec.clone());
        }
        let group = kind
            .map(|k| k.group())
            .or_else(|| category.split_once(':').map(|(group, _)| group));
        if let Some(group) = group {
            if let Some(spec) = self.defaults.get(group) {
                return Some(spec.clone());
            }
        }
        builtin_specs().get(category).cloned()
    }

    /// Escribe un perfil de reglas incluido en el binario.
    pub fn profile_source(name: &str) -> Option<&'static str> {
        match name {
            "default" | "codetune" => Some(PROFILE_DEFAULT),
            "chiptune" | "8bit" => Some(PROFILE_CHIPTUNE),
            _ => None,
        }
    }
}

/// Carga reglas desde `.toml` o `.json` en la raíz de configuración.
pub fn load_rules(path: &Path) -> Result<RuleSet, RuleError> {
    let text = std::fs::read_to_string(path)?;
    parse_rules(&text)
}

/// Parsea reglas desde texto TOML o JSON.
pub fn parse_rules(text: &str) -> Result<RuleSet, RuleError> {
    let value: toml::Value = match text.parse::<toml::Value>() {
        Ok(v) => v,
        Err(toml_err) => match serde_json::from_str::<toml::Value>(text) {
            Ok(v) => v,
            Err(json_err) => {
                return Err(RuleError::Schema(format!(
                    "no es TOML ni JSON válido: {toml_err} / {json_err}"
                )))
            }
        },
    };
    RuleSet::from_value(&value)
}

impl RuleSet {
    pub fn from_value(root: &toml::Value) -> Result<RuleSet, RuleError> {
        if !root.is_table() {
            return Err(RuleError::Schema(
                "la raíz del archivo de reglas debe ser una tabla/objeto".to_string(),
            ));
        }
        let has_rules = ["by_value", "by_term", "defaults"]
            .iter()
            .any(|key| root.get(key).is_some());
        if !has_rules {
            return Err(RuleError::Schema(
                "faltan las secciones [by_value], [by_term] o [defaults]".to_string(),
            ));
        }

        let mut rules = RuleSet::default();
        let mut seen_values: BTreeMap<String, ()> = BTreeMap::new();
        let mut seen_terms: BTreeMap<String, ()> = BTreeMap::new();
        let mut seen_defaults: BTreeMap<String, ()> = BTreeMap::new();

        for (key, raw) in table(root, "by_value")? {
            let normalized = key.trim().to_string();
            if seen_values.insert(normalized.clone(), ()).is_some() {
                return Err(RuleError::Duplicate(format!("by_value.{normalized}")));
            }
            rules
                .by_value
                .insert(normalized, spec_from_value(raw, "by_value")?);
        }
        for (key, raw) in table(root, "by_term")? {
            let normalized = normalize_term_key(key);
            validate_term_key(&normalized)?;
            if seen_terms.insert(normalized.clone(), ()).is_some() {
                return Err(RuleError::Duplicate(format!("by_term.{normalized}")));
            }
            rules
                .by_term
                .insert(normalized, spec_from_value(raw, "by_term")?);
        }
        for (key, raw) in table(root, "defaults")? {
            let normalized = normalize_term_key(key);
            validate_default_key(&normalized)?;
            if seen_defaults.insert(normalized.clone(), ()).is_some() {
                return Err(RuleError::Duplicate(format!("defaults.{normalized}")));
            }
            rules
                .defaults
                .insert(normalized, spec_from_value(raw, "defaults")?);
        }

        rules.validate()?;
        Ok(rules)
    }
}

fn table<'a>(
    root: &'a toml::Value,
    name: &str,
) -> Result<Vec<(&'a String, &'a toml::Value)>, RuleError> {
    match root.get(name) {
        None => Ok(Vec::new()),
        Some(value) => {
            let t = value
                .as_table()
                .ok_or_else(|| RuleError::Schema(format!("[{name}] debe ser una tabla/objeto")))?;
            Ok(t.iter().collect())
        }
    }
}

fn normalize_term_key(key: &str) -> String {
    let key = key.trim();
    if let Some((prefix, rest)) = key.split_once(':') {
        format!("{}:{}", prefix.trim().to_ascii_lowercase(), rest.trim())
    } else {
        key.to_ascii_lowercase()
    }
}

fn validate_term_key(key: &str) -> Result<(), RuleError> {
    if CATEGORIES.contains(&key) || key == "literal" {
        return Ok(());
    }
    if let Some((prefix, rest)) = key.split_once(':') {
        if TERM_PREFIXES.contains(&prefix) && !rest.trim().is_empty() {
            if prefix == "literal" {
                let allowed = ["number", "string", "bool", "null"];
                if allowed.contains(&rest) {
                    return Ok(());
                }
                return Err(RuleError::UnknownCategory(key.to_string()));
            }
            return Ok(());
        }
    }
    Err(RuleError::UnknownCategory(key.to_string()))
}

fn validate_default_key(key: &str) -> Result<(), RuleError> {
    if CATEGORIES.contains(&key) || key == "literal" {
        return Ok(());
    }
    Err(RuleError::UnknownCategory(key.to_string()))
}

fn validate_spec(spec: &SoundSpec, where_: &str) -> Result<(), RuleError> {
    if !(0.0..=1.0).contains(&spec.pitch) {
        return Err(RuleError::Schema(format!(
            "{where_}: pitch debe estar en 0..=1 (recibido {})",
            spec.pitch
        )));
    }
    if !(spec.duration > 0.0 && spec.duration <= 8.0) {
        return Err(RuleError::Schema(format!(
            "{where_}: duration debe estar en (0, 8] (recibido {})",
            spec.duration
        )));
    }
    if !(0.0..=1.0).contains(&spec.velocity) {
        return Err(RuleError::Schema(format!(
            "{where_}: velocity debe estar en 0..=1 (recibido {})",
            spec.velocity
        )));
    }
    if spec.timbre.trim().is_empty() {
        return Err(RuleError::Schema(format!(
            "{where_}: timbre no puede estar vacío"
        )));
    }
    Ok(())
}

fn spec_from_value(value: &toml::Value, section: &str) -> Result<SoundSpec, RuleError> {
    let spec: SoundSpec = value
        .clone()
        .try_into()
        .map_err(|e| RuleError::Schema(format!("[{section}] especificación inválida: {e}")))?;
    Ok(spec)
}

/// Resuelve cada token a un evento sonoro de forma determinista.
pub fn resolve(tokens: &[Token], rules: &RuleSet) -> Vec<SoundEvent> {
    tokens
        .iter()
        .enumerate()
        .map(|(index, token)| {
            let category = token.kind.category().to_string();
            let (spec, source) = if let Some(spec) = rules.by_value.get(&token.text) {
                (spec.clone(), MatchSource::Value)
            } else if let Some((spec, _key)) = token
                .term_keys()
                .into_iter()
                .find_map(|key| rules.by_term.get(&key).map(|spec| (spec, key)))
            {
                (spec.clone(), MatchSource::Term)
            } else if let Some(spec) = rules.default_for(&category, Some(token.kind)) {
                let source = if rules.defaults.contains_key(&category)
                    || rules.defaults.contains_key(token.kind.group())
                {
                    MatchSource::Default
                } else {
                    MatchSource::Builtin
                };
                (spec, source)
            } else {
                // Inalcanzable si las reglas están validadas; se conserva la garantía.
                (
                    builtin_specs()
                        .get(category.as_str())
                        .cloned()
                        .unwrap_or_default(),
                    MatchSource::Builtin,
                )
            };

            SoundEvent {
                index,
                text: token.text.clone(),
                category,
                line: token.line,
                column: token.column,
                pitch_hint: spec.pitch,
                duration_hint: spec.duration,
                velocity_hint: spec.velocity,
                timbre_hint: spec.timbre,
                tags: spec.tags,
                source,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::tokenize;

    #[test]
    fn value_beats_term_which_beats_default() {
        let text = r#"
[by_value]
"if" = { pitch = 0.1, duration = 0.1, velocity = 0.1, timbre = "a" }

[by_term]
"keyword:if" = { pitch = 0.2, duration = 0.2, velocity = 0.2, timbre = "b" }
"keyword" = { pitch = 0.3, duration = 0.3, velocity = 0.3, timbre = "c" }

[defaults]
keyword = { pitch = 0.4, duration = 0.4, velocity = 0.4, timbre = "d" }
identifier = { pitch = 0.45, duration = 0.3, velocity = 0.5, timbre = "e" }
"#;
        let rules = parse_rules(text).unwrap();
        let tokens = tokenize("if else foo 1", Lang::Rust);
        let events = resolve(&tokens, &rules);
        assert_eq!(events[0].source, MatchSource::Value);
        assert_eq!(events[0].pitch_hint, 0.1);
        assert_eq!(events[1].source, MatchSource::Term);
        assert_eq!(events[1].pitch_hint, 0.3);
        assert_eq!(events[2].source, MatchSource::Default);
        assert_eq!(events[2].pitch_hint, 0.45);
        assert_eq!(events[3].source, MatchSource::Builtin);
        assert_eq!(events[3].pitch_hint, 0.76);
    }

    #[test]
    fn unknown_category_is_rejected() {
        let text = "[by_term]\n\"nope:thing\" = { pitch = 0.5 }\n";
        let err = parse_rules(text).unwrap_err();
        assert_eq!(err.code(), "E_UNKNOWN_CATEGORY");
    }

    #[test]
    fn schema_errors_are_reported() {
        let err = parse_rules("[by_value]\nTODO = { pitch = 2.0 }\n").unwrap_err();
        assert_eq!(err.code(), "E_RULE_SCHEMA");
    }

    #[test]
    fn duplicate_normalized_term_is_rejected() {
        let text = r#"
[by_term]
"keyword:if" = { pitch = 0.2 }
"keyword : if" = { pitch = 0.3 }
"#;
        let err = parse_rules(text).unwrap_err();
        assert_eq!(err.code(), "E_DUPLICATE_RULE");
    }

    #[test]
    fn default_profiles_are_valid() {
        for profile in [PROFILE_DEFAULT, PROFILE_CHIPTUNE] {
            let rules = parse_rules(profile).unwrap();
            rules.validate().unwrap();
        }
    }

    #[test]
    fn resolution_is_deterministic() {
        let rules = parse_rules(PROFILE_DEFAULT).unwrap();
        let tokens = tokenize("fn main() { let x = 42; }", Lang::Rust);
        let a = serde_json::to_string(&resolve(&tokens, &rules)).unwrap();
        let b = serde_json::to_string(&resolve(&tokens, &rules)).unwrap();
        assert_eq!(a, b);
    }

    use crate::lang::Lang;
}
