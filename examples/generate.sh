#!/usr/bin/env bash
# Genera los tres ejemplos de audio en output/examples/.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

BIN="${CODETUNE_BIN:-target/release/codetune}"
if [[ ! -x "$BIN" ]]; then
    echo "compilando $BIN" >&2
    cargo build --release --locked -p codetune-cli
fi

mkdir -p output/examples

render() {
    local source=$1
    local seconds=$2
    local name=$3
    "$BIN" compose "$source" --duration "$seconds" \
        -o "output/examples/${name}.wav" \
        --midi "output/examples/${name}.mid" \
        --force
}

render examples/reference.rs 20s reference
render examples/fizzbuzz.py 12s fizzbuzz
render examples/bubble_sort.c 12s bubble-sort
