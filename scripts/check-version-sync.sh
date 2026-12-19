#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

cargo_ver="$(grep -m1 '^version = ' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')"
if [[ -z "$cargo_ver" ]]; then
  echo "ERROR: Could not parse version from Cargo.toml" >&2
  exit 1
fi

fail=0
check_contains() {
  local file="$1"
  local expected="$2"
  local label="$3"
  if [[ ! -f "$file" ]]; then
    echo "ERROR: Missing file: $file" >&2
    fail=1
    return
  fi
  if ! grep -Fq "$expected" "$file"; then
    echo "ERROR: $label out of sync in $file (expected '$expected')" >&2
    fail=1
  fi
}

check_contains "package.json" "\"version\": \"$cargo_ver\"" "package.json version"
check_contains "README.md" "v$cargo_ver" "README.md version badge/reference"
check_contains "USER_GUIDE.md" "v$cargo_ver" "USER_GUIDE.md version reference"
check_contains "SKILL.md" "$cargo_ver" "SKILL.md version reference"
check_contains "CHANGELOG.md" "## [$cargo_ver]" "CHANGELOG.md release heading"

for stale in \
  "assets/ARCTICONS-LICENSE.txt" \
  "assets/icon_woodcut_halftone.png" \
  "assets/icon_minimal_silhouette.png" \
  "assets/icon_lineart_squircle.png" \
  "src/app.rs" \
  "src/pipeline.rs"; do
  if [[ -e "$stale" ]]; then
    echo "ERROR: Stale file should not exist: $stale" >&2
    fail=1
  fi
done

if [[ "$fail" -ne 0 ]]; then
  exit 1
fi

echo "OK: version $cargo_ver synced across Cargo.toml, package.json, and docs; no stale files found."
