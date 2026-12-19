# Índice — `codetune`: música generada desde código (CLI, Rust)

> Ubicación: `docs/plans/`. Las rutas mencionadas son relativas a la raíz del repositorio.
> Documento histórico de planificación: el README y `CHANGELOG.md` describen el estado actual.

Nombre de trabajo: **codetune** (verifica disponibilidad en crates.io antes de publicar).

## La idea en una frase

Leer código fuente como texto, convertir sus tokens (palabras clave, operadores, identificadores, literales, estructura) en eventos musicales mediante **reglas por defecto más reglas personalizables por término/símbolo/valor**, y subir tres escalones: **sonidos puntuales → samples → bases (loops) → música instrumental completa**, sin voz, con un motor ligero y determinista.

## Referencias estudiadas y qué se toma de cada una

| Proyecto | Qué hace | Qué tomamos |
| --- | --- | --- |
| SONIFYSYS / sonifycode (Tone.js + Shiki) | Tokeniza el código con un motor real de resaltado y mapea cada tipo de token a un elemento musical, con varios presets de síntesis | Tokenizar por **tipo de token**, no por carácter suelto; varios "presets" de sonido intercambiables |
| Code2Music | Tokens → escala/acordes/progresión (con estilos como jazz) → partitura (Alda) → MIDI → audio | La **secuencia de capas**: teoría musical entre el token y el audio, nunca token → audio directo; exportar también a MIDI como formato intermedio inspeccionable |
| `sing` (crate Rust) | CLI mínima que ya convierte texto en sonido con `rodio` | Que una CLI en Rust, pequeña y sin fricción, es viable y rápida de arrancar |
| `tunes` (crate Rust) | Teoría musical + síntesis + DSL de composición, sin dependencias de runtime, con rendimiento alto en CPU | Arquitectura de referencia para el motor: capas separadas de teoría, síntesis e instrumentos, todo en Rust puro |

## Decisiones de diseño

1. **Determinismo primero:** el mapeo código → música es una función pura de (tokens, reglas, semilla); nada de aleatoriedad sin semilla explícita. Esto permite probar el motor como cualquier otra librería.
2. **Tres niveles de reglas de sonorización**, en este orden de prioridad: regla por **valor exacto** (p. ej. el identificador `TODO` o el número `42`) → regla por **término/categoría** (palabra clave `if`, operador `+`, tipo de literal) → regla **por defecto** del tipo de token. Así "todo tiene un sonido por defecto, pero se puede alterar por término o por código/valor", tal como pediste.
3. **Cuatro capas de salida**, cada una construida sobre la anterior y cada una exportable por separado: **(a) eventos/sonidos puntuales** (un tono por token), **(b) samples** (un evento corto y texturizado, con envolvente e instrumento), **(c) bases** (patrones rítmicos/armónicos en loop derivados de la estructura del código: bucles, bloques, anidamiento), **(d) música** (arreglo completo con secciones, derivado de funciones/módulos del archivo), siempre instrumental.
4. **Ligereza:** síntesis por software en Rust puro (sin samples de audio pesados por defecto, sin muestras grabadas obligatorias), render fuera de tiempo real como modo normal, reproducción en vivo como extra opcional.
5. **El código nunca se ejecuta.** Solo se analiza como texto (léxico y, si se añade `tree-sitter`, sintáctico).

## Planes (orden de ejecución)

| Orden | Archivo | Entrega |
| --- | --- | --- |
| 1 | [`PLAN_00_BASE_Y_MOTOR_DE_REGLAS.md`](./PLAN_00_BASE_Y_MOTOR_DE_REGLAS.md) | Esqueleto del proyecto, analizador léxico, motor de reglas de sonorización (valor/término/defecto) y su formato de configuración |
| 2 | [`PLAN_A_TEORIA_MUSICAL_Y_SAMPLES.md`](./PLAN_A_TEORIA_MUSICAL_Y_SAMPLES.md) | Capa de teoría musical (escalas, acordes, ritmo) y síntesis de samples a partir de eventos |
| 3 | [`PLAN_B_BASES_Y_ARREGLO.md`](./PLAN_B_BASES_Y_ARREGLO.md) | Bases (loops) derivadas de la estructura del código y arreglo/composición final en secciones |
| 4 | [`PLAN_C_CLI_RENDIMIENTO_Y_RELEASE.md`](./PLAN_C_CLI_RENDIMIENTO_Y_RELEASE.md) | CLI interactiva, modo en vivo opcional, benchmarks, `start.sh`/`clean.sh`, empaquetado y documentación |

## Cómo usarlos con tu agente

Entrega los planes en orden; cada uno depende del anterior. Pide validación (`cargo test`, `clippy`, benchmark de referencia) antes de pasar al siguiente.

## Estado de implementación (2026-12-08)

Los cuatro planes están implementados en esta raíz:

| Plan | Estado | Dónde |
| --- | --- | --- |
| 00 · Base y motor de reglas | Completo | `crates/core` |
| A · Teoría y samples | Completo | `crates/theory`, `crates/synth` |
| B · Bases y arreglo | Completo | `crates/arrange` |
| C · CLI, rendimiento y release | Completo | `crates/cli`, `start.sh`, `preflight.sh`, `clean.sh`, `Dockerfile` |
| Web · React + Axum | Completo | `crates/server`, `web/`, `web.sh`, `Dockerfile.web` |

Artefactos de cierre:

- `README.md` (EN), `README.es.md` (ES) y `CHANGELOG.md`.
- `docs/PERFORMANCE.md` con cifras medidas y gate de CI.
- `docs/EXAMPLES.md` + `examples/generate.sh`: tres piezas reproducibles
  (`reference.rs`, `fizzbuzz.py`, `bubble_sort.c`) con sus hashes.
- `.github/workflows/ci.yml`: fmt, clippy, tests, scripts, build de la web y
  gate de rendimiento.
- `LICENSE-MIT` y `LICENSE-APACHE`; `.gitignore` para `target/`, `.local/`,
  `output/`, `web/node_modules/` y `web/dist/`.
- Bench de `criterion` en `crates/synth/benches/render.rs`.
- Menú interactivo con banner, estado de sesión y ajustes (tonalidad, escala,
  tempo, duración, frecuencia, semilla, perfil de reglas).
- Interfaz web local (React 19 + TypeScript + Vite + Tailwind v4) con CodeMirror,
  controles musicales, análisis, reproductor wavesurfer y descargas WAV/MIDI.
  `./start.sh` abre el menú CLI por defecto; `./start.sh --web` la compila y sirve.
- API Axum: `/api/health`, `/api/meta`, `/api/examples`, `/api/analyze`,
  `/api/compose` y `/api/midi`; sirve `web/dist` como SPA.
- Verificación: `cargo test --locked --workspace`, `cargo fmt --all --check`,
  `cargo clippy --locked --workspace --all-targets -- -D warnings`,
  `npm run build`, `bash -n` de los scripts, imagen Docker CLI y web construidas
  y probadas. ✅ Verificado (2026-12-13): `--features live` compila con
  cabeceras ALSA de usuario (`libasound2-dev` extraído en `/tmp/alsa-dev`,
  `PKG_CONFIG_PATH=/tmp/alsa-pkg RUSTFLAGS="-L /tmp/alsa-dev/usr/lib/x86_64-linux-gnu"`);
  `cargo test --features live -p codetune-cli` pasa (8 tests) y `codetune play` responde.

