#!/usr/bin/env bash
# start.sh — construye y arranca codetune en local o Docker.
# Todo ocurre dentro del proyecto; nunca usa sudo.
set -u

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT" || exit 1

MODE="auto"
LIVE=0
WEB=0
PORT=8787
OFFLINE=0
DEBUG=0
NO_BUILD=0
PASSTHRU=()

usage() {
    cat <<'EOF'
Uso: ./start.sh [opciones] [-- argumentos de codetune]

Sin opciones arranca el menú interactivo de la CLI. La interfaz web se activa
explícitamente con --web.

Opciones:
  --mode auto|local|docker  Entorno de ejecución (por defecto: auto).
  --web                     Arranca la interfaz web en http://127.0.0.1:8787.
  --port N                  Puerto para --web (por defecto: 8787).
  --live                    CLI: compila/ejecuta con el modo de audio en vivo (cpal).
  --offline                 Local: usa `cargo vendor` y compila sin red (no aplica a --web).
  --debug                   Local: perfil debug en vez de release.
  --no-build                No recompila; usa los artefactos existentes.
  -h, --help                Muestra esta ayuda.

Ejemplos:
  ./start.sh
  ./start.sh -- analyze examples/reference.rs
  ./start.sh --mode local -- compose examples/reference.rs --duration 60s
  ./start.sh --mode docker -- compose examples/reference.rs -o output/music.wav
  ./start.sh --mode local --live -- play examples/reference.rs
  ./start.sh --web
  ./start.sh --web --port 8788
  ./start.sh --mode docker --web
  ./start.sh --web -- --addr 127.0.0.1:9000
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --mode) MODE="${2:-}"; shift 2 ;;
        --mode=*) MODE="${1#*=}"; shift ;;
        --web) WEB=1; shift ;;
        --port) PORT="${2:-}"; shift 2 ;;
        --port=*) PORT="${1#*=}"; shift ;;
        --live) LIVE=1; shift ;;
        --offline) OFFLINE=1; shift ;;
        --debug) DEBUG=1; shift ;;
        --no-build) NO_BUILD=1; shift ;;
        -h|--help) usage; exit 0 ;;
        --) shift; PASSTHRU=("$@"); break ;;
        *) PASSTHRU=("$@"); break ;;
    esac
done

case "$MODE" in
    auto|local|docker) ;;
    *) echo "start: --mode inválido: $MODE" >&2; exit 2 ;;
esac

if ! [[ "$PORT" =~ ^[0-9]+$ ]] || [ "$PORT" -lt 1 ] || [ "$PORT" -gt 65535 ]; then
    echo "start: --port debe estar entre 1 y 65535 (recibido: $PORT)" >&2
    exit 2
fi

if [ "$WEB" -eq 1 ] && [ "$LIVE" -eq 1 ]; then
    echo "start: --live no tiene efecto con --web" >&2
    exit 2
fi

if [ "$WEB" -eq 1 ] && [ "$OFFLINE" -eq 1 ]; then
    echo "start: --offline no está soportado con --web" >&2
    exit 2
fi

have() { command -v "$1" >/dev/null 2>&1; }

if [ "$MODE" = "auto" ]; then
    if have cargo; then
        MODE="local"
    elif have docker; then
        MODE="docker"
    else
        echo "start: no hay cargo ni docker disponibles" >&2
        exit 3
    fi
fi

PREFLIGHT_ARGS=(--mode "$MODE")
[ "$LIVE" -eq 1 ] && PREFLIGHT_ARGS+=(--live)
[ "$WEB" -eq 1 ] && PREFLIGHT_ARGS+=(--web)
[ "$NO_BUILD" -eq 1 ] && PREFLIGHT_ARGS+=(--no-build)
if ! "$ROOT/preflight.sh" "${PREFLIGHT_ARGS[@]}"; then
    exit $?
fi

if [ "$WEB" -eq 1 ]; then
    if [ "$MODE" = "local" ]; then
        if [ "$NO_BUILD" -eq 0 ]; then
            if [ ! -d "$ROOT/web" ]; then
                echo "start: no existe el directorio web/" >&2
                exit 3
            fi
            echo "start: comprobando dependencias web"
            if ! (cd "$ROOT/web" && npm ls --depth=0 >/dev/null 2>&1); then
                echo "start: instalando dependencias web (npm ci)"
                (cd "$ROOT/web" && npm ci) || {
                    echo "start: falló npm ci" >&2
                    exit 1
                }
            fi
            echo "start: compilando web (vite)"
            (cd "$ROOT/web" && npm run build) || {
                echo "start: falló el build web" >&2
                exit 1
            }

            PROFILE=(--release)
            [ "$DEBUG" -eq 1 ] && PROFILE=()
            echo "start: compilando codetune-server (${PROFILE[*]:-debug})"
            if ! cargo build --locked "${PROFILE[@]}" -p codetune-server; then
                echo "start: falló la compilación de codetune-server" >&2
                exit 1
            fi
        fi

        BIN="$ROOT/target/release/codetune-server"
        [ "$DEBUG" -eq 1 ] && BIN="$ROOT/target/debug/codetune-server"
        if [ ! -x "$BIN" ]; then
            echo "start: no existe $BIN (quita --no-build o compila con --debug)" >&2
            exit 3
        fi
        if [ ! -f "$ROOT/web/dist/index.html" ]; then
            echo "start: no existe web/dist/index.html (quita --no-build o ejecuta npm run build en web/)" >&2
            exit 3
        fi

        mkdir -p "$ROOT/.local/bin"
        cp "$BIN" "$ROOT/.local/bin/codetune-server"
        export CODETUNE_ADDR="127.0.0.1:$PORT"
        echo "start: web en http://127.0.0.1:$PORT"
        echo "start: Ctrl-C para detener"
        exec "$BIN" "${PASSTHRU[@]}"
    else
        IMAGE="codetune-web:local"
        if [ "${#PASSTHRU[@]}" -ne 0 ]; then
            echo "start: --web en modo docker no acepta argumentos de codetune-server" >&2
            echo "start: usa --mode local si necesitas pasar --addr u otras opciones" >&2
            exit 2
        fi
        if [ "$NO_BUILD" -eq 0 ]; then
            echo "start: construyendo imagen $IMAGE"
            if ! docker build -f "$ROOT/Dockerfile.web" -t "$IMAGE" "$ROOT"; then
                echo "start: falló docker build de la web" >&2
                exit 1
            fi
        fi
        if ! docker image inspect "$IMAGE" >/dev/null 2>&1; then
            echo "start: no existe la imagen $IMAGE (compílala sin --no-build)" >&2
            exit 3
        fi
        echo "start: web en http://127.0.0.1:$PORT"
        exec docker run --rm \
            --cap-drop=ALL \
            --security-opt no-new-privileges \
            --read-only \
            --tmpfs /tmp:rw,noexec,nosuid,size=16m \
            -p "127.0.0.1:$PORT:8787" \
            "$IMAGE"
    fi
