#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

[[ "$(uname -s)" == Linux ]] || { echo 'Run this on Linux' >&2; exit 1; }

for tool in cargo sha256sum pkg-config; do
  command -v "$tool" >/dev/null || { echo "Missing required tool: $tool" >&2; exit 1; }
done

version="$(grep -m1 '^version = ' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')"
[[ -n "$version" ]] || { echo "Failed to read version from Cargo.toml" >&2; exit 1; }

raw_arch="$(uname -m)"
case "$raw_arch" in
  x86_64|amd64)
    arch="x86_64"
    ;;
  aarch64|arm64)
    arch="aarch64"
    ;;
  *)
    echo "Unsupported Linux architecture: $raw_arch (expected x86_64 or aarch64)" >&2
    exit 1
    ;;
esac

app_id="io.github.rustednewfie.nuflow-epub-optimizer"
desktop_src="installer/linux/${app_id}.desktop"
icon_src="assets/icon.png"

for req in "$desktop_src" "$icon_src" "LICENSE" "README.md" "USER_GUIDE.md"; do
  [[ -f "$req" ]] || { echo "Missing required packaging file: $req" >&2; exit 1; }
done

if command -v desktop-file-validate >/dev/null 2>&1; then
  desktop-file-validate "$desktop_src"
fi

if [[ "${SKIP_CARGO_TEST:-0}" != "1" ]]; then
  cargo test --locked
fi

if [[ "${SKIP_CARGO_BUILD:-0}" != "1" ]]; then
  cargo build --release --locked
fi

bin_src="target/release/nuflow-epub-optimizer"
[[ -x "$bin_src" ]] || { echo "Release binary not found at $bin_src" >&2; exit 1; }

stage_root="$(mktemp -d)"
cleanup() {
  rm -rf "$stage_root"
}
trap cleanup EXIT

appdir="${stage_root}/Nuflow.AppDir"
mkdir -p \
  "${appdir}/usr/bin" \
  "${appdir}/usr/share/applications" \
  "${appdir}/usr/share/icons/hicolor/512x512/apps" \
  "${appdir}/usr/share/doc/nuflow-epub-optimizer"

install -m 0755 "$bin_src" "${appdir}/usr/bin/nuflow-epub-optimizer"
install -m 0644 "$desktop_src" "${appdir}/usr/share/applications/${app_id}.desktop"
install -m 0644 "$desktop_src" "${appdir}/${app_id}.desktop"
install -m 0644 "$icon_src" "${appdir}/usr/share/icons/hicolor/512x512/apps/${app_id}.png"
install -m 0644 "$icon_src" "${appdir}/${app_id}.png"
install -m 0644 "$icon_src" "${appdir}/.DirIcon"
install -m 0644 "LICENSE" "README.md" "USER_GUIDE.md" "${appdir}/usr/share/doc/nuflow-epub-optimizer/"

cat > "${appdir}/AppRun" <<'EOF'
#!/usr/bin/env sh
HERE="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
exec "${HERE}/usr/bin/nuflow-epub-optimizer" "$@"
EOF
chmod 0755 "${appdir}/AppRun"

appimagetool_bin="${APPIMAGETOOL:-}"
if [[ -z "$appimagetool_bin" ]]; then
  if command -v appimagetool >/dev/null 2>&1; then
    # Local dev convenience: trust preinstalled appimagetool in PATH (CI has none and verifies the pinned download below).
    appimagetool_bin="$(command -v appimagetool)"
  else
    command -v curl >/dev/null || { echo "Missing curl to download appimagetool" >&2; exit 1; }
    appimagetool_version="${APPIMAGETOOL_VERSION:-1.9.1}"
    appimagetool_sha256="${APPIMAGETOOL_SHA256:-}"
    if [[ -z "$appimagetool_sha256" && "$appimagetool_version" == "1.9.1" ]]; then
      case "$arch" in
        x86_64)
          appimagetool_sha256="ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0"
          ;;
        aarch64)
          appimagetool_sha256="f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158"
          ;;
      esac
    fi
    appimagetool_url="https://github.com/AppImage/appimagetool/releases/download/${appimagetool_version}/appimagetool-${arch}.AppImage"
    appimagetool_bin="${stage_root}/appimagetool-${arch}.AppImage"
    curl -fsSL "$appimagetool_url" -o "$appimagetool_bin"
    if [[ -n "$appimagetool_sha256" ]]; then
      if ! printf '%s  %s\n' "$appimagetool_sha256" "$appimagetool_bin" | sha256sum -c -; then
        rm -f "$appimagetool_bin"
        echo "appimagetool SHA-256 verification failed for ${appimagetool_url}" >&2
        exit 1
      fi
    elif [[ "${APPIMAGETOOL_REQUIRE_SHA256:-0}" == "1" ]]; then
      rm -f "$appimagetool_bin"
      echo "APPIMAGETOOL_SHA256 is required when APPIMAGETOOL_REQUIRE_SHA256=1" >&2
      exit 1
    else
      echo "Warning: appimagetool ${appimagetool_version} downloaded without APPIMAGETOOL_SHA256 verification." >&2
    fi
    chmod 0755 "$appimagetool_bin"
  fi
fi

dist_dir="$PWD/dist"
mkdir -p "$dist_dir"
out_name="Nuflow-${version}-linux-${arch}.AppImage"
out_path="${dist_dir}/${out_name}"
rm -f "$out_path" "${out_path}.sha256"

ARCH="$arch" APPIMAGE_EXTRACT_AND_RUN=1 "$appimagetool_bin" --no-appstream "$appdir" "$out_path"
chmod 0755 "$out_path"

(
  cd "$dist_dir"
  sha256sum "$out_name" > "${out_name}.sha256"
)

echo "Built: ${out_path}"
