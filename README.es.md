# codetune

**Convierte código fuente en música instrumental determinista — sin voz, sin ejecutar el código, sin GPU.**

`codetune` lee un archivo como texto, lo tokeniza y traduce sus tokens a eventos
musicales mediante reglas por capas (valor exacto → término/categoría → defecto).
Nunca ejecuta, importa ni evalúa el código.

- **Determinista:** mismo archivo + reglas + semilla ⇒ WAV idéntico byte a byte
  en el mismo target/toolchain (las funciones trigonométricas y `exp` vienen de
  la libm del sistema, así que el hash puede cambiar entre glibc y musl).
- **Ligero:** síntesis software en Rust puro, binario de ~1.7 MiB sin símbolos,
  ~25 MiB de RSS y ~0.6 s por minuto de audio en un portátil.
- **Cuatro capas:** sonidos puntuales → samples → bases (loops) → arreglo completo.
- **Modo en vivo opcional:** por defecto renderiza a archivo; la reproducción en
  tiempo real solo si compilas con `--features live` y hay backend de audio.

El diseño y los planes originales de implementación viven en
[`docs/plans/00_INDICE_Y_ARQUITECTURA.md`](docs/plans/00_INDICE_Y_ARQUITECTURA.md).

## Inicio rápido

```bash
# Abre el menú interactivo de la CLI (toolchain local)
./start.sh

# O directo a un archivo
./start.sh -- compose examples/reference.rs --duration 60s -o output/music.wav

# O abre la interfaz web
./start.sh --web
```

Con Cargo directamente:

```bash
cargo build --release -p codetune-cli
./target/release/codetune analyze examples/reference.rs
./target/release/codetune compose examples/reference.rs --duration 60s -o output/music.wav

# Instala el binario en ~/.cargo/bin
cargo install --path crates/cli --locked
```

Deja tus archivos de código en `input/` (el menú interactivo los lista) o pasa
cualquier ruta. Hay tres demos reproducibles con sus hashes en
[`docs/EXAMPLES.md`](docs/EXAMPLES.md); regenera su audio con
`bash examples/generate.sh`.

`start.sh --mode auto|local|docker` elige Rust o Docker, ejecuta `preflight.sh`,
compila dentro del proyecto (nunca usa `sudo`) y deja el binario en
`.local/bin/codetune`. `clean.sh --outputs --build --cache --web --docker --all
--dry-run` borra artefactos generados preservando `input/`, `rules/`, `examples/`
y tu `codetune.toml`.

## Interfaz web

El repositorio también incluye una UI local en React sobre el mismo motor Rust:
editor CodeMirror con arrastrar y soltar, controles musicales, paneles de
análisis, reproductor con forma de onda y descargas WAV/MIDI. El texto viaja a un
servidor Axum local; nada sale de la máquina.

```bash
./start.sh --web              # http://127.0.0.1:8787
./start.sh --web --port 8788  # otro puerto
./web.sh                      # wrapper de start.sh --web
```

`--web` comprueba Node 22+, instala las dependencias del frontend la primera vez,
compila `web/dist`, compila `codetune-server` y sirve la app. Usa
`CODETUNE_SKIP_WEB_BUILD=1` para reutilizar el último build. `./start.sh` sin
opciones sigue arrancando solo el menú CLI.

También hay una imagen autocontenida:

```bash
docker build -f Dockerfile.web -t codetune-web:local .
docker run --rm -p 8787:8787 codetune-web:local
```

Para desarrollar el frontend, arranca API y Vite en dos terminales:

```bash
cargo run -p codetune-server          # 127.0.0.1:8787
cd web && npm install && npm run dev  # 127.0.0.1:5173, /api con proxy
```

El servidor escucha en loopback por defecto y expone:

| Endpoint | Respuesta |
| --- | --- |
| `GET /api/health` | Estado y versión |
| `GET /api/meta` | Tonalidades, escalas, perfiles, límites y valores por defecto |
| `GET /api/examples` | Las tres fuentes de ejemplo reproducibles |
| `POST /api/analyze` | Tokens, categorías, estructura, notas y eventos de muestra |
| `POST /api/compose` | `audio/wav` + cabeceras de metadatos `X-Codetune-*` |
| `POST /api/midi` | `audio/midi` |

En modo web los requests se limitan a 1 MiB de fuente y 300 s de audio
renderizado. Usa `--addr`, `--static` o `--examples` para cambiar los valores del
servidor. Los detalles del frontend están en [`web/README.md`](web/README.md).

## Las cuatro capas

