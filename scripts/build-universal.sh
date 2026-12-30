#!/usr/bin/env bash
# Build the universal / Apple Silicon / Intel macOS DMGs into dist/.
#
# Logging is hybrid by default: concise step lines (architectures, signing,
# output paths, sizes and SHA-256) plus cargo's per-crate "Compiling" lines
# streamed live under each architecture heading, with other tool chatter and
# hdiutil deprecation warnings suppressed. Set VERBOSE=1 to show the full
# output of every tool exactly as emitted.
# SKIP_CARGO_TEST=1 skips the cargo test run (used by release CI).
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -s)" == Darwin ]] || { echo 'Run this on macOS' >&2; exit 1; }
for tool in cargo rustup lipo codesign hdiutil diskutil osascript; do
  command -v "$tool" >/dev/null || { echo "Missing $tool" >&2; exit 1; }
done

version="$(grep -m1 '^version = ' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')"
[[ -n "$version" ]] || { echo "Failed to read version from Cargo.toml" >&2; exit 1; }
bundle_version="${CFBundleVersion:-${GITHUB_RUN_NUMBER:-${version}}}"

verbose="${VERBOSE:-0}"

log() {
  printf '==> %s\n' "$*"
}

detail() {
  printf '    %s\n' "$*"
}

# Print a captured stderr file, dropping hdiutil deprecation advisories
# unless VERBOSE=1 (then show everything, exactly as the tool printed it).
print_stderr() {
  if [[ "$verbose" == "1" ]]; then
    cat "$1" >&2
  else
    grep -Ev "is deprecated|hdiutil: WARNING" "$1" >&2 || true
  fi
}

# Run a noisy packaging tool with its output captured. On success the output
# is shown only with VERBOSE=1; on failure the captured output is replayed
# (hdiutil deprecation advisories still filtered) so the error is never
# hidden. The tool's exit code is preserved.
run_quiet() {
  local tmp_out tmp_err rc
  tmp_out="$(mktemp)"
  tmp_err="$(mktemp)"
  if "$@" >"$tmp_out" 2>"$tmp_err"; then
    rc=0
  else
    rc=$?
  fi
  if [[ "$verbose" == "1" || "$rc" -ne 0 ]]; then
    cat "$tmp_out"
    print_stderr "$tmp_err"
  fi
  rm -f "$tmp_out" "$tmp_err"
  return "$rc"
}

# Run a cargo build: stream its per-crate "Compiling" lines live (the
# caller logs the architecture heading first, so each arch's crates are
# grouped under it) and suppress the rest on success. The full output
# is captured; on failure it is replayed (deprecation lines stripped,
# already-shown "Compiling" lines omitted) and the build fails.
# VERBOSE=1 shows cargo output exactly as emitted.
run_cargo_build() {
  if [[ "$verbose" == "1" ]]; then
    "$@"
    return
  fi
  local log_file status=0
  log_file="$(mktemp "${TMPDIR:-/tmp}/nuflow-build.XXXXXX")"
  ( set +o pipefail
    "$@" 2>&1 | awk -v log_file="$log_file" '
      { print >> log_file; fflush(log_file) }
      /^[[:space:]]*Compiling / { print; fflush() }
    '
    exit "${PIPESTATUS[0]}"
  ) || status=$?
  if [[ "$status" -ne 0 ]]; then
    grep -Ev "is deprecated|hdiutil: WARNING" "$log_file" | grep -Ev '^[[:space:]]*Compiling ' >&2 || true
  fi
  rm -f "$log_file"
  return "$status"
}

# Run a cleanup command silently unless VERBOSE=1.
run_suppressed() {
  if [[ "$verbose" == "1" ]]; then
    "$@"
  else
    "$@" >/dev/null 2>&1
  fi
}

# Wrapper to execute hdiutil while stripping macOS deprecation advisory
# notices from stderr (stdout passes through for callers that parse it).
hdiutil_clean() {
  local tmp_err rc
  tmp_err="$(mktemp)"
  if hdiutil "$@" 2>"$tmp_err"; then
    rc=0
  else
    rc=$?
  fi
  print_stderr "$tmp_err"
  rm -f "$tmp_err"
  return "$rc"
}

file_size_bytes() {
  stat -f%z "$1"
}

report_artifact() {
  local path="$1" bytes
  bytes="$(file_size_bytes "$path")"
  detail "Path: $path"
  detail "Size: $bytes bytes ($(awk -v b="$bytes" 'BEGIN { printf "%.2f", b / 1048576 }') MiB)"
  if command -v shasum >/dev/null 2>&1; then
    detail "SHA-256: $(shasum -a 256 "$path" | awk '{print $1}')"
  fi
}

log "Nuflow $version (bundle $bundle_version) — macOS DMG build"
if [[ "$verbose" != "1" ]]; then
  detail "Concise logging; set VERBOSE=1 for full tool output"
fi

