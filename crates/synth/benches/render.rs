//! Benchmark de referencia del motor de síntesis (criterion).
//!
//! Mide `render_all` con 1000 notas a 44.1 kHz estéreo, el caso que cita
//! `docs/PERFORMANCE.md`. Ejecuta con `cargo bench -p codetune-synth`.

use codetune_synth::render_all;
use codetune_theory::{MusicConfig, NoteEvent};
use criterion::{criterion_group, criterion_main, Criterion};

fn notes(count: usize) -> Vec<NoteEvent> {
    (0..count)
        .map(|i| NoteEvent {
            index: i,
            start: i as f64 * 0.25,
            duration: 0.5,
            midi: 48 + (i % 24) as u8,
            velocity: 60 + (i % 40) as u8,
            timbre: ["lead", "pluck", "bass", "pad"][i % 4].to_string(),
            tags: Vec::new(),
            text: String::new(),
            line: i % 80,
        })
        .collect()
}

fn bench_render_all(c: &mut Criterion) {
    let music = MusicConfig {
        sample_rate: 44_100,
        ..Default::default()
    };
    let notes = notes(1000);
    c.bench_function("render_all/1000_notas/44k", |b| {
        b.iter(|| render_all(&notes, &music))
    });
}

criterion_group!(benches, bench_render_all);
criterion_main!(benches);
