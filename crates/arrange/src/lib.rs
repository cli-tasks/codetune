//! `codetune-arrange`: bases en loop y arreglo final derivados de la estructura.
//!
//! Recibe la estructura detectada en `codetune-core` y las notas de `codetune-theory`.
//! Sintetiza percusión (kick/snare/hihat) sin samples grabados.

use codetune_core::{CodeStructure, Span};
use codetune_synth::{self as synth, AudioBuffer};
use codetune_theory::{total_beats, MusicConfig, NoteEvent};
use midly::num::{u15, u24, u28, u4, u7};
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ArrangeError {
    #[error("E_ARRANGE: {0}")]
    Schema(String),
    #[error("E_MIDI: {0}")]
    Midi(String),
    #[error("E_IO: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayerLevels {
    #[serde(default = "one")]
    pub rhythm: f32,
    #[serde(default = "one")]
    pub bass: f32,
    #[serde(default = "one")]
    pub harmony: f32,
    #[serde(default = "one")]
    pub melody: f32,
}

fn one() -> f32 {
    1.0
}

impl Default for LayerLevels {
    fn default() -> Self {
        Self {
            rhythm: 0.9,
            bass: 0.8,
            harmony: 0.55,
            melody: 0.85,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrangeConfig {
    #[serde(default = "default_loop_bars")]
    pub loop_bars: u32,
    #[serde(default)]
    pub target_seconds: Option<f64>,
    #[serde(default = "default_polyphony")]
    pub max_polyphony: usize,
    #[serde(default)]
    pub layers: LayerLevels,
    #[serde(default = "default_seed")]
    pub seed: u64,
    #[serde(default = "default_tempo")]
    pub tempo: u32,
    #[serde(default = "default_bar")]
    pub beats_per_bar: f64,
}

fn default_loop_bars() -> u32 {
    4
}
fn default_polyphony() -> usize {
    6
}
fn default_seed() -> u64 {
    1
}
fn default_tempo() -> u32 {
    120
}
fn default_bar() -> f64 {
    4.0
}

impl Default for ArrangeConfig {
    fn default() -> Self {
        Self {
            loop_bars: default_loop_bars(),
            target_seconds: None,
            max_polyphony: default_polyphony(),
            layers: LayerLevels::default(),
            seed: default_seed(),
            tempo: default_tempo(),
            beats_per_bar: default_bar(),
        }
    }
}

impl ArrangeConfig {
    pub fn from_value(root: &toml::Value) -> Result<Self, ArrangeError> {
        match root.get("arrange") {
            None => Ok(Self::default()),
            Some(value) => {
                let cfg: ArrangeConfig = value
                    .clone()
                    .try_into()
                    .map_err(|e| ArrangeError::Schema(format!("[arrange] inválido: {e}")))?;
                cfg.validate()?;
                Ok(cfg)
            }
        }
    }

    pub fn validate(&self) -> Result<(), ArrangeError> {
        if self.loop_bars == 0 || self.loop_bars > 64 {
            return Err(ArrangeError::Schema(
                "loop_bars debe estar en 1..=64".to_string(),
            ));
        }
        if self.max_polyphony == 0 || self.max_polyphony > 32 {
            return Err(ArrangeError::Schema(
                "max_polyphony debe estar en 1..=32".to_string(),
            ));
        }
        if let Some(seconds) = self.target_seconds {
            if !(1.0..=3600.0).contains(&seconds) {
                return Err(ArrangeError::Schema(
                    "target_seconds debe estar en 1..=3600".to_string(),
                ));
            }
        }
        if !(20..=300).contains(&self.tempo) {
            return Err(ArrangeError::Schema("tempo fuera de rango".to_string()));
        }
        if !(1.0..=16.0).contains(&self.beats_per_bar) {
            return Err(ArrangeError::Schema(
                "beats_per_bar debe estar en 1..=16".to_string(),
            ));
        }
        for (name, level) in [
            ("rhythm", self.layers.rhythm),
            ("bass", self.layers.bass),
            ("harmony", self.layers.harmony),
            ("melody", self.layers.melody),
        ] {
            if !(0.0..=1.0).contains(&level) {
                return Err(ArrangeError::Schema(format!(
                    "layers.{name} debe estar en 0..=1"
                )));
            }
        }
        Ok(())
    }

    pub fn loop_beats(&self) -> f64 {
        self.loop_bars as f64 * self.beats_per_bar
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BaseKind {
    Rhythm,
    Bass,
    Harmony,
    Melody,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Base {
    pub name: String,
    pub kind: BaseKind,
    pub notes: Vec<NoteEvent>,
    pub loop_beats: f64,
    pub layers: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub name: String,
    pub start_beat: f64,
    pub beats: f64,
    pub base_indices: Vec<usize>,
    pub intensity: f32,
    pub transition: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Arrangement {
    pub bases: Vec<Base>,
    pub sections: Vec<Section>,
    pub melody: Vec<NoteEvent>,
    pub total_beats: f64,
    pub layers: LayerLevels,
    pub seed: u64,
}

fn drum(
    index: usize,
    start: f64,
    duration: f64,
    midi: u8,
    velocity: u8,
    timbre: &str,
) -> NoteEvent {
    NoteEvent {
        index,
        start,
        duration,
        midi,
        velocity,
        timbre: timbre.to_string(),
        tags: vec!["percussion".into()],
        text: timbre.to_string(),
        line: 0,
    }
}

/// Crea bases (ritmo, bajo, armonía y melodía) a partir de la estructura.
pub fn build_bases(
    structure: &CodeStructure,
    notes: &[NoteEvent],
    cfg: &ArrangeConfig,
) -> Vec<Base> {
    let loop_beats = cfg.loop_beats();
    let bar = cfg.beats_per_bar.max(1.0);
    let mut bases: Vec<Base> = Vec::new();
    let max_bases = 8;

    let mut loops: Vec<Span> = structure.loops.clone();
    if loops.is_empty() {
        // Respaldo cuando solo hay léxico: primer bloque o todo el archivo.
        if let Some(block) = structure.blocks.first() {
            loops.push(Span {
                kind: codetune_core::SpanKind::Loop,
                start_line: block.start_line,
                end_line: block.end_line,
                depth: block.depth,
                label: "fallback-block".to_string(),
            });
        } else {
            loops.push(Span {
                kind: codetune_core::SpanKind::Loop,
                start_line: 1,
                end_line: structure.total_lines.max(1),
                depth: 0,
                label: "fallback-file".to_string(),
            });
        }
    }

    for (li, span) in loops.iter().take(max_bases).enumerate() {
        let in_loop: Vec<&NoteEvent> = notes
            .iter()
            .filter(|n| n.line >= span.start_line && n.line <= span.end_line)
            .collect();
        let layer_count = (span.depth + 1).min(cfg.max_polyphony.max(1));
        let mut drum_notes = Vec::new();
        let mut idx = 0usize;
        let mut t = 0.0f64;
        while t < loop_beats - 0.001 {
            let position = t % bar;
            if position.abs() < 0.001 || (bar >= 4.0 && (position - 2.0).abs() < 0.001) {
                drum_notes.push(drum(idx, t, 0.1, 36, 100, "kick"));
                idx += 1;
            }
            if bar >= 2.0 && (position - bar * 0.5).abs() < 0.001 {
                drum_notes.push(drum(idx, t, 0.08, 38, 90, "snare"));
                idx += 1;
            }
            // Hi-hat a corcheas, con capas extra para bucles anidados.
            let hats = layer_count.min(3);
            for layer in 1..=hats {
                let vel = (34 + layer as u8 * 12).min(120);
                drum_notes.push(drum(
                    idx,
                    t + (layer - 1) as f64 * 0.04,
                    0.045,
                    42,
                    vel,
                    "hihat",
                ));
                idx += 1;
            }
            t += 0.5;
        }

        // Las notas del cuerpo del bucle modulan la percusión (variación real).
        for note in in_loop.iter().take(64) {
            let pos = (note.start % loop_beats).clamp(0.0, loop_beats - 0.001);
            let midi = if note.velocity > 96 { 46 } else { 42 };
            drum_notes.push(drum(
                idx,
                pos,
                0.05,
                midi,
                (note.velocity / 3).max(20),
                "hihat",
            ));
            idx += 1;
        }

        // Condicionales del span → fill/variación en el loop.
        for cond in structure
            .conditionals
            .iter()
            .filter(|c| c.start_line <= span.end_line && c.end_line >= span.start_line)
            .take(4)
        {
            let fraction = if span.end_line > span.start_line {
                (cond.start_line.saturating_sub(span.start_line)) as f64
                    / (span.end_line - span.start_line + 1) as f64
            } else {
                0.5
            };
            let pos = (fraction * loop_beats).min(loop_beats - 0.25);
            drum_notes.push(drum(idx, pos, 0.1, 38, 105, "snare"));
            idx += 1;
        }

        drum_notes.retain(|n| n.start < loop_beats);
        drum_notes.sort_by(|a, b| a.start.partial_cmp(&b.start).unwrap());
        bases.push(Base {
            name: format!("rhythm:{}+{}", span.label, li),
            kind: BaseKind::Rhythm,
            notes: drum_notes,
            loop_beats,
            layers: layer_count,
        });
    }

    // Funciones → armonía y bajo.
    let mut harmonic_started = false;
    for (fi, function) in structure.functions.iter().take(max_bases).enumerate() {
        let inside: Vec<&NoteEvent> = notes
            .iter()
            .filter(|n| n.line >= function.start_line && n.line <= function.end_line)
            .collect();
        let root = inside.first().map(|n| n.midi as i32).unwrap_or(60);
        let mut harmony = Vec::new();
        let mut bass = Vec::new();
        let mut idx = 0usize;
        let mut t = 0.0f64;
        while t < loop_beats - 0.001 {
            let intensity = (1.0 - function.depth as f32 * 0.08).clamp(0.4, 1.0);
            for interval in [0, 4, 7] {
                harmony.push(NoteEvent {
                    index: idx,
                    start: t,
                    duration: (bar * 0.92).min(loop_beats - t),
                    midi: (root + interval).clamp(24, 108) as u8,
                    velocity: (52.0 * intensity) as u8,
                    timbre: "pad".into(),
                    tags: vec!["harmony".into(), format!("fn:{fi}")],
                    text: function.name.clone(),
                    line: function.start_line,
                });
                idx += 1;
            }
            bass.push(NoteEvent {
                index: idx,
                start: t,
                duration: bar * 0.85,
                midi: (root - 12).clamp(24, 108) as u8,
                velocity: 88,
                timbre: "bass".into(),
                tags: vec!["bass".into(), format!("fn:{fi}")],
                text: function.name.clone(),
                line: function.start_line,
            });
            idx += 1;
            t += bar;
        }
        bases.push(Base {
            name: format!("harmony:{}", function.name),
            kind: BaseKind::Harmony,
            notes: harmony,
            loop_beats,
            layers: (function.depth + 1).min(cfg.max_polyphony.max(1)),
        });
        bases.push(Base {
            name: format!("bass:{}", function.name),
            kind: BaseKind::Bass,
            notes: bass,
            loop_beats,
            layers: 1,
        });
        harmonic_started = true;
    }

    if !harmonic_started && !notes.is_empty() {
        let root = notes.first().map(|n| n.midi as i32).unwrap_or(60);
        let mut harmony = Vec::new();
        let mut bass = Vec::new();
        let mut t = 0.0f64;
        let mut idx = 0usize;
        while t < loop_beats - 0.001 {
            for interval in [0, 3, 7] {
                harmony.push(NoteEvent {
                    index: idx,
                    start: t,
                    duration: bar * 0.9,
                    midi: (root + interval).clamp(24, 108) as u8,
                    velocity: 48,
                    timbre: "pad".into(),
                    tags: vec!["harmony".into()],
                    text: "pad".into(),
                    line: 1,
                });
                idx += 1;
            }
            bass.push(NoteEvent {
                index: idx,
                start: t,
                duration: bar * 0.85,
                midi: (root - 12).clamp(24, 108) as u8,
                velocity: 82,
                timbre: "bass".into(),
                tags: vec!["bass".into()],
                text: "bass".into(),
                line: 1,
            });
            idx += 1;
            t += bar;
        }
        bases.push(Base {
            name: "harmony:default".to_string(),
            kind: BaseKind::Harmony,
            notes: harmony,
            loop_beats,
            layers: 1,
        });
        bases.push(Base {
            name: "bass:default".to_string(),
            kind: BaseKind::Bass,
            notes: bass,
            loop_beats,
            layers: 1,
        });
    }

    // La melodía se guarda como base para transportarla al arreglo.
    let melody_len = total_beats(notes).max(loop_beats);
    bases.push(Base {
        name: "melody".to_string(),
        kind: BaseKind::Melody,
        notes: notes.to_vec(),
        loop_beats: melody_len,
        layers: 1,
    });

    bases
}

/// Construye el arreglo (secciones + asignación de bases).
pub fn build_arrangement(
    bases: &[Base],
    structure: &CodeStructure,
    cfg: &ArrangeConfig,
) -> Arrangement {
    let loop_beats = cfg.loop_beats();
    let bar = cfg.beats_per_bar.max(1.0);
    let melody = bases
        .iter()
        .find(|b| b.kind == BaseKind::Melody)
        .map(|b| b.notes.clone())
        .unwrap_or_default();
    let melody_beats = total_beats(&melody).max(1.0);

    let mut descriptors: Vec<(String, f64, f32)> = Vec::new();
    if !structure.functions.is_empty() {
        for function in score_functions(&structure.functions) {
            let span_lines = function.end_line.saturating_sub(function.start_line) + 1;
            let beats = (span_lines as f64 * 0.5).clamp(bar, loop_beats * 2.0);
            let intensity = if function.is_entry { 1.0 } else { 0.8 };
            descriptors.push((format!("fn:{}", function.name), beats, intensity));
        }
    } else {
        let total = structure.total_lines.max(8) as f64;
        descriptors.push(("intro".to_string(), (total * 0.15).max(bar), 0.55));
        descriptors.push(("body".to_string(), (total * 0.6).max(bar), 0.85));
        descriptors.push(("outro".to_string(), (total * 0.25).max(bar), 0.6));
    }

    if descriptors.len() > 1 {
        descriptors.insert(0, ("intro".to_string(), bar * 2.0, 0.5));
        descriptors.push(("outro".to_string(), bar * 2.0, 0.55));
    }

    let mut natural: f64 = descriptors.iter().map(|(_, b, _)| *b).sum();
    if natural < melody_beats {
        // Añadir repeticiones del cuerpo para cubrir la melodía completa.
        if let Some((_, body_beats, _)) = descriptors
            .iter()
            .find(|(name, _, _)| name.as_str() == "body" || name.as_str() == "fn:main")
            .cloned()
        {
            while natural < melody_beats && descriptors.len() < 64 {
                descriptors.push(("body:repeat".to_string(), body_beats, 0.85));
                natural += body_beats;
            }
        }
    }

    if let Some(target) = cfg.target_seconds {
        let max_beats = target * cfg.tempo as f64 / 60.0;
        if natural > max_beats && max_beats > 0.0 {
            // Compresión proporcional con un mínimo que quepa en el objetivo.
            let min_each = (max_beats / descriptors.len().max(1) as f64).clamp(0.25, bar);
            let padding = min_each * descriptors.len() as f64;
            let flexible = (max_beats - padding).max(0.0);
            let scale = (flexible / natural.max(0.001)).clamp(0.02, 1.0);
            for (_, beats, _) in &mut descriptors {
                *beats = (*beats * scale).max(min_each);
            }
        } else if natural < max_beats * 0.75 && !descriptors.is_empty() {
            let target_natural = max_beats * 0.9;
            if let Some((_, body_beats, _)) = descriptors
                .iter()
                .find(|(name, _, _)| name.as_str() == "body" || name.as_str() == "fn:main")
                .cloned()
            {
                while natural < target_natural && descriptors.len() < 256 {
                    descriptors.push(("body:repeat".to_string(), body_beats, 0.85));
                    natural += body_beats;
                }
            }
        }
    }

    let rhythm_indices: Vec<usize> = bases
        .iter()
        .enumerate()
        .filter(|(_, b)| b.kind == BaseKind::Rhythm)
        .map(|(i, _)| i)
        .collect();
    let harmony_indices: Vec<usize> = bases
        .iter()
        .enumerate()
        .filter(|(_, b)| b.kind == BaseKind::Harmony)
        .map(|(i, _)| i)
        .collect();
    let bass_indices: Vec<usize> = bases
        .iter()
        .enumerate()
        .filter(|(_, b)| b.kind == BaseKind::Bass)
        .map(|(i, _)| i)
        .collect();

    let mut sections = Vec::with_capacity(descriptors.len());
    let mut start = 0.0f64;
    let total_sections = descriptors.len();
    for (i, (name, beats, intensity)) in descriptors.into_iter().enumerate() {
        let mut base_indices = Vec::new();
        if !rhythm_indices.is_empty() {
            base_indices.push(rhythm_indices[i % rhythm_indices.len()]);
        }
        if !harmony_indices.is_empty() {
            base_indices.push(harmony_indices[i % harmony_indices.len()]);
        }
        if !bass_indices.is_empty() {
            base_indices.push(bass_indices[i % bass_indices.len()]);
        }
        sections.push(Section {
            name,
            start_beat: start,
            beats,
            base_indices,
            intensity,
            transition: i + 1 < total_sections,
        });
        start += beats;
    }

    Arrangement {
        bases: bases.to_vec(),
        sections,
        melody,
        total_beats: start,
        layers: cfg.layers.clone(),
        seed: cfg.seed,
    }
}

fn score_functions(functions: &[codetune_core::FunctionInfo]) -> Vec<codetune_core::FunctionInfo> {
    let mut ordered = functions.to_vec();
    ordered.sort_by_key(|f| (f.start_line, f.depth));
    ordered
}

fn layer_gain(layers: &LayerLevels, kind: BaseKind) -> f32 {
    match kind {
        BaseKind::Rhythm => layers.rhythm,
        BaseKind::Bass => layers.bass,
        BaseKind::Harmony => layers.harmony,
        BaseKind::Melody => layers.melody,
    }
}

/// Aplana el arreglo a una lista de notas absolutas (útil para render y MIDI).
pub fn flatten_arrangement(arr: &Arrangement) -> Vec<NoteEvent> {
    let mut out = Vec::new();
    for section in &arr.sections {
        let section_end = section.start_beat + section.beats;
        for &base_index in &section.base_indices {
            let Some(base) = arr.bases.get(base_index) else {
                continue;
            };
            if base.kind == BaseKind::Melody || base.loop_beats <= 0.0 {
                continue;
            }
            let gain = layer_gain(&arr.layers, base.kind) * section.intensity;
            let repeats = (section.beats / base.loop_beats).ceil() as usize + 1;
            'repeats: for r in 0..repeats {
                let offset = section.start_beat + r as f64 * base.loop_beats;
                for note in &base.notes {
                    let start = offset + note.start;
                    if start >= section_end - 0.0001 {
                        break 'repeats;
                    }
                    if start < section.start_beat - 0.0001 {
                        continue;
                    }
                    let mut copy = note.clone();
                    copy.start = start;
                    copy.duration = copy.duration.min(section_end - start).max(0.01);
                    copy.velocity =
                        ((copy.velocity as f32 * gain).round() as i32).clamp(1, 127) as u8;
                    out.push(copy);
                }
            }
        }
        // Transición: redoble suave antes de la siguiente sección.
        if section.transition && section_end - 0.5 >= section.start_beat {
            for k in 0..2 {
                out.push(drum(
                    out.len(),
                    section_end - 0.5 + k as f64 * 0.25,
                    0.06,
                    38,
                    (70.0 * section.intensity) as u8,
                    "snare",
                ));
            }
        }
    }

    // Melodía: se comprime o estira para encajar en la duración del arreglo.
    let melody_end = total_beats(&arr.melody).max(0.001);
    let scale = if arr.total_beats > 0.0 {
        (arr.total_beats / melody_end).min(1.0)
    } else {
        1.0
    };
    let melody_gain = arr.layers.melody.clamp(0.0, 1.0);
    for note in &arr.melody {
        let mut copy = note.clone();
        copy.start = note.start * scale;
        copy.duration = (note.duration * scale).max(0.03);
        copy.velocity = ((copy.velocity as f32 * melody_gain).round() as i32).clamp(1, 127) as u8;
        out.push(copy);
    }

    out.sort_by(|a, b| {
        a.start
            .partial_cmp(&b.start)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.midi.cmp(&b.midi))
    });
    out
}

/// Renderiza el arreglo completo a un buffer estéreo.
pub fn render_arrangement(arr: &Arrangement, cfg: &MusicConfig) -> AudioBuffer {
    let notes = flatten_arrangement(arr);
    synth::render_all(&notes, cfg)
}

/// Exporta el arreglo a MIDI (formato 1, un track, PPQ 480).
pub fn export_midi(arr: &Arrangement, path: &Path, tempo: u32) -> Result<(), ArrangeError> {
    const PPQ: u32 = 480;
    let notes = flatten_arrangement(arr);
    let mut events: Vec<(u64, u8, MidiMessage)> = Vec::with_capacity(notes.len() * 2);
    for note in &notes {
        let start_tick = (note.start * PPQ as f64).round().max(0.0) as u64;
        let end_tick = ((note.start + note.duration) * PPQ as f64)
            .round()
            .max(start_tick as f64 + 1.0) as u64;
        let key = u7::try_from(note.midi.min(127)).unwrap_or(u7::new(60));
        let vel = u7::try_from(note.velocity.min(127)).unwrap_or(u7::new(64));
        events.push((start_tick, 1, MidiMessage::NoteOn { key, vel }));
        events.push((
            end_tick,
            0,
            MidiMessage::NoteOff {
                key,
                vel: u7::new(0),
            },
        ));
    }
    events.sort_by_key(|(tick, order, _)| (*tick, *order));

    let mut track: Vec<TrackEvent<'_>> = Vec::with_capacity(events.len() + 3);
    let tempo_us = (60_000_000f64 / tempo.max(1) as f64).round().max(1.0) as u32;
    track.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::new(tempo_us.min(0xFF_FFFF)))),
    });
    track.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::TimeSignature(4, 2, 24, 8)),
    });
    let mut last_tick = 0u64;
    for (tick, _, message) in events {
        let delta = tick.saturating_sub(last_tick).min(0x0FFF_FFFF) as u32;
        last_tick = tick;
        track.push(TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::Midi {
                channel: u4::new(0),
                message,
            },
        });
    }
    track.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });

    let header = Header::new(Format::SingleTrack, Timing::Metrical(u15::new(PPQ as u16)));
    let smf = Smf {
        header,
        tracks: vec![track],
    };
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    smf.save(path)
        .map_err(|e| ArrangeError::Midi(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use codetune_core::parse_rules;
    use codetune_core::resolve;
    use codetune_core::PROFILE_DEFAULT;
    use codetune_core::{analyze_structure, tokenize, Lang};
    use codetune_theory::{quantize, MusicConfig};

    fn pipeline(source: &str) -> (CodeStructure, Vec<NoteEvent>, MusicConfig) {
        let rules = parse_rules(PROFILE_DEFAULT).unwrap();
        let tokens = tokenize(source, Lang::Rust);
        let structure = analyze_structure(&tokens);
        let events = resolve(&tokens, &rules);
        let music = MusicConfig::default();
        let notes = quantize(&events, &music);
        (structure, notes, music)
    }

    const SRC: &str = r#"
fn helper(n: i32) -> i32 {
    let mut total = 0;
    for i in 0..n {
        if i % 2 == 0 {
            total += i;
        }
    }
    total
}

fn main() {
    for _ in 0..3 {
        println!("{}", helper(4));
    }
}
"#;

    #[test]
    fn builds_rhythm_base_with_expected_loop_and_layers() {
        let (structure, notes, music) = pipeline(SRC);
        let cfg = ArrangeConfig {
            beats_per_bar: music.beats_per_bar(),
            tempo: music.tempo,
            loop_bars: 4,
            ..Default::default()
        };
        let bases = build_bases(&structure, &notes, &cfg);
        let rhythm = bases.iter().find(|b| b.kind == BaseKind::Rhythm).unwrap();
        assert_eq!(rhythm.loop_beats, 16.0);
        assert!(!rhythm.notes.is_empty());
        assert!(rhythm.layers >= 2);
        assert!(rhythm.notes.iter().all(|n| n.start < rhythm.loop_beats));
        assert!(bases.iter().any(|b| b.kind == BaseKind::Harmony));
        assert!(bases.iter().any(|b| b.kind == BaseKind::Bass));
        assert!(bases.iter().any(|b| b.kind == BaseKind::Melody));
    }

    #[test]
    fn nesting_adds_one_layer_per_depth_without_base_explosion() {
        let flat = "fn f() { for i in 0..2 { println!(\"{}\", i); } }\n";
        let nested = "fn f() { for i in 0..2 { for j in 0..2 { println!(\"{}{}\", i, j); } } }\n";
        let (s1, n1, m1) = pipeline(flat);
        let (s2, n2, m2) = pipeline(nested);
        let cfg = ArrangeConfig {
            beats_per_bar: m1.beats_per_bar(),
            ..Default::default()
        };
        let cfg2 = ArrangeConfig {
            beats_per_bar: m2.beats_per_bar(),
            ..cfg.clone()
        };
        let b1 = build_bases(&s1, &n1, &cfg);
        let b2 = build_bases(&s2, &n2, &cfg2);
        let max_layers = |b: &[Base]| b.iter().map(|x| x.layers).max().unwrap_or(0);
        assert_eq!(max_layers(&b2), max_layers(&b1) + 1);
        assert!(b2.len() <= b1.len() + 4);
    }

    #[test]
    fn empty_function_does_not_break_arrangement() {
        let (structure, notes, music) = pipeline("fn empty() {}\n");
        let cfg = ArrangeConfig {
            beats_per_bar: music.beats_per_bar(),
            ..Default::default()
        };
        let bases = build_bases(&structure, &notes, &cfg);
        let arr = build_arrangement(&bases, &structure, &cfg);
        assert!(!arr.sections.is_empty());
        let _ = render_arrangement(&arr, &music);
    }

    #[test]
    fn target_duration_compresses_but_keeps_sections() {
        let (structure, notes, music) = pipeline(SRC);
        let cfg_full = ArrangeConfig {
            beats_per_bar: music.beats_per_bar(),
            tempo: music.tempo,
            ..Default::default()
        };
        let bases = build_bases(&structure, &notes, &cfg_full);
        let full = build_arrangement(&bases, &structure, &cfg_full);
        let cfg_short = ArrangeConfig {
            target_seconds: Some(6.0),
            ..cfg_full.clone()
        };
        let short = build_arrangement(&bases, &structure, &cfg_short);
        assert!(short.total_beats < full.total_beats);
        assert!(short.sections.len() >= 2);
        assert!(short.total_beats <= 6.0 * music.tempo as f64 / 60.0 + 1.0);
    }

    #[test]
    fn arrangement_render_is_deterministic() {
        let (structure, notes, music) = pipeline(SRC);
        let cfg = ArrangeConfig {
            beats_per_bar: music.beats_per_bar(),
            tempo: music.tempo,
            ..Default::default()
        };
        let bases = build_bases(&structure, &notes, &cfg);
        let arr = build_arrangement(&bases, &structure, &cfg);
        let a = render_arrangement(&arr, &music);
        let b = render_arrangement(&arr, &music);
        assert_eq!(a.hash(), b.hash());
        assert!(a.peak() <= 0.99);
    }

    #[test]
    fn midi_export_writes_a_file() {
        let (structure, notes, music) = pipeline(SRC);
        let cfg = ArrangeConfig {
            beats_per_bar: music.beats_per_bar(),
            tempo: music.tempo,
            ..Default::default()
        };
        let bases = build_bases(&structure, &notes, &cfg);
        let arr = build_arrangement(&bases, &structure, &cfg);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("music.mid");
        export_midi(&arr, &path, music.tempo).unwrap();
        assert!(std::fs::metadata(&path).unwrap().len() > 20);
    }
}