| Capa | Comando | Salida |
| --- | --- | --- |
| Sonidos puntuales | `analyze` | Eventos resueltos por token (texto/JSON) |
| Samples | `sample --group-by event\|line` | Un WAV corto por evento o por línea |
| Bases (loops) | `base` | Loops rítmicos/armónicos derivados de la estructura |
| Música | `compose --midi out.mid` | Arreglo completo en secciones + MIDI opcional |

## Comandos

| Comando | Qué hace |
| --- | --- |
| `codetune` / `codetune menu` | Menú interactivo con ajustes de sesión |
| `codetune analyze <archivo> [--json]` | Tokens, estructura y eventos resueltos |
| `codetune sample <archivo> [-o dir]` | WAVs cortos (por evento o por línea) |
| `codetune base <archivo> [--loop-bars N]` | Archivos de loop |
| `codetune compose <archivo> [-o out.wav] [--midi out.mid]` | Pieza completa |
| `codetune play <archivo>` | Reproducción en vivo (requiere `--features live`) |
| `codetune bench [<archivo>] [--max-ms N] [--max-rss-kb N]` | Gate de rendimiento |
| `codetune rules check\|scaffold` | Valida o crea perfiles de reglas |

Flags globales: `--config <archivo>` (alias `--rules`), `--seed <u64>`, `--json`,
`--no-progress`. Códigos de salida: `0` ok, `1` error de operación, `2` uso
incorrecto, `3` herramienta/característica faltante, `130` cancelado.

## Perfiles de reglas

Las reglas se aplican por prioridad:

1. `[by_value]` — texto exacto (`TODO`, `42`, `main`)
2. `[by_term]` — término o categoría (`keyword:if`, `operator:+`, `comment`, `literal:number`)
3. `[defaults]` — reserva por categoría de token

```bash
codetune rules scaffold --profile chiptune   # crea ./codetune.toml
# edítalo y luego:
codetune compose examples/reference.rs --config codetune.toml
```

Un perfil también lleva la configuración musical:

```toml
[music]
key = "C"
scale = "minor"
tempo = 120
progression = ["i", "VI", "III", "VII"]
seed = 1
sample_rate = 44100

[by_term]
"keyword:if" = { pitch = 0.58, duration = 0.25, velocity = 0.8, timbre = "lead" }
```

Si existe `./codetune.toml`, se carga automáticamente.

## Instrumentos (`timbre`)

| Timbre | Alias |
| --- | --- |
| `lead` | `square`, `8bit`, `chip` |
| `pad` | `fm`, `warm`, `text` |
| `pluck` | `guitar`, `string`, `kalimba` |
| `bass` | `saw`, `sub` |
| `kick` | `bombo` |
| `snare` | `caja`, `perc`, `drum` |
| `hihat` | `hat`, `cymbal` |

## En vivo vs render

- **Render (por defecto):** no necesita backend de audio, más rápido que tiempo
  real, reproducible y apto para CI.
- **En vivo:** `./start.sh --live -- play examples/reference.rs` (o
  `cargo run --features live -- play …`). Requiere ALSA/PulseAudio/PipeWire,
  CoreAudio o WASAPI. Controles: `p` pausa, `+`/`-` volumen, `q` salir, `Ctrl+C`.

## Entrada soportada

Tokenizadores `auto`, `generic`, `clike`, `python`, `rust`; el lenguaje se detecta
por extensión y contenido. Solo análisis léxico (sin `tree-sitter`), tamaño máximo
configurable, rutas no confiables y nunca se siguen fuera del proyecto. Sin
telemetría ni red en tiempo de ejecución.

## Rendimiento

Ver [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) con las cifras medidas, el método
y el gate de regresión para CI. Resumen: 60 s de audio estéreo a 44.1 kHz en
~0.6 s, ~25 MiB de RSS pico, binario de 1.7 MiB sin símbolos y cero GPU.

## Desarrollo

```bash
cargo test --locked --workspace
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo bench -p codetune-synth --bench render
bash -n start.sh clean.sh preflight.sh web.sh
cd web && npm ci && npm run build
```

Estructura del workspace: `crates/core` (léxico, reglas, estructura),
`crates/theory` (escalas, acordes, cuantización), `crates/synth` (síntesis),
`crates/arrange` (bases, arreglo, MIDI), `crates/cli`, `crates/server` (API Axum
+ estáticos) y `web/` (React + TypeScript + Tailwind + CodeMirror + wavesurfer).

## Licencia

MIT OR Apache-2.0. Consulta [`LICENSE-MIT`](LICENSE-MIT) y
[`LICENSE-APACHE`](LICENSE-APACHE).
