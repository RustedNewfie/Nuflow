#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -s)" == Darwin ]] || { echo 'Run this on macOS' >&2; exit 1; }
for tool in cargo rustup lipo codesign diskutil plutil osascript; do
  command -v "$tool" >/dev/null || { echo "Missing $tool" >&2; exit 1; }
done

use_diskutil_image=0
if (diskutil image 2>&1 || true) | grep -q "diskutil image"; then
  use_diskutil_image=1
elif ! command -v hdiutil >/dev/null; then
  echo "Missing hdiutil (required on macOS versions without 'diskutil image')" >&2
  exit 1
fi

version="0.9.14"
bundle_version="23"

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
attached_dev=""
detach_mounted() {
  local target="$1"
  [[ -n "$target" ]] || return 0
  if [[ "$use_diskutil_image" -eq 1 ]]; then
    diskutil eject "$target" >/dev/null 2>&1 || {
      diskutil unmountDisk force "$target" >/dev/null 2>&1 || true
      diskutil eject "$target" >/dev/null 2>&1 || true
    }
  else
    hdiutil detach "$target" >/dev/null 2>&1 || hdiutil detach -force "$target" >/dev/null 2>&1 || true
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

parse_attach_plist() {
  plutil -convert json - -o - | osascript -l JavaScript -e '
    ObjC.import("Foundation");
    function run() {
      const data = $.NSFileHandle.fileHandleWithStandardInput.readDataToEndOfFile;
      const str = $.NSString.alloc.initWithDataEncoding(data, $.NSUTF8StringEncoding).js;
      const root = JSON.parse(str);
      const matches = [];
      function walk(node, parentDev) {
        if (!node || typeof node !== "object") return;
        if (Array.isArray(node)) {
          node.forEach((item) => walk(item, parentDev));
          return;
        }
        let dev = node["DeviceNode"] || node["dev-entry"] || node["DeviceIdentifier"] || node["BSDName"] || parentDev || "";
        if (typeof dev === "string" && dev.length > 0 && !dev.startsWith("/dev/")) {
          dev = "/dev/" + dev;
        }
        const mp = node["MountPoint"] || node["mount-point"] || node["mountPoint"];
        if (typeof mp === "string" && mp.startsWith("/Volumes/")) {
          matches.push((typeof dev === "string" ? dev : "") + "\t" + mp);
        }
        Object.values(node).forEach((val) => walk(val, dev));
      }
      walk(root, "");
      return matches.length ? matches[matches.length - 1] : "";
    }
  '
}

icns_path="$stage_root/icon.icns"
if [[ -f "assets/icon.png" ]] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
  iconset_dir="$stage_root/icon.iconset"
  mkdir -p "$iconset_dir"
  for sz in 16 32 128 256 512; do
    sips -z "$sz" "$sz" "assets/icon.png" --out "$iconset_dir/icon_${sz}x${sz}.png" >/dev/null
    dbl=$((sz * 2))
    if [[ "$dbl" -le 512 ]]; then
      sips -z "$dbl" "$dbl" "assets/icon.png" --out "$iconset_dir/icon_${sz}x${sz}@2x.png" >/dev/null
    fi
  done
  cp "assets/icon.png" "$iconset_dir/icon_512x512@2x.png"
  iconutil -c icns "$iconset_dir" -o "$icns_path"
fi

package_dmg() {
  local variant="$1"
  local stage_dir="$stage_root/$variant"
  local app="$stage_dir/Nuflow.app"
  local out_bin="$app/Contents/MacOS/nuflow-epub-optimizer"
  local rw_dmg="$stage_root/$variant-rw.dmg"
  local dmg="$dist_dir/Nuflow-$version-$variant.dmg"

  mkdir -p "$app/Contents/MacOS"
  mkdir -p "$app/Contents/Resources"
  if [[ -f "$icns_path" ]]; then
    cp "$icns_path" "$app/Contents/Resources/icon.icns"
  elif [[ -f "assets/icon.png" ]]; then
    cp "assets/icon.png" "$app/Contents/Resources/icon.png"
  fi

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
<key>CFBundleIconFile</key><string>icon</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST

  chmod +x "$out_bin"
  lipo -archs "$out_bin"
  codesign --force --deep --sign - "$app"
  codesign --verify --deep --strict "$app"

  ln -s /Applications "$stage_dir/Applications"
  if [[ -f "assets/dmg_background.png" ]]; then
    mkdir -p "$stage_dir/.background"
    cp "assets/dmg_background.png" "$stage_dir/.background/eink-bg.png"
  fi
  if [[ -f "$icns_path" ]]; then
    cp "$icns_path" "$stage_dir/.VolumeIcon.icns"
  fi

  rm -f "$rw_dmg" "$dmg"
  local attach_info="" vol_path="" vol_name=""
  if [[ "$use_diskutil_image" -eq 1 ]]; then
    diskutil image create from --format UDRW --volumeName "Nuflow" "$stage_dir" "$rw_dmg" >/dev/null
    attach_info="$(diskutil image attach --plist "$rw_dmg" | parse_attach_plist || true)"
    if [[ -n "$attach_info" ]]; then
      attached_dev="${attach_info%%$'\t'*}"
      vol_path="${attach_info#*$'\t'}"
    elif [[ -d "/Volumes/Nuflow" ]]; then
      vol_path="/Volumes/Nuflow"
    fi
  else
    hdiutil create -volname "Nuflow" -srcfolder "$stage_dir" -ov -format UDRW -fs HFS+ "$rw_dmg" >/dev/null
    attach_info="$(hdiutil attach -readwrite -noverify -noautoopen "$rw_dmg" | grep -E '/Volumes/' | tail -n 1 || true)"
    if [[ -n "$attach_info" ]]; then
      attached_dev="$(echo "$attach_info" | awk '{print $1}')"
      vol_path="$(echo "$attach_info" | sed -E 's/^.*(\/Volumes\/.*)$/\1/')"
    fi
  fi

  if [[ -n "$vol_path" ]]; then
    attached_dev="${attached_dev:-$vol_path}"
    vol_name="$(basename "$vol_path")"

    if command -v SetFile >/dev/null 2>&1 && [[ -f "$vol_path/.VolumeIcon.icns" ]]; then
      SetFile -a C "$vol_path" || true
    elif xcrun --find SetFile >/dev/null 2>&1 && [[ -f "$vol_path/.VolumeIcon.icns" ]]; then
      xcrun SetFile -a C "$vol_path" || true
    fi

    if [[ -f "$vol_path/.background/eink-bg.png" ]] && command -v osascript >/dev/null 2>&1; then
      osascript <<OSA || echo "Note: Finder layout skipped ($variant); E-Ink background bundled in .background/eink-bg.png"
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
    detach_mounted "$attached_dev"
    attached_dev=""
  fi

  if [[ "$use_diskutil_image" -eq 1 ]]; then
    diskutil image create from --format UDZO "$rw_dmg" "$dmg" >/dev/null
  else
    hdiutil convert "$rw_dmg" -format UDZO -imagekey zlib-level=9 -o "$dmg" >/dev/null
  fi
  rm -f "$rw_dmg"
  echo "Created $variant DMG: $dmg"
}

package_dmg universal
package_dmg apple-silicon
package_dmg intel
