# Changelog

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/)
y [SemVer](https://semver.org/lang/es/).

## [0.1.0] — 2026-12-07

Primera versión funcional: las cuatro capas de sonorización, menú interactivo,
perfiles de reglas y cierre de publicación.

### Añadido

- Workspace Rust con crates `core` (léxico, estructura, motor de reglas),
  `theory` (escalas, acordes, cuantización), `synth` (síntesis determinista),
  `arrange` (bases, arreglo, MIDI) y `cli`.
- Tokenizadores `generic`, `clike`, `python` y `rust` con detección automática.
- Reglas por capas: valor exacto, término/categoría y defecto por categoría.
- Cuatro capas de salida: sonidos puntuales (`analyze`), samples (`sample`),
  bases/loops (`base`) y pieza completa con MIDI opcional (`compose`).
- Menú interactivo con ajustes de sesión (tonalidad, escala, tempo, duración,
  frecuencia, semilla y perfil de reglas), banner y estado de configuración.
- Subcomandos no interactivos con `--json`, `--seed`, `--config` y `--force`.
- Reproducción en vivo opcional con `cpal` bajo `--features live`
  (pausa, volumen y salida).
- `codetune bench` con pico de RSS, factor de tiempo real y gate de rendimiento.
- Perfiles embebidos `default` y `chiptune`, y `rules scaffold`/`rules check`.
- `start.sh`, `preflight.sh` y `clean.sh` autónomos (local y Docker, sin `sudo`).
- `Dockerfile` multi-etapa (builder Alpine musl + runtime mínimo).
- Servidor local `codetune-server` (Axum) con API `/api/health`, `/api/meta`,
  `/api/examples`, `/api/analyze`, `/api/compose` y `/api/midi`, y estáticos SPA.
- Interfaz web React 19 + TypeScript + Vite + Tailwind v4: editor CodeMirror con
  drag/drop, controles musicales, paneles de análisis, reproductor wavesurfer y
  descargas WAV/MIDI. `./start.sh` sigue abriendo el menú CLI; `./start.sh --web`
  compila y sirve la web.
- `Dockerfile.web` autocontenido (build de Vite + servidor Axum).
- Documentación: `README.md`, `README.es.md`, `docs/PERFORMANCE.md` y
  `docs/EXAMPLES.md` (tres piezas reproducibles con `examples/generate.sh`).
- CI en `.github/workflows/ci.yml` con fmt, clippy, tests, build de la web y
  gate de rendimiento.
- Licencias `LICENSE-MIT`/`LICENSE-APACHE` y `.gitignore`.
- Pruebas de integración con `assert_cmd` y regresión por hash de audio.

### Rendimiento (entorno de referencia)

- 53 s de audio estéreo 44.1 kHz en ~0.6 s (~90× tiempo real), ~25 MiB RSS.
- Binario release de 1.7 MiB sin símbolos; cero GPU; una sola hebra de render.
