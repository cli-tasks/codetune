//! Contexto de configuración compartido por los subcomandos.

use anyhow::{Context as _, Result};
use codetune_arrange::ArrangeConfig;
use codetune_core::{parse_rules, RuleSet, PROFILE_DEFAULT};
use codetune_theory::MusicConfig;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone)]
pub struct MusicOverrides {
    pub key: Option<String>,
    pub scale: Option<String>,
    pub tempo: Option<u32>,
    pub sample_rate: Option<u32>,
    pub duration_secs: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Context {
    pub rules: RuleSet,
    pub music: MusicConfig,
    pub arrange: ArrangeConfig,
    pub config_path: Option<PathBuf>,
}

pub fn load_context(
    config: Option<&Path>,
    seed: Option<u64>,
    overrides: &MusicOverrides,
) -> Result<Context> {
    let implicit = Path::new("codetune.toml");
    let path = match config {
        Some(p) => Some(p.to_path_buf()),
        None if implicit.is_file() => Some(implicit.to_path_buf()),
        None => None,
    };

    let (rules, mut music, mut arrange) = if let Some(path) = &path {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("no se pudo leer la configuración {}", path.display()))?;
        let root: toml::Value = text
            .parse::<toml::Value>()
            .or_else(|_| serde_json::from_str::<toml::Value>(&text))
            .with_context(|| format!("configuración inválida en {}", path.display()))?;
        let rules = RuleSet::from_value(&root)
            .with_context(|| format!("reglas inválidas en {}", path.display()))?;
        let music = MusicConfig::from_value(&root)?;
        let arrange = ArrangeConfig::from_value(&root)?;
        (rules, music, arrange)
    } else {
        (
            parse_rules(PROFILE_DEFAULT).expect("el perfil embebido debe ser válido"),
            MusicConfig::default(),
            ArrangeConfig::default(),
        )
    };

    apply_overrides(&mut music, &mut arrange, seed, overrides);
    music.validate()?;
    arrange.validate()?;
    rules.validate()?;

    Ok(Context {
        rules,
        music,
        arrange,
        config_path: path,
    })
}

/// Contexto con el perfil embebido, sin leer `codetune.toml`.
///
/// Se usa como respaldo cuando el archivo de configuración del usuario no es
/// válido, para que el menú siga siendo utilizable.
pub fn embedded_context(seed: Option<u64>, overrides: &MusicOverrides) -> Result<Context> {
    let rules = parse_rules(PROFILE_DEFAULT).expect("el perfil embebido debe ser válido");
    let mut music = MusicConfig::default();
    let mut arrange = ArrangeConfig::default();
    apply_overrides(&mut music, &mut arrange, seed, overrides);
    music.validate()?;
    arrange.validate()?;
    Ok(Context {
        rules,
        music,
        arrange,
        config_path: None,
    })
}

fn apply_overrides(
    music: &mut MusicConfig,
    arrange: &mut ArrangeConfig,
    seed: Option<u64>,
    overrides: &MusicOverrides,
) {
    if let Some(key) = &overrides.key {
        music.key = key.clone();
    }
    if let Some(scale) = &overrides.scale {
        music.scale = scale.clone();
    }
    if let Some(tempo) = overrides.tempo {
        music.tempo = tempo;
    }
    if let Some(sr) = overrides.sample_rate {
        music.sample_rate = sr;
    }
    if let Some(seed) = seed {
        music.seed = seed;
        arrange.seed = seed;
    }
    if let Some(duration) = overrides.duration_secs {
        arrange.target_seconds = Some(duration);
    }
    arrange.tempo = music.tempo;
    arrange.beats_per_bar = music.beats_per_bar();
}
