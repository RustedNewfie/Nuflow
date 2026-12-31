#!/usr/bin/env bash
# NF2-12: timed corpus benchmark for the headless CLI (no new deps).
# Usage: bash scripts/bench-corpus.sh [rounds]
# Builds release --no-default-features once, then times optimizing a fixed
# corpus sample into a temp dir per round and prints wall time + output size.
set -euo pipefail
cd "$(dirname "$0")/.."
ROUNDS="${1:-3}"
cargo build --locked --release --no-default-features
BIN="target/release/nuflow-epub-optimizer"
SAMPLES=(
  tests/corpus/pl/pan-tadeusz.epub
  tests/corpus/en/alices-adventures-in-wonderland.epub
  tests/corpus/de/faust.epub
)
for f in "${SAMPLES[@]}"; do
  [ -f "$f" ] || { echo "missing sample: $f" >&2; exit 1; }
done
for round in $(seq 1 "$ROUNDS"); do
  OUT="$(mktemp -d)"
  START="$(date +%s.%N)"
  "$BIN" optimize --output "$OUT" --format webp "${SAMPLES[@]}" >/dev/null
  END="$(date +%s.%N)"
  SIZE="$(du -sb "$OUT" | cut -f1)"
  echo "round $round: $(echo "$END - $START" | bc)s, output ${SIZE} bytes"
  rm -rf "$OUT"
done
