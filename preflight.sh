#!/usr/bin/env bash
# preflight.sh — comprueba herramientas y entorno antes de construir/ejecutar codetune.
# No usa sudo ni escribe fuera del proyecto.
set -u

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT" || exit 1

MODE="auto"
LIVE=0
WEB=0
NO_BUILD=0
FAIL=0

usage() {
    cat <<'EOF'
Uso: ./preflight.sh [--mode auto|local|docker] [--live] [--web] [--no-build]

  --mode     Entorno que se comprobará (por defecto: auto).
  --live     Exige además un backend de audio del sistema para `codetune play`.
  --web      Comprueba también los requisitos de la interfaz web.
  --no-build En --web, solo comprueba que web/dist/index.html exista.

Salida: 0 si todo está disponible, 3 si falta una herramienta o backend.
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --mode) MODE="${2:-}"; shift 2 ;;
        --mode=*) MODE="${1#*=}"; shift ;;
        --live) LIVE=1; shift ;;
        --web) WEB=1; shift ;;
        --no-build) NO_BUILD=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "preflight: opción desconocida: $1" >&2; usage >&2; exit 2 ;;
    esac
done

case "$MODE" in
    auto|local|docker) ;;
    *) echo "preflight: --mode inválido: $MODE" >&2; exit 2 ;;
esac

ok()   { printf 'ok    %s\n' "$1"; }
fail() { printf 'FALTA %s\n' "$1"; FAIL=1; }

have() { command -v "$1" >/dev/null 2>&1; }

detect_mode() {
    if [ "$MODE" != "auto" ]; then
        printf '%s' "$MODE"
    elif have cargo; then
        printf 'local'
    elif have docker; then
        printf 'docker'
    else
        printf 'local'
    fi
}

MODE="$(detect_mode)"
echo "codetune preflight (modo $MODE)"
[ "$WEB" -eq 1 ] && echo "info  interfaz web habilitada"

if [ "$MODE" = "docker" ]; then
    if have docker; then
        ok "docker $(docker --version 2>/dev/null | awk '{print $3}' | tr -d ,)"
        if docker info >/dev/null 2>&1; then
            ok "demonio docker accesible"
        else
            fail "demonio docker accesible (¿está arrancado?)"
        fi
    else
        fail "docker"
    fi
else
    if have cargo; then
        ok "cargo $(cargo --version 2>/dev/null | awk '{print $2}')"
    else
        fail "cargo (instala Rust con rustup sin sudo)"
    fi
    if have rustc; then
        RUSTC_VER="$(rustc --version 2>/dev/null | awk '{print $2}')"
        RUST_MAJOR="${RUSTC_VER%%.*}"
        RUST_REST="${RUSTC_VER#*.}"
        RUST_MINOR="${RUST_REST%%.*}"
        if [ "${RUST_MAJOR:-0}" -gt 1 ] || { [ "${RUST_MAJOR:-0}" -eq 1 ] && [ "${RUST_MINOR:-0}" -ge 85 ]; }; then
            ok "rustc $RUSTC_VER"
        else
            fail "rustc >= 1.85 (hay $RUSTC_VER)"
        fi
    else
        fail "rustc"
    fi
    if have cargo; then
        if cargo metadata --no-deps --format-version 1 >/dev/null 2>&1; then
            ok "manifiesto del workspace"
        else
            fail "manifiesto del workspace (Cargo.toml inválido)"
        fi
    fi
fi

if [ "$WEB" -eq 1 ]; then
    if [ "$MODE" = "local" ]; then
        if [ "$NO_BUILD" -eq 1 ]; then
            if [ -f "$ROOT/web/dist/index.html" ]; then
                ok "web/dist/index.html"
            else
                fail "web/dist/index.html (quita --no-build para generarlo)"
            fi
        elif have node; then
            NODE_MAJOR="$(node -p 'process.versions.node.split(".")[0]' 2>/dev/null || printf 0)"
            if [[ "$NODE_MAJOR" =~ ^[0-9]+$ ]] && [ "$NODE_MAJOR" -ge 22 ]; then
                ok "node $(node --version 2>/dev/null)"
            else
                fail "node >= 22 (hay $(node --version 2>/dev/null))"
            fi
            if have npm; then
                ok "npm $(npm --version 2>/dev/null)"
            else
                fail "npm (para la interfaz web)"
            fi
            if [ -f "$ROOT/web/package-lock.json" ]; then
                ok "web/package-lock.json"
            else
                fail "web/package-lock.json"
            fi
        else
            fail "node >= 22 (para la interfaz web)"
        fi
    else
        echo "info  web: el frontend se compilará dentro de Docker"
    fi
fi

if [ "$LIVE" -eq 1 ]; then
    if [ "$(uname -s)" = "Linux" ]; then
        if [ -e /dev/snd ] || have pactl || have pw-cli; then
            ok "backend de audio Linux (ALSA/PulseAudio/PipeWire)"
        else
            fail "backend de audio Linux (ALSA/PulseAudio/PipeWire)"
        fi
    elif [ "$(uname -s)" = "Darwin" ]; then
        ok "backend de audio CoreAudio"
    else
        echo "info  backend WASAPI asumido en $(uname -s)"
    fi
    echo "info  el modo live requiere compilar con --features live"
fi

# Espacio libre: al menos 2 GiB para target/ y dependencias.
FREE_KB="$(df -Pk "$ROOT" 2>/dev/null | awk 'NR==2 {print $4}')"
if [ -n "${FREE_KB:-}" ] && [ "$FREE_KB" -ge 2097152 ]; then
    ok "espacio libre ($((FREE_KB / 1024)) MiB)"
elif [ -n "${FREE_KB:-}" ]; then
    fail "espacio libre >= 2 GiB (hay $((FREE_KB / 1024)) MiB)"
fi

if [ "$FAIL" -ne 0 ]; then
    echo "preflight: faltan requisitos" >&2
    exit 3
fi
echo "preflight: listo"
