//! `codetune-synth`: síntesis por software en Rust puro, offline y determinista.
//!
//! No usa samples grabados ni hardware de audio. El render a archivo es el modo
//! principal; `cpal` vive en la crate CLI como modo en vivo opcional.

use codetune_theory::{MusicConfig, NoteEvent};
use hound::{SampleFormat, WavSpec, WavWriter};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SynthError {
    #[error("E_SYNTH: {0}")]
    Synth(String),
    #[error("E_IO: {0}")]
    Io(#[from] std::io::Error),
    #[error("E_WAV: {0}")]
    Wav(#[from] hound::Error),
}

/// Buffer de audio intercalado (por defecto estéreo).
#[derive(Debug, Clone, PartialEq)]
pub struct AudioBuffer {
    pub sample_rate: u32,
    pub channels: u16,
    pub data: Vec<f32>,
}

impl AudioBuffer {
    pub fn silent(sample_rate: u32, channels: u16, frames: usize) -> Self {
        Self {
            sample_rate,
            channels,
            data: vec![0.0; frames * channels as usize],
        }
    }

    pub fn frames(&self) -> usize {
        if self.channels == 0 {
            0
        } else {
            self.data.len() / self.channels as usize
        }
    }

    pub fn duration_secs(&self) -> f64 {
        self.frames() as f64 / self.sample_rate as f64
    }

    pub fn peak(&self) -> f32 {
        self.data.iter().fold(0.0f32, |a, &x| a.max(x.abs()))
    }

    /// Limitador suave para evitar clipping sin cambiar el carácter.
    pub fn soft_limit(&mut self) {
        for sample in &mut self.data {
            *sample = (*sample * 1.05).tanh();
        }
    }

    pub fn apply_gain(&mut self, gain: f32) {
        for sample in &mut self.data {
            *sample *= gain;
        }
    }

    pub fn write_wav(&self, path: &Path) -> Result<(), SynthError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let spec = WavSpec {
            channels: self.channels.max(1),
            sample_rate: self.sample_rate,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        let mut writer = WavWriter::create(path, spec)?;
        for &sample in &self.data {
            let clipped = sample.clamp(-1.0, 1.0);
            writer.write_sample((clipped * i16::MAX as f32) as i16)?;
        }
        writer.finalize()?;
        Ok(())
    }

    /// Hash FNV-1a del audio cuantizado a i16, útil para regresión determinista.
    pub fn hash(&self) -> u64 {
        let mut hash = 0xcbf29ce484222325u64;
        for &sample in &self.data {
            let v = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            for byte in v.to_le_bytes() {
                hash ^= byte as u64;
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
        hash
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstrumentKind {
    Lead,
    Pad,
    Pluck,
    Bass,
    Kick,
    Snare,
    HiHat,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Instrument {
    pub name: String,
    pub kind: InstrumentKind,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub fm_ratio: f32,
    pub fm_depth: f32,
    pub cutoff: f32,
    pub gain: f32,
}

impl Instrument {
    fn new(
        name: &str,
        kind: InstrumentKind,
        attack: f32,
        decay: f32,
        sustain: f32,
        release: f32,
    ) -> Self {
        Self {
            name: name.to_string(),
            kind,
            attack,
            decay,
            sustain,
            release,
            fm_ratio: 2.0,
            fm_depth: 0.0,
            cutoff: 0.25,
            gain: 0.8,
        }
    }
}

pub fn presets() -> Vec<Instrument> {
    vec![
        Instrument::new("lead", InstrumentKind::Lead, 0.005, 0.08, 0.65, 0.12),
        {
            let mut pad = Instrument::new("pad", InstrumentKind::Pad, 0.25, 0.4, 0.7, 0.8);
            pad.fm_ratio = 1.5;
            pad.fm_depth = 0.6;
            pad.gain = 0.55;
            pad
        },
        {
            let mut pluck = Instrument::new("pluck", InstrumentKind::Pluck, 0.001, 0.2, 0.0, 0.25);
            pluck.cutoff = 0.5;
            pluck.gain = 0.75;
            pluck
        },
        {
            let mut bass = Instrument::new("bass", InstrumentKind::Bass, 0.005, 0.15, 0.6, 0.1);
            bass.cutoff = 0.08;
            bass.gain = 0.9;
            bass
        },
        {
            let mut kick = Instrument::new("kick", InstrumentKind::Kick, 0.001, 0.18, 0.0, 0.05);
            kick.gain = 1.0;
            kick
        },
        {
            let mut snare = Instrument::new("snare", InstrumentKind::Snare, 0.001, 0.12, 0.0, 0.08);
            snare.gain = 0.8;
            snare
        },
        {
            let mut hat = Instrument::new("hihat", InstrumentKind::HiHat, 0.001, 0.04, 0.0, 0.02);
            hat.gain = 0.45;
            hat
        },
    ]
}

/// Mapea un `timbre_hint` simbólico a un preset concreto.
pub fn instrument_for(timbre: &str) -> Instrument {
    let key = timbre.trim().to_ascii_lowercase();
    match key.as_str() {
        "lead" | "square" | "8bit" | "chip" => presets()[0].clone(),
        "pad" | "fm" | "warm" | "text" => presets()[1].clone(),
        "pluck" | "guitar" | "string" | "kalimba" => presets()[2].clone(),
        "bass" | "saw" | "sub" => presets()[3].clone(),
        "kick" | "bombo" => presets()[4].clone(),
        "snare" | "caja" => presets()[5].clone(),
        "hihat" | "hat" | "cymbal" => presets()[6].clone(),
        "perc" | "percussion" | "drum" => presets()[5].clone(),
        _ => presets()[0].clone(),
    }
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.max(1) ^ 0x9e3779b97f4a7c15)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

fn midi_to_freq(midi: u8) -> f32 {
    440.0 * 2f32.powf((midi as f32 - 69.0) / 12.0)
}

fn adsr(t: f32, dur: f32, inst: &Instrument) -> f32 {
    let a = inst.attack.max(0.001);
    let d = inst.decay.max(0.001);
    let r = inst.release.max(0.001);
    if t < a {
        t / a
    } else if t < a + d {
        let k = (t - a) / d;
        1.0 + (inst.sustain - 1.0) * k
    } else if t < dur {
        inst.sustain
    } else if t < dur + r {
        inst.sustain * (1.0 - (t - dur) / r)
    } else {
        0.0
    }
}

fn osc(wave: InstrumentKind, phase: f32) -> f32 {
    match wave {
        InstrumentKind::Lead => {
            // Cuadrada suavizada con un toque de 8-bit.
            let s: f32 = if phase.sin() >= 0.0 { 1.0 } else { -1.0 };
            (s * 4.0).round() / 4.0
        }
        InstrumentKind::Pad => phase.sin() + 0.35 * (phase * 1.5).sin(),
        InstrumentKind::Pluck => phase.sin(),
        InstrumentKind::Bass => 2.0 * (phase / TAU - (phase / TAU + 0.5).floor()),
        _ => phase.sin(),
    }
}

/// Renderiza un evento a mono. `seconds_per_beat` permite convertir beats a segundos.
pub fn render_sample_at(
    note: &NoteEvent,
    instrument: &Instrument,
    sr: u32,
    seconds_per_beat: f64,
) -> Vec<f32> {
    let dur = (note.duration * seconds_per_beat).max(0.02) as f32;
    let inst = instrument;
    let release = inst.release.max(0.001);
    let frames = ((dur + release) * sr as f32).ceil() as usize + 2;
    let mut out = vec![0.0f32; frames];
    let vel = (note.velocity as f32 / 127.0).clamp(0.0, 1.0);
    let seed = 0x51ed_2701_9a3c_b4f1u64
        ^ (note.index as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (note.midi as u64) << 32;

    match inst.kind {
        InstrumentKind::Kick => render_kick(&mut out, sr, vel, inst),
        InstrumentKind::Snare => render_snare(&mut out, sr, vel, inst, seed),
        InstrumentKind::HiHat => render_hihat(&mut out, sr, vel, inst, seed),
        InstrumentKind::Pluck => {
            render_pluck(&mut out, sr, dur, vel, inst, midi_to_freq(note.midi), seed)
        }
        _ => {
            let freq = midi_to_freq(note.midi);
            let mut phase = 0.0f32;
            let mut lp = 0.0f32;
            let mut rng = Rng::new(seed);
            let mut _noise_lp = 0.0f32;
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f32 / sr as f32;
                let mut s = match inst.kind {
                    InstrumentKind::Pad => {
                        let mod_phase = TAU * freq * inst.fm_ratio * t;
                        let drift = rng.next_f32() * 0.0008;
                        (TAU * freq * t * (1.0 + drift)).sin()
                            + inst.fm_depth * 0.5 * mod_phase.sin()
                    }
                    _ => {
                        phase += TAU * freq / sr as f32;
                        if phase > TAU {
                            phase -= TAU;
                        }
                        osc(inst.kind, phase)
                    }
                };
                if inst.kind == InstrumentKind::Bass {
                    // Filtro paso bajo de un polo.
                    let alpha = inst.cutoff.clamp(0.001, 0.99);
                    lp += alpha * (s - lp);
                    s = lp;
                }
                *sample = s * adsr(t, dur, inst) * vel * inst.gain;
            }
        }
    }
    out
}

/// Renderiza un sample con tempo implícito de 120 BPM (0.5 s por negra).
pub fn render_sample(note: &NoteEvent, instrument: &Instrument, sr: u32) -> Vec<f32> {
    render_sample_at(note, instrument, sr, 0.5)
}

fn render_kick(out: &mut [f32], sr: u32, vel: f32, inst: &Instrument) {
    let mut phase = 0.0f32;
    for (i, sample) in out.iter_mut().enumerate() {
        let t = i as f32 / sr as f32;
        let freq = 45.0 + 120.0 * (-t * 28.0).exp();
        phase += TAU * freq / sr as f32;
        let env = (-t * 18.0).exp();
        *sample = phase.sin() * env * vel * inst.gain;
    }
}

fn render_snare(out: &mut [f32], sr: u32, vel: f32, inst: &Instrument, seed: u64) {
    let mut rng = Rng::new(seed);
    let mut phase = 0.0f32;
    for (i, sample) in out.iter_mut().enumerate() {
        let t = i as f32 / sr as f32;
        phase += TAU * 180.0 / sr as f32;
        let env = (-t * 24.0).exp();
        let noise = rng.next_f32();
        *sample = (noise * 0.8 + phase.sin() * 0.35) * env * vel * inst.gain;
    }
}

fn render_hihat(out: &mut [f32], sr: u32, vel: f32, inst: &Instrument, seed: u64) {
    let mut rng = Rng::new(seed);
    let mut prev = 0.0f32;
    for (i, sample) in out.iter_mut().enumerate() {
        let t = i as f32 / sr as f32;
        let env = (-t * 60.0).exp();
        let noise = rng.next_f32();
        let hp = noise - prev;
        prev = noise;
        *sample = hp * env * vel * inst.gain;
    }
}

fn render_pluck(
    out: &mut [f32],
    sr: u32,
    dur: f32,
    vel: f32,
    inst: &Instrument,
    freq: f32,
    seed: u64,
) {
    let len = ((sr as f32 / freq.max(20.0)).max(2.0)) as usize;
    let mut rng = Rng::new(seed);
    let mut delay: Vec<f32> = (0..len).map(|_| rng.next_f32()).collect();
    let mut pos = 0usize;
    let damping = 0.995f32;
    for (i, sample) in out.iter_mut().enumerate() {
        let t = i as f32 / sr as f32;
        let env = (-t * 6.0).exp();
        let current = delay[pos];
        let next = (delay[pos] + delay[(pos + 1) % len]) * 0.5 * damping;
        delay[pos] = next;
        pos = (pos + 1) % len;
        *sample = current * env * vel * inst.gain;
    }
    let _ = dur;
}

/// Renderiza todas las notas mezcladas en un buffer estéreo 44.1 kHz (o el SR configurado).
pub fn render_all(notes: &[NoteEvent], cfg: &MusicConfig) -> AudioBuffer {
    render_all_with_gain(notes, cfg, 1.0)
}

pub fn render_all_with_gain(notes: &[NoteEvent], cfg: &MusicConfig, gain: f32) -> AudioBuffer {
    let sr = cfg.sample_rate.max(8_000);
    let spb = 60.0 / cfg.tempo.max(1) as f64;
    let end_beat = notes
        .iter()
        .map(|n| n.start + n.duration)
        .fold(0.0f64, f64::max);
    let frames = ((end_beat * spb + 1.0) * sr as f64).ceil() as usize;
    let mut buffer = AudioBuffer::silent(sr, 2, frames);

    let mut cache: std::collections::BTreeMap<String, Instrument> =
        std::collections::BTreeMap::new();
    for note in notes {
        let inst = cache
            .entry(note.timbre.clone())
            .or_insert_with(|| instrument_for(&note.timbre))
            .clone();
        let mono = render_sample_at(note, &inst, sr, spb);
        let start_frame = (note.start * spb * sr as f64).round().max(0.0) as usize;
        let pan = pan_for(&note.timbre);
        let left = ((1.0 - pan) * 0.5).sqrt();
        let right = ((1.0 + pan) * 0.5).sqrt();
        for (i, &sample) in mono.iter().enumerate() {
            let frame = start_frame + i;
            if frame >= buffer.frames() {
                break;
            }
            let idx = frame * 2;
            buffer.data[idx] += sample * left * gain;
            buffer.data[idx + 1] += sample * right * gain;
        }
    }
    buffer.soft_limit();
    buffer
}

fn pan_for(timbre: &str) -> f32 {
    match timbre.trim().to_ascii_lowercase().as_str() {
        "pad" => -0.25,
        "pluck" | "guitar" => 0.25,
        "bass" => 0.0,
        "hihat" | "hat" => 0.15,
        _ => 0.0,
    }
}

/// Exporta un WAV mono o estéreo.
pub fn write_wav(buffer: &AudioBuffer, path: &Path) -> Result<(), SynthError> {
    buffer.write_wav(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(index: usize, midi: u8, duration: f64) -> NoteEvent {
        NoteEvent {
            index,
            start: index as f64 * duration,
            duration,
            midi,
            velocity: 100,
            timbre: "lead".into(),
            tags: vec![],
            text: "x".into(),
            line: 1,
        }
    }

    #[test]
    fn instruments_are_mapped_from_timbre_hints() {
        assert_eq!(instrument_for("lead").kind, InstrumentKind::Lead);
        assert_eq!(instrument_for("pluck").kind, InstrumentKind::Pluck);
        assert_eq!(instrument_for("pad").kind, InstrumentKind::Pad);
        assert_eq!(instrument_for("bass").kind, InstrumentKind::Bass);
        assert_eq!(instrument_for("kick").kind, InstrumentKind::Kick);
        assert_eq!(instrument_for("desconocido").kind, InstrumentKind::Lead);
    }

    #[test]
    fn rendered_length_matches_duration_and_release() {
        let inst = instrument_for("lead");
        let n = note(0, 69, 1.0);
        let buf = render_sample(&n, &inst, 44_100);
        let expected = (0.5 + inst.release) * 44_100.0;
        assert!((buf.len() as f32 - expected).abs() < 10.0);
        assert!(buf.iter().all(|s| s.is_finite()));
        assert!(buf.iter().any(|s| s.abs() > 0.001));
    }

    #[test]
    fn every_preset_renders_deterministically() {
        for inst in presets() {
            let n = note(3, 60, 0.5);
            let a = render_sample(&n, &inst, 22_050);
            let b = render_sample(&n, &inst, 22_050);
            assert_eq!(a, b, "preset {} no es determinista", inst.name);
        }
    }

    #[test]
    fn render_all_mixes_and_limits() {
        let cfg = MusicConfig {
            tempo: 120,
            sample_rate: 22_050,
            ..Default::default()
        };
        let notes: Vec<_> = (0..8).map(|i| note(i, 48 + i as u8 * 2, 0.25)).collect();
        let buf = render_all(&notes, &cfg);
        assert!(buf.duration_secs() > 1.0);
        assert!(buf.peak() <= 0.99);
        assert_ne!(buf.hash(), 0);
    }

    #[test]
    fn wav_roundtrip_is_deterministic() {
        let cfg = MusicConfig {
            sample_rate: 22_050,
            ..Default::default()
        };
        let buf = render_all(&[note(0, 60, 0.5)], &cfg);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.wav");
        buf.write_wav(&path).unwrap();
        let bytes1 = std::fs::read(&path).unwrap();
        buf.write_wav(&path).unwrap();
        let bytes2 = std::fs::read(&path).unwrap();
        assert_eq!(bytes1, bytes2);
        assert!(bytes1.len() > 44);
    }

    #[test]
    fn changing_note_changes_hash() {
        let cfg = MusicConfig::default();
        let a = render_all(&[note(0, 60, 0.5)], &cfg);
        let b = render_all(&[note(0, 64, 0.5)], &cfg);
        assert_ne!(a.hash(), b.hash());
    }
}