fi

mkdir -p "$ROOT/input" "$ROOT/output"

if [ "${#PASSTHRU[@]}" -eq 0 ]; then
    if [ -t 0 ] && [ -t 1 ]; then
        PASSTHRU=(menu)
    else
        PASSTHRU=(--help)
    fi
fi

if [ "$MODE" = "local" ]; then
    FEATURES=()
    [ "$LIVE" -eq 1 ] && FEATURES=(--features live)

    if [ "$OFFLINE" -eq 1 ]; then
        if [ ! -d "$ROOT/vendor" ] || [ ! -f "$ROOT/.cargo/config.toml" ]; then
            echo "start: vendorizando dependencias en vendor/ (una sola vez)"
            mkdir -p "$ROOT/vendor" "$ROOT/.cargo"
            if ! cargo vendor "$ROOT/vendor" > "$ROOT/.cargo/vendor-config.toml"; then
                echo "start: no se pudo ejecutar cargo vendor" >&2
                exit 1
            fi
            cp "$ROOT/.cargo/vendor-config.toml" "$ROOT/.cargo/config.toml"
        fi
    fi

    if [ "$NO_BUILD" -eq 0 ]; then
        PROFILE=(--release)
        [ "$DEBUG" -eq 1 ] && PROFILE=()
        OFFLINE_FLAG=()
        [ "$OFFLINE" -eq 1 ] && OFFLINE_FLAG=(--offline)
        echo "start: compilando (${PROFILE[*]:-debug})"
        if ! cargo build --locked "${OFFLINE_FLAG[@]}" "${PROFILE[@]}" -p codetune-cli "${FEATURES[@]}"; then
            echo "start: falló la compilación" >&2
            exit 1
        fi
    fi

    BIN="$ROOT/target/release/codetune"
    [ "$DEBUG" -eq 1 ] && BIN="$ROOT/target/debug/codetune"
    if [ ! -x "$BIN" ]; then
        echo "start: no existe $BIN (quita --no-build o compila con --debug correctamente)" >&2
        exit 3
    fi

    mkdir -p "$ROOT/.local/bin"
    cp "$BIN" "$ROOT/.local/bin/codetune"
    echo "start: binario en .local/bin/codetune"
    exec "$BIN" "${PASSTHRU[@]}"
fi

# --- Docker ---------------------------------------------------------------
if [ "$OFFLINE" -eq 1 ]; then
    echo "start: --offline no está soportado en modo docker; usa --mode local" >&2
    exit 2
fi

IMAGE="codetune:local"
FEATURES=""
[ "$LIVE" -eq 1 ] && FEATURES="live"

if [ "$NO_BUILD" -eq 0 ]; then
    echo "start: construyendo imagen $IMAGE"
    if ! docker build \
        --build-arg "FEATURES=$FEATURES" \
        -t "$IMAGE" "$ROOT"; then
        echo "start: falló docker build" >&2
        exit 1
    fi
fi

if ! docker image inspect "$IMAGE" >/dev/null 2>&1; then
    echo "start: no existe la imagen $IMAGE (compílala sin --no-build)" >&2
    exit 3
fi

DOCKER_ARGS=(
    --rm
    --network none
    --read-only
    --cap-drop=ALL
    --security-opt no-new-privileges
    --tmpfs /tmp:rw,noexec,nosuid,size=16m
    --user "$(id -u):$(id -g)"
    --workdir /work
    -v "$ROOT:/work:ro"
    -v "$ROOT/output:/work/output:rw"
)

if [ -t 0 ] && [ -t 1 ]; then
    DOCKER_ARGS+=(-it)
fi

if [ "$LIVE" -eq 1 ]; then
    if [ -e /dev/snd ]; then
        DOCKER_ARGS+=(--device /dev/snd)
        AUDIO_GID="$(getent group audio 2>/dev/null | cut -d: -f3)"
        [ -n "${AUDIO_GID:-}" ] && DOCKER_ARGS+=(--group-add "$AUDIO_GID")
    fi
    if [ -S "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/pulse/native" ]; then
        DOCKER_ARGS+=(-v "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/pulse/native:/tmp/pulse-native:ro")
        DOCKER_ARGS+=(-e "PULSE_SERVER=unix:/tmp/pulse-native")
    fi
fi

exec docker run "${DOCKER_ARGS[@]}" "$IMAGE" "${PASSTHRU[@]}"
