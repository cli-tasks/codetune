#!/usr/bin/env bash
# Arranca la interfaz web mediante start.sh (--web).
# Variables: CODETUNE_SKIP_WEB_BUILD=1 equivale a --no-build.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
skip=()
if [[ "${CODETUNE_SKIP_WEB_BUILD:-0}" == "1" ]]; then
  skip=(--no-build)
fi

exec "$root/start.sh" --web "${skip[@]}" "$@"