log "Ensuring Rust targets: aarch64-apple-darwin, x86_64-apple-darwin"
run_quiet rustup target add aarch64-apple-darwin x86_64-apple-darwin
if [[ "${SKIP_CARGO_TEST:-0}" != "1" ]]; then
  log "Running cargo test --locked"
  if [[ "$verbose" == "1" ]]; then
    cargo test --locked
  else
    cargo test --locked --quiet
  fi
else
  log "Skipping cargo test (SKIP_CARGO_TEST=1)"
fi

arm_bin="target/aarch64-apple-darwin/release/nuflow-epub-optimizer"
intel_bin="target/x86_64-apple-darwin/release/nuflow-epub-optimizer"

for arch in aarch64-apple-darwin x86_64-apple-darwin; do
  log "Building $arch (release, locked)"
  run_cargo_build cargo build --release --locked --target "$arch"
  detail "Binary: $PWD/target/$arch/release/nuflow-epub-optimizer ($(file_size_bytes "target/$arch/release/nuflow-epub-optimizer") bytes)"
done

dist_dir="$PWD/dist"
mkdir -p "$dist_dir"
stage_root="$(mktemp -d)"
attached_dev=""

detach_mounted() {
  local target="$1"
  [[ -n "$target" ]] || return 0
  # Prefer modern diskutil eject and unmount
  if command -v diskutil >/dev/null 2>&1; then
    run_suppressed diskutil eject "$target" || {
      run_suppressed diskutil unmountDisk force "$target" || true
      run_suppressed diskutil eject "$target" || true
    }
  fi
  if [[ -d "/Volumes/Nuflow" ]] || [[ -d "$target" ]]; then
    run_suppressed hdiutil_clean detach "$target" || run_suppressed hdiutil_clean detach -force "$target" || true
  fi
}

cleanup() {
  if [[ -n "$attached_dev" ]]; then
    detach_mounted "$attached_dev"
    attached_dev=""
  fi
  rm -rf "$stage_root"
}
trap cleanup EXIT

icns_path="$stage_root/icon.icns"
if [[ -f "assets/icon.png" ]] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
  log "Generating app icon (icon.icns from assets/icon.png)"
  iconset_dir="$stage_root/icon.iconset"
  mkdir -p "$iconset_dir"
  for sz in 16 32 128 256 512; do
    run_quiet sips -z "$sz" "$sz" "assets/icon.png" --out "$iconset_dir/icon_${sz}x${sz}.png"
    dbl=$((sz * 2))
    if [[ "$dbl" -le 512 ]]; then
      run_quiet sips -z "$dbl" "$dbl" "assets/icon.png" --out "$iconset_dir/icon_${sz}x${sz}@2x.png"
    fi
  done
  cp "assets/icon.png" "$iconset_dir/icon_512x512@2x.png"
  run_quiet iconutil -c icns "$iconset_dir" -o "$icns_path"
fi

package_dmg() {
  local variant="$1"
  local stage_dir="$stage_root/$variant"
  local app="$stage_dir/Nuflow.app"
  local out_bin="$app/Contents/MacOS/nuflow-epub-optimizer"
  local rw_dmg="$stage_root/$variant-rw.dmg"
  local dmg="$dist_dir/Nuflow-$version-$variant.dmg"

  log "Packaging $variant DMG"
  detail "App: $app"
  detail "Output: $dmg"

  if [[ -d "/Volumes/Nuflow" ]]; then
    detach_mounted "/Volumes/Nuflow" || true
  fi

  mkdir -p "$app/Contents/MacOS"
  mkdir -p "$app/Contents/Resources"
  if [[ -f "$icns_path" ]]; then
    cp "$icns_path" "$app/Contents/Resources/icon.icns"
  elif [[ -f "assets/icon.png" ]]; then
    cp "assets/icon.png" "$app/Contents/Resources/icon.png"
  fi

  case "$variant" in
    universal)
      run_quiet lipo -create "$arm_bin" "$intel_bin" -output "$out_bin"
      ;;
    apple-silicon)
      cp "$arm_bin" "$out_bin"
      ;;
    intel)
      cp "$intel_bin" "$out_bin"
      ;;
    *)
      echo "Unknown variant: $variant" >&2
      exit 1
      ;;
  esac

  cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>nuflow-epub-optimizer</string>
