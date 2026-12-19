# codetune

**Turn source code into deterministic instrumental music — no vocals, no execution, no GPU.**

`codetune` reads a source file as text, tokenizes it, and maps tokens to musical
events through layered rules (exact value → term/category → default). It never
runs, imports, or evaluates the code.

- **Deterministic:** same file + rules + seed ⇒ byte-identical WAV on the same
  target/toolchain (trig/exp come from the platform libm, so hashes can differ
  between glibc and musl builds).
- **Light:** pure-Rust software synthesis, ~1.7 MiB stripped binary, ~25 MiB RSS,
  one minute of audio rendered in ~0.6 s on a laptop CPU.
- **Four layers:** point sounds → samples → bases (loops) → full arrangement.
- **Live mode optional:** file render by default; real-time playback only if you
  build with `--features live` and have a system audio backend.

Design rationale and the original implementation plan live in
[`docs/plans/00_INDICE_Y_ARQUITECTURA.md`](docs/plans/00_INDICE_Y_ARQUITECTURA.md).

## Quick start

```bash
# Launch the interactive CLI menu (local toolchain)
./start.sh

# Or straight to a file
./start.sh -- compose examples/reference.rs --duration 60s -o output/music.wav

# Or launch the web interface instead
./start.sh --web
```

Plain Cargo:

```bash
cargo build --release -p codetune-cli
./target/release/codetune analyze examples/reference.rs
./target/release/codetune compose examples/reference.rs --duration 60s -o output/music.wav

# Install the binary in ~/.cargo/bin
cargo install --path crates/cli --locked
```

Drop your own code files in `input/` (the interactive menu lists them) or pass
any path. Three reproducible demos with hashes live in
[`docs/EXAMPLES.md`](docs/EXAMPLES.md); regenerate their audio with
`bash examples/generate.sh`.

`start.sh --mode auto|local|docker` picks Rust or Docker automatically, runs
`preflight.sh`, builds inside the project (never uses `sudo`) and drops the
binary in `.local/bin/codetune`. `clean.sh --outputs --build --cache --web
--docker --all --dry-run` removes generated artifacts while preserving
`input/`, `rules/`, `examples/` and your `codetune.toml`.

## Web interface

The repository also ships a local React UI on top of the same Rust engine: a
CodeMirror editor with drag/drop, musical controls, analysis panels, a waveform
player and WAV/MIDI downloads. Source text goes to a local Axum server; nothing
leaves the machine.

```bash
./start.sh --web              # http://127.0.0.1:8787
./start.sh --web --port 8788  # another port
./web.sh                      # compatibility wrapper for start.sh --web
```

`--web` checks Node 22+, installs frontend dependencies on first run, builds
`web/dist`, compiles `codetune-server` and serves the app. Set
`CODETUNE_SKIP_WEB_BUILD=1` to reuse the last build. Plain `./start.sh` still
starts only the CLI menu.

A self-contained container is also available:

```bash
docker build -f Dockerfile.web -t codetune-web:local .
docker run --rm -p 8787:8787 codetune-web:local
```

For frontend development, run the API and Vite in two terminals:

```bash
cargo run -p codetune-server          # 127.0.0.1:8787
cd web && npm install && npm run dev  # 127.0.0.1:5173, /api proxied
```

The server binds to loopback by default and exposes:

| Endpoint | Response |
| --- | --- |
| `GET /api/health` | Status and version |
| `GET /api/meta` | Keys, scales, profiles, limits and defaults |
| `GET /api/examples` | The three reproducible demo sources |
| `POST /api/analyze` | Tokens, categories, structure, notes and preview events |
| `POST /api/compose` | `audio/wav` plus `X-Codetune-*` metadata headers |
| `POST /api/midi` | `audio/midi` |

Requests are capped at 1 MiB of source and 300 s of rendered audio in web mode.
Use `--addr`, `--static` or `--examples` to change the server defaults. Frontend
details live in [`web/README.md`](web/README.md).

## The four layers

| Layer | Command | Output |
| --- | --- | --- |
| Point sounds | `analyze` | Resolved events per token (text/JSON) |
| Samples | `sample --group-by event\|line` | One short WAV per event or per line |
| Bases (loops) | `base` | Rhythmic/harmonic loops derived from code structure |
| Music | `compose --midi out.mid` | Full arrangement in sections + optional MIDI |

