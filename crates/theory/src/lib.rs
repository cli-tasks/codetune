//! `codetune-theory`: de eventos sonoros abstractos a notas musicales coherentes.
//!
//! Implementado en Rust puro (sin dependencias de teoría musical externas) para
//! mantener el binario pequeño y el comportamiento 100% determinista.

use codetune_core::SoundEvent;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TheoryError {
    #[error("E_MUSIC_SCHEMA: {0}")]
    Schema(String),
    #[error("E_UNKNOWN_SCALE: {0}")]
    UnknownScale(String),
    #[error("E_UNKNOWN_KEY: {0}")]
    UnknownKey(String),
    #[error("E_INVALID_PROGRESSION: {0}")]
    InvalidProgression(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicConfig {
    pub key: String,
    pub scale: String,
    pub tempo: u32,
    pub time_signature: (u8, u8),
    pub progression: Vec<String>,
    pub seed: u64,
    pub sample_rate: u32,
    pub octave: i32,
}

impl Default for MusicConfig {
    fn default() -> Self {
        Self {
            key: "C".to_string(),
            scale: "minor".to_string(),
            tempo: 120,
            time_signature: (4, 4),
            progression: vec!["i".into(), "VI".into(), "III".into(), "VII".into()],
            seed: 1,
            sample_rate: 44_100,
            octave: 3,
        }
    }
}

impl MusicConfig {
    pub fn from_value(root: &toml::Value) -> Result<MusicConfig, TheoryError> {
        match root.get("music") {
            None => Ok(MusicConfig::default()),
            Some(value) => {
                let cfg: MusicConfig = value
                    .clone()
                    .try_into()
                    .map_err(|e| TheoryError::Schema(format!("[music] inválido: {e}")))?;
                cfg.validate()?;
                Ok(cfg)
            }
        }
    }

    pub fn parse(text: &str) -> Result<MusicConfig, TheoryError> {
        let value: toml::Value = text
            .parse::<toml::Value>()
            .map_err(|e| TheoryError::Schema(e.to_string()))?;
        MusicConfig::from_value(&value)
    }

    pub fn validate(&self) -> Result<(), TheoryError> {
        if !(20..=300).contains(&self.tempo) {
            return Err(TheoryError::Schema(format!(
                "tempo debe estar en 20..=300 BPM (recibido {})",
                self.tempo
            )));
        }
        if !(8_000..=192_000).contains(&self.sample_rate) {
            return Err(TheoryError::Schema(format!(
                "sample_rate debe estar en 8000..=192000 Hz (recibido {})",
                self.sample_rate
            )));
        }
        if self.time_signature.0 == 0
            || self.time_signature.1 == 0
            || self.time_signature.0 > 32
            || self.time_signature.1 > 32
        {
            return Err(TheoryError::Schema(
                "time_signature debe tener numerador y denominador > 0 y <= 32".to_string(),
            ));
        }
        if !(0..=8).contains(&self.octave) {
            return Err(TheoryError::Schema(
                "octave debe estar en 0..=8".to_string(),
            ));
        }
        Scale::parse(&self.scale)?;
        if parse_key(&self.key).is_none() {
            return Err(TheoryError::UnknownKey(self.key.clone()));
        }
        if self.progression.is_empty() {
            return Err(TheoryError::InvalidProgression(
                "la progresión no puede estar vacía".to_string(),
            ));
        }
        let scale = Scale::parse(&self.scale)?;
        for symbol in &self.progression {
            parse_chord(symbol, &scale)?;
        }
        Ok(())
    }

    pub fn beats_per_bar(&self) -> f64 {
        self.time_signature.0 as f64 * 4.0 / self.time_signature.1 as f64
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scale {
    pub name: String,
    pub intervals: Vec<u8>,
}

impl Scale {
    pub fn parse(name: &str) -> Result<Scale, TheoryError> {
        let key = name.trim().to_ascii_lowercase().replace([' ', '-'], "_");
        let intervals: &[u8] = match key.as_str() {
            "major" | "ionian" | "mayor" => &[0, 2, 4, 5, 7, 9, 11],
            "minor" | "natural_minor" | "aeolian" | "menor" => &[0, 2, 3, 5, 7, 8, 10],
            "harmonic_minor" => &[0, 2, 3, 5, 7, 8, 11],
            "melodic_minor" => &[0, 2, 3, 5, 7, 9, 11],
            "dorian" => &[0, 2, 3, 5, 7, 9, 10],
            "phrygian" => &[0, 1, 3, 5, 7, 8, 10],
            "lydian" => &[0, 2, 4, 6, 7, 9, 11],
            "mixolydian" => &[0, 2, 4, 5, 7, 9, 10],
            "locrian" => &[0, 1, 3, 5, 6, 8, 10],
            "pentatonic_major" | "pentatonic" => &[0, 2, 4, 7, 9],
            "pentatonic_minor" => &[0, 3, 5, 7, 10],
            "blues" | "blues_minor" => &[0, 3, 5, 6, 7, 10],
            "whole_tone" => &[0, 2, 4, 6, 8, 10],
            "chromatic" => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            _ => return Err(TheoryError::UnknownScale(name.to_string())),
        };
        Ok(Scale {
            name: key,
            intervals: intervals.to_vec(),
        })
    }

    pub fn len(&self) -> usize {
        self.intervals.len()
    }

    pub fn is_empty(&self) -> bool {
        self.intervals.is_empty()
    }

    /// Semitonos desde la tónica para un grado (puede ser negativo o > len).
    pub fn degree_semitone(&self, degree: i32) -> i32 {
        let len = self.len() as i32;
        let octave = degree.div_euclid(len);
        let idx = degree.rem_euclid(len) as usize;
        self.intervals[idx] as i32 + 12 * octave
    }
}

pub fn parse_key(name: &str) -> Option<u8> {
    let s = name.trim();
    let mut chars = s.chars();
    let base = match chars.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let mut pc = base;
    for c in chars {
        match c {
            '#' | '♯' => pc = (pc + 1) % 12,
            'b' | '♭' => pc = (pc + 11) % 12,
            _ => return None,
        }
    }
    Some(pc)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordQuality {
    Major,
    Minor,
    Diminished,
    Augmented,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChordSpec {
    pub degree: i32,
    pub accidental: i32,
    pub quality: ChordQuality,
}

/// Acorde vigente expresado como clases de altura (0..11).
#[derive(Debug, Clone, PartialEq)]
pub struct Chord {
    pub symbol: String,
    pub root: i32,
    pub pitch_classes: [u8; 3],
}

pub fn parse_chord(symbol: &str, scale: &Scale) -> Result<ChordSpec, TheoryError> {
    let mut s = symbol.trim();
    if s.is_empty() {
        return Err(TheoryError::InvalidProgression(
            "símbolo de acorde vacío".to_string(),
        ));
    }
    let mut accidental = 0i32;
    loop {
        if let Some(rest) = s.strip_prefix('b') {
            accidental -= 1;
            s = rest;
        } else if let Some(rest) = s.strip_prefix('#') {
            accidental += 1;
            s = rest;
        } else {
            break;
        }
    }

    let roman_len = s.chars().take_while(|c| "IViv".contains(*c)).count();
    if roman_len == 0 {
        return Err(TheoryError::InvalidProgression(format!(
            "acorde no reconocido: {symbol}"
        )));
    }
    let roman = &s[..roman_len];
    let suffix = &s[roman_len..];
    let upper = roman
        .chars()
        .all(|c| c.is_ascii_uppercase() || c == 'I' || c == 'V');
    let degree = match roman.to_ascii_uppercase().as_str() {
        "I" => 0,
        "II" => 1,
        "III" => 2,
        "IV" => 3,
        "V" => 4,
        "VI" => 5,
        "VII" => 6,
        _ => {
            return Err(TheoryError::InvalidProgression(format!(
                "grado romano no válido: {roman}"
            )))
        }
    };
    let _ = scale;
    let suffix_l = suffix.to_ascii_lowercase();
    let quality = if suffix_l.contains("dim") || suffix.contains('°') {
        ChordQuality::Diminished
    } else if suffix_l.contains("aug") || suffix.contains('+') {
        ChordQuality::Augmented
    } else if suffix_l.contains('m') && !suffix_l.contains("maj") {
        ChordQuality::Minor
    } else if upper {
        ChordQuality::Major
    } else {
        ChordQuality::Minor
    };
    Ok(ChordSpec {
        degree,
        accidental,
        quality,
    })
}

pub fn chord_for(config: &MusicConfig, scale: &Scale, beat: f64) -> Chord {
    let bar = (beat / config.beats_per_bar()).floor().max(0.0) as usize;
    let symbol = &config.progression[bar % config.progression.len()];
    // La validación previa garantiza que se puede parsear.
    let spec = parse_chord(symbol, scale).unwrap_or(ChordSpec {
        degree: 0,
        accidental: 0,
        quality: ChordQuality::Major,
    });
    let root_deg = spec.degree + spec.accidental;
    let root = scale.degree_semitone(root_deg);
    let third_diatonic =
        scale.degree_semitone(spec.degree + 2) - scale.degree_semitone(spec.degree);
    let fifth_diatonic =
        scale.degree_semitone(spec.degree + 4) - scale.degree_semitone(spec.degree);
    let (third, fifth) = match spec.quality {
        ChordQuality::Major => (4, 7),
        ChordQuality::Minor => (3, 7),
        ChordQuality::Diminished => (3, 6),
        ChordQuality::Augmented => (4, 8),
    };
    // En escalas no diatónicas la calidad explícita manda; en diatónicas también.
    let _ = (third_diatonic, fifth_diatonic);
    Chord {
        symbol: symbol.clone(),
        root,
        pitch_classes: [
            root.rem_euclid(12) as u8,
            (root + third).rem_euclid(12) as u8,
            (root + fifth).rem_euclid(12) as u8,
        ],
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoteEvent {
    pub index: usize,
    /// Inicio en negras (beats) desde el comienzo de la pieza.
    pub start: f64,
    /// Duración en negras.
    pub duration: f64,
    pub midi: u8,
    pub velocity: u8,
    pub timbre: String,
    pub tags: Vec<String>,
    pub text: String,
    pub line: usize,
}

const DURATION_GRID: &[f64] = &[0.125, 0.25, 0.375, 0.5, 0.75, 1.0, 1.5, 2.0];

fn quantize_duration(hint: f32, density: usize, max_density: usize) -> f64 {
    let raw = (hint as f64 * 2.0).clamp(0.125, 2.0);
    let mut best = DURATION_GRID[0];
    let mut best_dist = f64::MAX;
    for &grid in DURATION_GRID {
        let dist = (grid - raw).abs();
        if dist < best_dist {
            best = grid;
            best_dist = dist;
        }
    }
    if max_density > 0 && density > max_density {
        best = (best * 0.5).max(0.125);
    }
    best
}

fn mix(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ceb9fe1a85ec53);
    x ^= x >> 33;
    x
}

fn nearest_chord_tone(target: i32, chord: &Chord) -> i32 {
    for delta in 0..=6 {
        for sign in [1, -1] {
            let candidate = target + delta * sign;
            if (24..=108).contains(&candidate)
                && chord
                    .pitch_classes
                    .contains(&(candidate.rem_euclid(12) as u8))
            {
                return candidate;
            }
        }
    }
    target
}

/// Convierte eventos abstractos en notas cuantizadas a una escala y progresión.
pub fn quantize(events: &[SoundEvent], cfg: &MusicConfig) -> Vec<NoteEvent> {
    let _ = cfg.validate();
    let scale = Scale::parse(&cfg.scale).unwrap_or_else(|_| Scale {
        name: "minor".into(),
        intervals: vec![0, 2, 3, 5, 7, 8, 10],
    });
    let key_pc = parse_key(&cfg.key).unwrap_or(0) as i32;
    let base_midi = 12 * (cfg.octave + 1) + key_pc;

    let max_density = 12usize;
    let mut per_line: BTreeMap<usize, usize> = BTreeMap::new();
    for event in events {
        if event.category != "newline" {
            *per_line.entry(event.line).or_insert(0) += 1;
        }
    }

    let mut notes = Vec::with_capacity(events.len());
    let mut beat = 0.0f64;
    for (index, event) in events.iter().enumerate() {
        let density = per_line.get(&event.line).copied().unwrap_or(0);
        if event.category == "newline" {
            beat += 0.125;
            continue;
        }
        let duration = quantize_duration(event.duration_hint, density, max_density);
        let strong = (beat.fract()).abs() < 0.001;
        let chord = chord_for(cfg, &scale, beat);

        let degree_span = (scale.len() * 3).saturating_sub(1) as f32;
        let degree_f = event.pitch_hint.clamp(0.0, 1.0) * degree_span;
        let degree = degree_f.round() as i32;
        let semitone = scale.degree_semitone(degree);
        let mut midi = base_midi + semitone;
        if strong {
            midi = nearest_chord_tone(midi, &chord);
        }
        midi = midi.clamp(24, 108);
        let humanize = ((mix(cfg.seed ^ index as u64) % 7) as i32) - 3;
        let velocity =
            ((event.velocity_hint * 127.0) as i32 + humanize + if strong { 8 } else { 0 })
                .clamp(1, 127) as u8;
        let mut tags = event.tags.clone();
        tags.push(if strong {
            "strong".into()
        } else {
            "weak".into()
        });
        tags.push(format!("chord:{}", chord.symbol));
        notes.push(NoteEvent {
            index,
            start: beat,
            duration,
            midi: midi as u8,
            velocity,
            timbre: event.timbre_hint.clone(),
            tags,
            text: event.text.clone(),
            line: event.line,
        });
        beat += duration;
    }
    notes
}

pub fn total_beats(notes: &[NoteEvent]) -> f64 {
    notes
        .iter()
        .map(|n| n.start + n.duration)
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use codetune_core::{MatchSource, SoundEvent};

    fn event(index: usize, pitch: f32, duration: f32, velocity: f32, line: usize) -> SoundEvent {
        SoundEvent {
            index,
            text: "x".into(),
            category: "identifier".into(),
            line,
            column: 1,
            pitch_hint: pitch,
            duration_hint: duration,
            velocity_hint: velocity,
            timbre_hint: "lead".into(),
            tags: vec![],
            source: MatchSource::Builtin,
        }
    }

    #[test]
    fn parses_scales_and_keys() {
        assert_eq!(
            Scale::parse("major").unwrap().intervals,
            vec![0, 2, 4, 5, 7, 9, 11]
        );
        assert_eq!(Scale::parse("blues").unwrap().len(), 6);
        assert!(Scale::parse("nope").is_err());
        assert_eq!(parse_key("C"), Some(0));
        assert_eq!(parse_key("F#"), Some(6));
        assert_eq!(parse_key("Bb"), Some(10));
        assert_eq!(parse_key("H"), None);
    }

    #[test]
    fn major_scale_quantizes_to_expected_degrees() {
        let cfg = MusicConfig {
            key: "C".into(),
            scale: "major".into(),
            progression: vec!["I".into()],
            seed: 0,
            ..Default::default()
        };
        // pitch 0 => primer grado; pitch 0.5 => grado medio de 3 octavas.
        let events = vec![event(0, 0.0, 0.375, 0.8, 1), event(1, 1.0, 1.0, 0.8, 1)];
        let notes = quantize(&events, &cfg);
        assert_eq!(notes[0].midi % 12, 0, "primer grado debe ser C");
        assert_eq!(
            notes[1].midi % 12,
            11,
            "último grado de 3 octavas debe ser B"
        );
    }

    #[test]
    fn strong_beats_snap_to_chord_tones() {
        let cfg = MusicConfig {
            key: "C".into(),
            scale: "major".into(),
            progression: vec!["I".into()],
            seed: 3,
            ..Default::default()
        };
        // Grado 1 (D) no pertenece al acorde de C; en tiempo fuerte debe ajustarse.
        let events = vec![event(0, 1.0 / 20.0, 1.0, 0.9, 1)];
        let notes = quantize(&events, &cfg);
        let pc = notes[0].midi % 12;
        assert!(
            matches!(pc, 0 | 4 | 7),
            "pc {pc} no es tono del acorde de C"
        );
        assert!(notes[0].tags.iter().any(|t| t == "strong"));
    }

    #[test]
    fn quantization_is_deterministic_and_seed_sensitive() {
        let events: Vec<_> = (0..64)
            .map(|i| event(i, i as f32 / 64.0, 0.3, 0.7, i / 8 + 1))
            .collect();
        let cfg = MusicConfig::default();
        let a = serde_json::to_string(&quantize(&events, &cfg)).unwrap();
        let b = serde_json::to_string(&quantize(&events, &cfg)).unwrap();
        assert_eq!(a, b);
        let mut cfg2 = cfg.clone();
        cfg2.seed = 99;
        let c = serde_json::to_string(&quantize(&events, &cfg2)).unwrap();
        assert_ne!(a, c);
    }

    #[test]
    fn newline_events_become_rests() {
        let cfg = MusicConfig::default();
        let events = vec![
            event(0, 0.5, 0.25, 0.7, 1),
            SoundEvent {
                category: "newline".into(),
                text: "\n".into(),
                ..event(1, 0.5, 0.25, 0.7, 1)
            },
        ];
        let notes = quantize(&events, &cfg);
        assert_eq!(notes.len(), 1);
        assert!(notes[0].start >= 0.0);
    }
}
