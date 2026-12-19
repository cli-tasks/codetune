#!/usr/bin/env bash
# clean.sh — elimina artefactos generados sin tocar código, reglas ni entradas.
# Nunca usa sudo y solo actúa dentro del proyecto.
set -u

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT" || exit 1

OUTPUTS=0
BUILD=0
CACHE=0
DOCKER=0
WEB=0
DRY=0
YES=0

usage() {
    cat <<'EOF'
Uso: ./clean.sh [opciones]

Opciones:
  --outputs   Borra los archivos generados en output/ (conserva la carpeta).
  --build     Borra target/ (artefactos de compilación).
  --cache     Borra .local/, .cargo/ y vendor/ (caché y binario copiado).
  --web       Borra web/dist/ y web/node_modules/.
  --docker    Borra las imágenes locales codetune:local y codetune-web:local.
  --all       Equivale a --outputs --build --cache --web --docker.
  --dry-run   Muestra qué se borraría sin hacer nada.
  --yes       No pide confirmación.
  -h, --help  Muestra esta ayuda.

Siempre se preservan: input/, rules/, examples/, docs/, los planes y codetune.toml.
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --outputs) OUTPUTS=1; shift ;;
        --build) BUILD=1; shift ;;
        --cache) CACHE=1; shift ;;
        --web) WEB=1; shift ;;
        --docker) DOCKER=1; shift ;;
        --all) OUTPUTS=1; BUILD=1; CACHE=1; WEB=1; DOCKER=1; shift ;;
        --dry-run) DRY=1; shift ;;
        --yes|-y) YES=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "clean: opción desconocida: $1" >&2; usage >&2; exit 2 ;;
    esac
done

if [ "$OUTPUTS$BUILD$CACHE$DOCKER$WEB" = "00000" ]; then
    echo "clean: no seleccionaste nada; usa --outputs, --build, --cache, --web, --docker o --all" >&2
    usage >&2
    exit 2
fi

have() { command -v "$1" >/dev/null 2>&1; }

run() {
    if [ "$DRY" -eq 1 ]; then
        echo "[dry-run] $*"
    else
        "$@"
    fi
}

remove_path() {
    [ -e "$1" ] || return 0
    run rm -rf -- "$1"
}

echo "codetune clean en $ROOT"
[ "$OUTPUTS" -eq 1 ] && echo "  · output/"
[ "$BUILD" -eq 1 ] && echo "  · target/"
[ "$CACHE" -eq 1 ] && echo "  · .local/ .cargo/ vendor/"
[ "$WEB" -eq 1 ] && echo "  · web/dist/ web/node_modules/"
[ "$DOCKER" -eq 1 ] && echo "  · imágenes docker codetune:local y codetune-web:local"

if [ "$DRY" -eq 0 ] && [ "$YES" -eq 0 ]; then
    printf '¿Continuar? [s/N] '
    read -r answer
    case "$answer" in
        s|S|y|Y|si|sí|yes) ;;
        *) echo "clean: cancelado"; exit 1 ;;
    esac
fi

if [ "$OUTPUTS" -eq 1 ]; then
    if [ -d output ]; then
        if [ "$DRY" -eq 1 ]; then
            find output -mindepth 1 -maxdepth 1 -print
        else
            find output -mindepth 1 -maxdepth 1 -exec rm -rf -- {} +
        fi
    fi
    mkdir -p output
fi

if [ "$BUILD" -eq 1 ]; then
    remove_path target
fi

if [ "$CACHE" -eq 1 ]; then
    remove_path .local
    remove_path .cargo
    remove_path vendor
fi

if [ "$WEB" -eq 1 ]; then
    remove_path web/dist
    remove_path web/node_modules
fi

if [ "$DOCKER" -eq 1 ]; then
    for IMAGE in codetune:local codetune-web:local; do
        if have docker; then
            if docker image inspect "$IMAGE" >/dev/null 2>&1; then
                run docker image rm "$IMAGE"
            else
                echo "clean: la imagen $IMAGE no existe (nada que borrar)"
            fi
        else
            echo "clean: docker no está disponible; se omite $IMAGE" >&2
        fi
    done
fi

if [ "$DRY" -eq 1 ]; then
    echo "clean: dry-run completo (no se borró nada)"
else
    echo "clean: listo"
fi