## Commands

| Command | What it does |
| --- | --- |
| `codetune` / `codetune menu` | Interactive menu with session settings |
| `codetune analyze <file> [--json]` | Tokens, structure and resolved events |
| `codetune sample <file> [-o dir]` | Short WAVs (per event or per line) |
| `codetune base <file> [--loop-bars N]` | Loop files |
| `codetune compose <file> [-o out.wav] [--midi out.mid]` | Full piece |
| `codetune play <file>` | Live playback (needs `--features live`) |
| `codetune bench [<file>] [--max-ms N] [--max-rss-kb N]` | Performance gate |
| `codetune rules check\|scaffold` | Validate or create rule profiles |

Global flags: `--config <file>` (alias `--rules`), `--seed <u64>`, `--json`,
`--no-progress`. Exit codes: `0` ok, `1` operation error, `2` bad usage,
`3` missing tool/feature, `130` cancelled.

## Rule profiles

Rules are layered, highest priority first:

1. `[by_value]` — exact text (`TODO`, `42`, `main`)
2. `[by_term]` — term or category (`keyword:if`, `operator:+`, `comment`, `literal:number`)
3. `[defaults]` — fallback per token category

```bash
codetune rules scaffold --profile chiptune   # writes ./codetune.toml
# edit it, then:
codetune compose examples/reference.rs --config codetune.toml
```

A profile also carries musical settings:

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

An existing `./codetune.toml` is picked up automatically.

## Instruments (`timbre`)

| Timbre | Aliases |
| --- | --- |
| `lead` | `square`, `8bit`, `chip` |
| `pad` | `fm`, `warm`, `text` |
| `pluck` | `guitar`, `string`, `kalimba` |
| `bass` | `saw`, `sub` |
| `kick` | `bombo` |
| `snare` | `caja`, `perc`, `drum` |
| `hihat` | `hat`, `cymbal` |

## Live playback vs render

- **Render (default):** no audio backend required, faster than real time,
  reproducible, suitable for CI.
- **Live:** `./start.sh --live -- play examples/reference.rs` (or
  `cargo run --features live -- play …`). Requires ALSA/PulseAudio/PipeWire,
  CoreAudio or WASAPI. Controls: `p` pause, `+`/`-` volume, `q` quit, `Ctrl+C`.

## Supported input

`auto`, `generic`, `clike`, `python`, `rust` tokenizers; language is detected by
extension and content. Lexical analysis only (no `tree-sitter`), files capped at
the configured max size, paths treated as untrusted and never followed outside
the project. No telemetry, no network at runtime.

## Performance

See [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) for measured numbers, method and
the CI regression gate. Summary: 60 s of stereo 44.1 kHz audio in ~0.6 s,
~25 MiB peak RSS, 1.7 MiB stripped binary, zero GPU.

## Development

```bash
cargo test --locked --workspace
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo bench -p codetune-synth --bench render
bash -n start.sh clean.sh preflight.sh web.sh
cd web && npm ci && npm run build
```

Workspace layout: `crates/core` (lexer, rules, structure), `crates/theory`
(scales, chords, quantization), `crates/synth` (synthesis), `crates/arrange`
(bases, arrangement, MIDI), `crates/cli`, `crates/server` (Axum API + static
files), and `web/` (React + TypeScript + Tailwind + CodeMirror + wavesurfer).

## Publishing

Crates reference each other by path + version. Publish bottom-up and wait for
each one to appear in the registry before the next:

```bash
cargo publish -p codetune-core
cargo publish -p codetune-theory
cargo publish -p codetune-synth
cargo publish -p codetune-arrange
cargo publish -p codetune-cli
```

`codetune-server` and `web/` are local product surfaces and are not part of the
default crates.io sequence. Run `cargo package -p codetune-core --allow-dirty`
first to inspect the tarball;
the other crates cannot be packaged in isolation until their dependencies are on
crates.io.

## License

MIT OR Apache-2.0. See [`LICENSE-MIT`](LICENSE-MIT) and
[`LICENSE-APACHE`](LICENSE-APACHE).