<key>CFBundleIdentifier</key><string>io.github.rustednewfie.nuflow-epub-optimizer</string>
<key>CFBundleName</key><string>Nuflow</string>
<key>CFBundleDisplayName</key><string>Nuflow</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$bundle_version</string>
<key>CFBundleIconFile</key><string>icon</string>
<key>CFBundleDevelopmentRegion</key><string>en</string>
<key>CFBundleLocalizations</key><array><string>en</string><string>es</string><string>fr</string><string>pt</string><string>de</string><string>tr</string><string>pl</string><string>cs</string><string>sv</string><string>fi</string><string>nb</string><string>da</string><string>sk</string><string>sl</string><string>hr</string><string>it</string><string>nl</string><string>hu</string><string>ro</string><string>lt</string><string>lv</string><string>et</string><string>is</string><string>ca</string><string>eu</string><string>gl</string><string>cy</string><string>ga</string><string>mt</string><string>sq</string><string>vi</string><string>id</string><string>ms</string><string>fil</string><string>sw</string><string>uk</string><string>bg</string><string>sr</string><string>ru</string><string>be</string><string>mk</string><string>el</string><string>hy</string><string>ka</string></array>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
<key>CFBundleDocumentTypes</key>
<array><dict>
<key>CFBundleTypeName</key><string>EPUB publication</string>
<key>CFBundleTypeRole</key><string>Editor</string>
<key>LSHandlerRank</key><string>Alternate</string>
<key>LSItemContentTypes</key><array><string>org.idpf.epub-container</string></array>
<key>CFBundleTypeExtensions</key><array><string>epub</string></array>
</dict></array>
</dict></plist>
PLIST

  chmod +x "$out_bin"
  detail "Architectures: $(lipo -archs "$out_bin")"
  detail "Binary: $out_bin ($(file_size_bytes "$out_bin") bytes)"
  detail "Signing: ad-hoc (codesign --force --deep --sign -)"
  run_quiet codesign --force --deep --sign - "$app"
  detail "Verifying signature: codesign --verify --deep --strict"
  run_quiet codesign --verify --deep --strict "$app"

  ln -s /Applications "$stage_dir/Applications"
  if [[ -f "assets/dmg_background.png" ]]; then
    mkdir -p "$stage_dir/.background"
    cp "assets/dmg_background.png" "$stage_dir/.background/eink-bg.png"
  fi
  if [[ -f "$icns_path" ]]; then
    cp "$icns_path" "$stage_dir/.VolumeIcon.icns"
  fi

  rm -f "$rw_dmg" "$dmg"
  detail "Creating read-write DMG: $rw_dmg"
  run_quiet hdiutil create -volname "Nuflow" -srcfolder "$stage_dir" -ov -format UDRW -fs HFS+ "$rw_dmg"
  local attach_info="" vol_path="" vol_name=""
  detail "Attaching read-write DMG for Finder layout"
  attach_info="$(hdiutil_clean attach -readwrite -noverify -noautoopen "$rw_dmg" | grep -E '/Volumes/' | tail -n 1 || true)"
  if [[ "$verbose" == "1" && -n "$attach_info" ]]; then
    detail "Attach: $attach_info"
  fi
  if [[ -n "$attach_info" ]]; then
    attached_dev="$(echo "$attach_info" | awk '{print $1}')"
    vol_path="$(echo "$attach_info" | sed -E 's/^.*(\/Volumes\/.*)$/\1/')"
  elif [[ -d "/Volumes/Nuflow" ]]; then
    vol_path="/Volumes/Nuflow"
    attached_dev="/Volumes/Nuflow"
  fi

  if [[ -n "$vol_path" ]]; then
    attached_dev="${attached_dev:-$vol_path}"
    vol_name="$(basename "$vol_path")"

    detail "Mounted volume: $vol_path"
    if command -v SetFile >/dev/null 2>&1 && [[ -f "$vol_path/.VolumeIcon.icns" ]]; then
      run_quiet SetFile -a C "$vol_path" || true
    elif xcrun --find SetFile >/dev/null 2>&1 && [[ -f "$vol_path/.VolumeIcon.icns" ]]; then
      run_quiet xcrun SetFile -a C "$vol_path" || true
    fi

    if [[ -f "$vol_path/.background/eink-bg.png" ]] && command -v osascript >/dev/null 2>&1; then
      detail "Applying Finder layout (E-Ink background, drag-and-drop positions)"
      run_quiet osascript <<OSA || echo "Note: Finder layout skipped ($variant); E-Ink background bundled in .background/eink-bg.png"
tell application "Finder"
  tell disk "$vol_name"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set the bounds of container window to {200, 120, 860, 588}
    set viewOptions to the icon view options of container window
    set arrangement of viewOptions to not arranged
    set icon size of viewOptions to 96
    set text size of viewOptions to 13
    set background picture of viewOptions to file ".background:eink-bg.png"
    set position of item "Nuflow.app" of container window to {175, 212}
    set position of item "Applications" of container window to {485, 212}
    close
    open
    update without registering applications
    delay 1
    close
  end tell
end tell
OSA
    fi

    sync
    detach_mounted "${attached_dev:-$vol_path}"
    attached_dev=""
  fi

  detail "Converting to compressed DMG (UDZO, zlib-level=9)"
  run_quiet hdiutil convert "$rw_dmg" -format UDZO -imagekey zlib-level=9 -o "$dmg"
  rm -f "$rw_dmg"
  log "Created $variant DMG"
  report_artifact "$dmg"
}

package_dmg universal
package_dmg apple-silicon
package_dmg intel

log "Done: 3 DMGs in $dist_dir"
