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
check_contains "installer/windows/nuflow.iss" "#define AppVersion \"$cargo_ver\"" "Inno Setup fallback AppVersion"

for required in \
  "build.rs" \
  "assets/icon.ico" \
  "scripts/build-windows.ps1" \
  "scripts/build-linux.sh" \
  "installer/linux/io.github.rustednewfie.nuflow-epub-optimizer.desktop"; do
  if [[ ! -f "$required" ]]; then
    echo "ERROR: Missing required packaging file: $required" >&2
    fail=1
  fi
done

if [[ -f "Cargo.lock" ]]; then
  lock_ver="$(awk '
    $0 == "[[package]]" { in_pkg = 1; is_root = 0; next }
    in_pkg && $0 == "name = \"nuflow-epub-optimizer\"" { is_root = 1; next }
    in_pkg && is_root && $0 ~ /^version = / {
      gsub(/^version = "|"/, "", $0)
      print
      exit
    }
  ' Cargo.lock)"
  if [[ "$lock_ver" != "$cargo_ver" ]]; then
    echo "ERROR: Cargo.lock root version out of sync (got '$lock_ver', expected '$cargo_ver')" >&2
    fail=1
  fi
fi

if [[ -f "package-lock.json" ]]; then
  pkg_lock_ok=0
  if command -v python3 >/dev/null 2>&1; then
    if python3 -c "import json, sys; d = json.load(open('package-lock.json')); v = sys.argv[1]; sys.exit(0 if d.get('version') == v and d.get('packages', {}).get('', {}).get('version') == v else 1)" "$cargo_ver"; then
      pkg_lock_ok=1
    fi
  elif grep -Fq "\"version\": \"$cargo_ver\"" package-lock.json; then
    pkg_lock_ok=1
  fi
  if [[ "$pkg_lock_ok" -ne 1 ]]; then
    echo "ERROR: package-lock.json root version out of sync (expected '$cargo_ver')" >&2
    fail=1
  fi
fi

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

echo "OK: version $cargo_ver synced across Cargo.toml, Cargo.lock, package.json, package-lock.json, installer/windows/nuflow.iss, and docs; no stale files found."
