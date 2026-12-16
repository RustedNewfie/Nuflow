#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -s)" == Darwin ]] || { echo 'Run this on macOS' >&2; exit 1; }
for tool in cargo rustup lipo codesign hdiutil; do
  command -v "$tool" >/dev/null || { echo "Missing $tool" >&2; exit 1; }
done

version="0.9.8"
bundle_version="17"

rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo test

arm_bin="target/aarch64-apple-darwin/release/nuflow-epub-optimizer"
intel_bin="target/x86_64-apple-darwin/release/nuflow-epub-optimizer"

for arch in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --target "$arch"
done

dist_dir="$PWD/dist"
mkdir -p "$dist_dir"
stage_root="$(mktemp -d)"
trap 'rm -rf "$stage_root"' EXIT

package_dmg() {
  local variant="$1"
  local stage_dir="$stage_root/$variant"
  local app="$stage_dir/Nuflow.app"
  local out_bin="$app/Contents/MacOS/nuflow-epub-optimizer"
  local dmg="$dist_dir/Nuflow-$version-$variant.dmg"

  mkdir -p "$app/Contents/MacOS"

  case "$variant" in
    universal)
      lipo -create "$arm_bin" "$intel_bin" -output "$out_bin"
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
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST

  chmod +x "$out_bin"
  lipo -archs "$out_bin"
  codesign --force --deep --sign - "$app"
  codesign --verify --deep --strict "$app"

  ln -s /Applications "$stage_dir/Applications"
  rm -f "$dmg"
  hdiutil create -volname "Nuflow" -srcfolder "$stage_dir" -ov -format UDZO "$dmg" >/dev/null
  echo "Created $variant DMG: $dmg"
}

package_dmg universal
package_dmg apple-silicon
package_dmg intel
