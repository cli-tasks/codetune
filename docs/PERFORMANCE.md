# Rendimiento y ligereza — `codetune`

Objetivo del proyecto: **CPU y RAM mínimas, cero GPU, arranque instantáneo**.
Este documento mide ese presupuesto con un caso reproducible y define el umbral
que `codetune bench` usa como *gate* de regresión en CI.

## Entorno de medida

| | |
| --- | --- |
| Fecha | 2026-12-07 |
| CPU | Intel Core i5-1035G4 @ 1.10 GHz (8 hilos) |
| RAM | 5.8 GiB (WSL2) |
| SO | Linux 6.18 (WSL2), x86_64 |
| Rust | rustc 1.93.1, cargo 1.93.1 |
| Perfil | `release` (LTO, `codegen-units = 1`, `strip = symbols`) |
| Salida | 44.1 kHz estéreo, 16 bits |

## Caso de referencia

`examples/reference.rs` (algoritmo de ordenación comentado, 751 tokens) con
`--duration 60s` y la configuración por defecto (`C minor`, 120 BPM, semilla 1).
El arreglo resultante dura **53.0 s** (se ajusta al final de la última sección,
no al segundo exacto).

```bash
cargo build --release -p codetune-cli
./target/release/codetune bench examples/reference.rs --duration 60s --json
```

`bench` informa tiempo total, pico de RSS (`VmHWM` de `/proc/self/status`),
duración de audio, factor de tiempo real y hash del WAV.

## Resultados (3 ejecuciones)

| Ejecución | Tiempo | Audio | Factor | Pico RSS | Hash |
| --- | ---: | ---: | ---: | ---: | --- |
| 1 | 620 ms | 53.0 s | 85× tiempo real | 24.3 MiB | `d56ac5b1bb71cbb8` |
| 2 | 579 ms | 53.0 s | 91× tiempo real | 24.5 MiB | `d56ac5b1bb71cbb8` |
| 3 | 550 ms | 53.0 s | 96× tiempo real | 24.4 MiB | `d56ac5b1bb71cbb8` |

- Una pasada completa de ~1 minuto de audio tarda **≈0.6 s** en un solo hilo.
- El hash es idéntico entre ejecuciones: el render es **determinista byte a byte**.
- No hay GPU, ni hilos de audio, ni backend de audio en el render a archivo.

Umbral recomendado para CI (holgado, pero detecta regresiones grandes):

```bash
./target/release/codetune bench examples/reference.rs --duration 60s \
  --max-ms 5000 --max-rss-kb 65536
```

## Síntesis (`criterion`)

Benchmark del motor de síntesis con 1000 notas a 44.1 kHz estéreo:

```bash
cargo bench -p codetune-synth --bench render
```

| Benchmark | Mediana |
| --- | ---: |
| `render_all/1000_notas/44k` | ≈ 700 ms |

Equivale a ~125 s de audio: el render por software es ~180× más rápido que el
tiempo real en este equipo.

## Tamaño del binario

| Artefacto | Tamaño |
| --- | ---: |
| `target/release/codetune` (con símbolos) | 3.72 MiB (3 898 976 B) |
| `target/release/codetune` (stripped, perfil por defecto) | 1.72 MiB (1 800 808 B) |
| Dependencias transitivas (release, este target) | 85 crates |

El binario final no incluye FFmpeg ni muestras de audio: toda la síntesis es
software puro en Rust. `cpal` solo se compila con `--features live`.

## Cómo reproducir el pico de RSS

`codetune bench` lee `VmHWM` (pico residente) de `/proc/self/status` al terminar
el render. En sistemas sin `/proc` (macOS/Windows) el campo se omite y `--max-rss-kb`
no aplica; el límite de tiempo sigue funcionando.

## Limitaciones conocidas

- Medido en WSL2 sobre un portátil; los números absolutos varían por CPU.
- El hash es estable entre ejecuciones del mismo binario/target. Entre glibc y
  musl (por ejemplo, host vs Docker) puede cambiar porque `sin`/`exp`/`powf`
  provienen de la libm del sistema. Mismo target ⇒ mismo hash.
- El modo en vivo (`--features live`) depende del backend de audio del sistema y
  queda fuera de este presupuesto: aquí solo se mide el render a archivo.
- `--duration` es un objetivo: el arreglo cierra en el límite de la sección, por
  eso 60 s producen 53 s con este archivo.
