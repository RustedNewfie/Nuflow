# Nuflow - EPUB Optimizer

<p align="center">
  <img src="assets/banner.png" alt="Nuflow - EPUB Optimizer banner" width="100%">
</p>

<p align="center">
  <a href="https://github.com/RustedNewfie/Nuflow/releases/latest"><b>Download</b></a> · <a href="#features">Features</a> · <a href="#documentation">Documentation</a> · <a href="#requirements-and-building-on-macos-windows--linux">Build</a>
</p>

<p align="center">
  <a href="https://github.com/RustedNewfie/Nuflow/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/RustedNewfie/Nuflow/ci.yml?style=flat-square&label=CI&color=black" alt="CI"></a> <a href="https://github.com/RustedNewfie/Nuflow/releases/latest"><img src="https://img.shields.io/github/v/release/RustedNewfie/Nuflow?style=flat-square&label=release&color=black" alt="Latest release"></a> <a href="https://github.com/RustedNewfie/Nuflow/releases"><img src="https://img.shields.io/github/downloads/RustedNewfie/Nuflow/total?style=flat-square&label=downloads&color=grey" alt="Downloads"></a> <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-black?style=flat-square" alt="License: MIT"></a> <img src="https://img.shields.io/badge/Rust-1.96%2B-black?style=flat-square" alt="Rust"> <img src="https://img.shields.io/badge/macOS%20%7C%20Windows%20%7C%20Linux-grey?style=flat-square" alt="macOS, Windows, Linux"> <img src="https://img.shields.io/badge/i18n-44_languages-black?style=flat-square" alt="44 languages">
</p>

A native **macOS, Windows 11/10 & Linux** desktop GUI written in Rust (`eframe`/`egui`). Batch-convert EPUB images to **WebP**, **JPEG**, or **PNG**, resize oversized illustrations, preserve meaningful `alt` text (removing only empty/filename-like alt, with an opt-in strip-all setting), remove bloated embedded fonts, clean reflow-breaking CSS layouts, reconcile OPF manifests, preview resulting sizes, and save optimized copies without modifying originals. Nuflow has a companion app, [Nufolio](https://github.com/RustedNewfie/Nufolio), a Sigil-compatible EPUB metadata & cover editor sharing the same E-Ink design system, and [Nuframe](https://github.com/RustedNewfie/Nuframe), a comic optimizer (CBZ/CBR/CB7/CBT) in the same family.

> **v0.14.0 in development (latest published release: v0.13.0, 2027-01-02):** Native **macOS**, **Windows 11/10 x64**, and **Linux `x86_64` & `aarch64` `.AppImage`**, **Inno Setup 6 `.exe` installer** + portable `.zip`, multi-platform CI with `cargo-audit`, EPUBCheck 5.4.0 output checks via `examples/epubcheck_export.rs` incl. `full_opts`, 5 `cargo-fuzz` targets, timeout-bounded release/nightly workflows, pinned `appimagetool` `1.9.1` SHA-256 and SHA-pinned Actions, Round 2 (`R2-01`–`R2-22`), Round 3 (`R3-01`–`R3-25`), Round 5 (`R5-01`–`R5-22`), Round 6 (`R6-01`–`R6-20`), and v0.13.0 (`REV-01`–`REV-24`, `AUD-01`–`AUD-25`) audit hardening, **282 standalone integration tests + 9 cross-platform / 10 Linux / 13 macOS inline unit tests (292 total on Linux, 291 on Windows, 295 on macOS)**. Synchronizes version `0.14.0` (`CFBundleVersion` `40`) across manifests, lockfiles, `installer/windows/nuflow.iss`, docs, and `.preview/` (`assets/dmg_background.png` still carries the v0.13.0 banner pending regeneration). See [USER_GUIDE.md](USER_GUIDE.md) for usage instructions and [CHANGELOG.md](CHANGELOG.md) for release notes.

## Features

- **E-Ink reader GUI redesign, Bitter typography & dual themes:** authentic monochrome E-Ink visual style featuring a framed drop-zone/queue card with solid scrollbars, a balanced hairline-divided 2-column 1px-bordered card layout with segmented `JPEG` / `WEBP` / `PNG` selector and custom E-Ink checkboxes and quality slider, a selectable console card with **Copy log** / **Clear log** header actions, fixed 1:1 desktop scaling (no top-bar or keyboard zoom), solid inverted primary CTAs, zero rounding, `BitterPro-Bold.ttf` & `BitterPro-Regular.ttf` slab-serif typography (with `DejaVuSans.ttf` glyph fallback), and two selectable themes:
  - **Paper (Light)** *(default)*: pure `#FFFFFF` background, solid black (`#000000`) typography, borders, and active highlights with high-contrast inverted text.
  - **Inverted (Dark)**: pure `#000000` background, crisp white (`#FFFFFF`) typography, borders, and active highlights with high-contrast inverted text.
  Switch themes live inside **Settings** with instant GUI preview and persistent storage in `settings.cfg`.
- **Default E-Ink Newfoundland dog app icon:** uses a single custom 512×512 monochrome line-art icon depicting a fluffy Newfoundland dog pressing down on an accordion-squashed stack of books (`assets/icon.png`, bundled into `Nuflow.app/Contents/Resources/icon.icns`, shown in the main header and About dialog, and converted to a 7-resolution `assets/icon.ico` embedded into `nuflow-epub-optimizer.exe` via `build.rs`).
- **Native desktop integration & Lucide E-Ink icon set:** macOS `About Nuflow - EPUB Optimizer`, `Settings…`, `Hide Nuflow - EPUB Optimizer`, and `Quit Nuflow - EPUB Optimizer` application menu (`muda`), Windows console-free release binary with embedded `VERSIONINFO` metadata, Linux Wayland/X11 `app_id` + `.desktop` integration, Settings and About dialogs with clickable links (`RustedNewfie.github.io`, `RustedNewfie@iCloud.com`, companion apps, and a GitHub star request — financial support is never expected, a star helps more people discover Nuflow), and 13 crisp **Lucide** monochrome E-Ink icons (`assets/icons/`, theme-adaptive Light/Dark tinting, ISC licensed) across headers, buttons, queue rows, and options.
- **44-language self-explanatory UI & hover tooltips:** automatically detects the OS language on first launch (`AppleLanguages` / `AppleLocale` on macOS, `GetUserPreferredUILanguages` / `GetUserDefaultLocaleName` on Windows, `LC_ALL` / `LANG` on POSIX, falling back to English), lets you switch and save any of 44 languages in **Settings** from a dropdown displaying native names prefixed with painted country/region flags (`English`, `Español`, `Français`, `Português`, `Deutsch`, `Türkçe`, `Polski`, `Čeština`, `Svenska`, `Suomi`, `Norsk`, `Dansk`, `Slovenčina`, `Slovenščina`, `Hrvatski`, `Italiano`, `Nederlands`, `Magyar`, `Română`, `Lietuvių`, `Latviešu`, `Eesti`, `Íslenska`, `Català`, `Euskara`, `Galego`, `Cymraeg`, `Gaeilge`, `Malti`, `Shqip`, `Tiếng Việt`, `Bahasa Indonesia`, `Bahasa Melayu`, `Filipino`, `Kiswahili`, `Українська`, `Български`, `Српски`, `Русский`, `Беларуская`, `Македонски`, `Ελληνικά`, `Հայերեն`, `ქართული`), and provides descriptive hover tooltips, theme labels, section headers, and batch savings/growth summaries across all 44 `src/i18n/<lang>.rs` files plus `src/i18n/extra.rs`.
- **Batch & drag-and-drop scrollable queue:** drop `.epub` files or folders (non-recursive) anywhere onto the highlighted drop-zone card with numbered, truncatable rows, per-item `×` removal, and an always-visible solid E-Ink scrollbar whenever more than 4 books are queued; all UTF-8 Unicode filenames and EPUB paths across all languages and scripts are preserved end-to-end (with `BitterPro-Regular.ttf` + `DejaVuSans.ttf` bundled for Latin, Extended European/Polish, Greek, Cyrillic, Armenian, Georgian, and Southeast Asian UI rendering).
- **"Open With" EPUB association (v0.12.0):** on macOS the app bundle declares the EPUB document type (`org.idpf.epub-container`, Alternate handler rank), so Finder **Open With → Nuflow** queues the book (including while Nuflow is already running); on Windows the Inno Setup installer optionally registers Nuflow in the `.epub` "Open With" menu (task `fileassoc`, checked by default, without changing the default handler); on Linux the `.desktop` entry declares `MimeType=application/epub+zip`. Command-line EPUB paths are queued at startup like dropped files.
- **Selectable output format** (positioned directly above the quality slider):
  - **JPEG** *(default)*: quality **80 by default**, alpha composited over a white background (`image/jpeg`).
  - **WebP**: lossy quality **80 by default** or optional lossless encoding (`image/webp`).
  - **PNG**: lossless RGBA encoding (`image/png`).
- **Proportional resizing & persistent Settings defaults:** defaults to **800 px max width** and **1280 px max height** (smaller images are kept untouched), enforces allowed bounds (**240–4,320 px** width, **320–7,680 px** height) with live restriction prompts, and lets you save custom default dimensions and language persistently via **Settings** (including 22 concise E-Ink reader presets, with redundant `"CrossPoint ESP32 · "` prefixes removed).
- **Automatic OS junk scrubbing & `<img>` `alt` cleanup:** runs automatically on every conversion—strips OS-generated archive junk (`__MACOSX/`, `.DS_Store`, AppleDouble `._*` files, `Thumbs.db`, and `desktop.ini`, case-insensitive) plus any stray OPF manifest items before image decoding, and removes only empty or filename-like `alt` attributes from `<img>` tags in all `.html`, `.xhtml`, and `.htm` files (meaningful alt is preserved for accessibility; an opt-in checkbox strips all alt) while preserving `src`, `style`, `class`, `id`, `data-*`, and EPUB structure.
- **Remove embedded fonts (on by default, toggleable per batch):** removes embedded font files (`.ttf`, `.otf`, `.woff`, `.woff2`, `.eot`, `.ttc`, `.dfont`), cleans OPF manifest items and font-only `META-INF/encryption.xml` entries, and strips `@font-face` blocks and removed font family names from CSS while preserving generic fallbacks (`serif`, `monospace`, etc.).
- **Safe dry-run preview, compact copyable console & non-destructive output:** runs the real conversion pipeline in temporary storage to report compact filename-only size changes (**`orig→new MB (% saved)`**), non-zero cleanup counts, any text issue details, and a final batch efficiency summary (`<success> out of <total> successfully converted - Saved <saved MB> (<% saved>)`) inside a selectable console copyable via mouse selection or keyboard shortcuts (`Cmd+A` / `Cmd+C`); saves `<book>_webp.epub`, `<book>_jpeg.epub`, or `<book>_png.epub` without overwriting existing files (the format suffix is controlled by the **Append format suffix (_jpeg, _webp, _png)** Settings option, on by default; turning it off keeps the original filename).
- **Standard EPUB packaging & Sigil-inspired validation:** writes uncompressed `mimetype` as the first ZIP member, compresses remaining entries with DEFLATE level 9, and validates ZIP container structure/UTF-8, XML/XHTML well-formedness (`quick_xml` balanced-tag & root checks across `.opf`, `.ncx`, `.xhtml`, `.svg`, `.smil`, plus void-tag-aware `.html`/`.htm`), OPF manifest ID uniqueness + `<spine>`/`toc`/`meta name="cover"`/`<guide>` cross-references, image `media-type` values, and post-rewrite internal file references (`src`, `href`, `xlink:href`, `srcset`, CSS `url(...)`/`@import`, NCX `content/@src`).

- **Optional image & cleanup tools (Left Column, off by default):**
  - **Remove duplicate images:** compares post-conversion image bytes, rewrites references via normalized EPUB-relative paths, and removes duplicate files and OPF items.
  - **Remove unreferenced images:** performs a conservative reference scan across OPF, HTML/XHTML, CSS, NCX, and SVG; deletes unreferenced images only when paths are resolvable and no dynamic scripts or ambiguous cover references exist.
  - **Convert images to 4-level E-Ink grayscale:** quantizes luminance to 4 levels (`0`, `85`, `170`, `255`) while preserving alpha. Pair with **Lossless WebP** or **PNG** to preserve exact levels.

### Experimental features (Right Column, off by default)

| Option | What it does |
|---|---|
| Drop fixed, flex, and grid layout CSS that breaks e-reader reflow | Strips `position: fixed/absolute/sticky` (plus `top`/`right`/`bottom`/`left`/`inset`/`z-index`), `display: flex/grid`, flex/grid/gap CSS rules, and fixed-width `<meta name="viewport">`, and switches `rendition:layout` from `pre-paginated` to `reflowable` while leaving chapters, body typography, and TOC (`nav`/`ncx`) untouched. |
| Remove unused CSS rules & stylesheets | Removes unreferenced `.css` files (following `<link>`, `<?xml-stylesheet?>`, and `@import` chains) and demonstrably unused `.class`/`#id` CSS rules across stylesheets and inline `<style>` blocks (UTF-8-safe; protects `@font-face`, `@page`, `@keyframes`, `*`, `html`, `body`, `:root`, bare element rules, and `:not()`/`:is()`/`:where()`/`:has()`). Fails closed if any `.js` file or `<script>` tag exists. |
| Repair unclosed HTML entities and legacy OCR markup | Repairs unclosed named HTML entities (`&nbsp`, `&amp`, `&lt`, `&gt`, `&quot`, `&apos`) in text nodes only. |
| Clean invisible characters, extra spacing, and legacy ligatures | Independently toggle zero-width/BOM characters, soft hyphens (`U+00AD`), legacy ligatures (`fi`, `fl`, `ff`, `ffi`, `ffl`, `st`), repeated spaces/tabs, and non-breaking spaces (`U+00A0`). |

## Image references and OPF manifest reconciliation

`src/resources.rs` performs path-aware rewriting and cleanup:

1. Resolves resource URIs relative to their source document (`OPS/text/ch.xhtml` + `../images/a.jpg` → `OPS/images/a.jpg`).
2. Decodes percent-encoded UTF-8 filenames (including Polish characters) for archive lookup and re-encodes rewritten URLs cleanly.
3. Preserves URL `#fragments` and `?queries`.
4. Rewrites `href`, `src`, `poster`, `xlink:href`, `data`, `srcset`, CSS `@import`, and both quoted and unquoted CSS `url(...)` references.
5. Protects EPUB3 `cover-image` items, `nav` items, EPUB2 `<meta name="cover" .../>` targets, `<guide><reference type="cover" .../>` files, and cover-named assets.
6. Reconciles OPF `<manifest>` entries after conversion: enforces the selected output format `media-type`, drops duplicate `href`/`id` entries and deleted image items, and inserts missing converted images.

## Requirements and building on macOS, Windows & Linux

### macOS

**Recommended — Homebrew:**

```sh
brew install --cask rustednewfie/tap/nuflow
```

This installs the latest published release into `/Applications` and launches with **no Gatekeeper prompt**: the cask removes the macOS quarantine attribute from `Nuflow.app` after installation. Disclosure: Nuflow is ad-hoc signed and **not notarized** by Apple, so stripping quarantine bypasses Gatekeeper's first-launch check for this app — install this way only if you trust this repository and its releases. Update later with `brew upgrade --cask rustednewfie/tap/nuflow`.

**Alternative — DMG:**

- **macOS** 11.0+ (Apple Silicon or Intel). Pre-built DMGs are ad-hoc signed (not notarized): if Gatekeeper blocks the first launch, use **System Settings → Privacy & Security → Open Anyway** on current macOS (Control-click → **Open** on older versions); see [USER_GUIDE.md](USER_GUIDE.md) §2 for details including the `xattr -dr com.apple.quarantine` fallback.
- **Xcode Command Line Tools:** `xcode-select --install`
- **Rust toolchain:** [https://rustup.rs](https://rustup.rs) (1.96+, per `rust-version` in `Cargo.toml`; dependencies pinned in the committed `Cargo.lock`)
- **Bundled font & E-Ink icon assets:** `assets/BitterPro-Bold.ttf`, `assets/BitterPro-Regular.ttf`, `assets/DejaVuSans.ttf` (`assets/FONT-LICENSE.txt`), 13 monochrome Lucide PNG icons in `assets/icons/` (`assets/LUCIDE-LICENSE.txt`), `assets/icon.png` (macOS), and `assets/icon.ico` (Windows) are embedded at compile time.

```sh
git clone https://github.com/RustedNewfie/Nuflow.git
cd Nuflow
cargo run --release
```

To build three compressed E-Ink-themed macOS `.dmg` disk images (styled with `assets/dmg_background.png`, native `.icns` app/volume icons, and framed `Nuflow.app` → `Applications` drag-and-drop placement) in `dist/`:
- `dist/Nuflow-0.14.0-universal.dmg` (`arm64` + `x86_64`)
- `dist/Nuflow-0.14.0-apple-silicon.dmg` (`arm64`)
- `dist/Nuflow-0.14.0-intel.dmg` (`x86_64`)

```sh
chmod +x scripts/build-universal.sh
./scripts/build-universal.sh
```

The script reads the version dynamically from `Cargo.toml` and packages native Universal, Apple Silicon, and Intel `.dmg` installers using clean HFS+ staging with warning-free execution and modern `diskutil eject` volume unmounting, matching `Cargo.toml` (`[[bin]] name = "nuflow-epub-optimizer"`, `[package.metadata.bundle] name = "Nuflow"`, identifier `io.github.rustednewfie.nuflow-epub-optimizer`, version `0.14.0`). Build logging is concise by default (architectures, signing, output paths, sizes and SHA-256 per DMG, plus cargo's per-crate `Compiling` lines for each architecture; hdiutil deprecation warnings and other tool chatter suppressed) — run `VERBOSE=1 ./scripts/build-universal.sh` for the full output of every tool exactly as emitted.

### Windows 11 / 10 (x64)
- **Windows 11 or 10 (x64)** with **Visual Studio Build Tools** ("Desktop development with C++", provides `rc.exe` for `build.rs`)
- **Rust toolchain:** [https://rustup.rs](https://rustup.rs) (1.96+, `x86_64-pc-windows-msvc`)
- **Inno Setup 6:** `choco install innosetup` (or from [jrsoftware.org](https://jrsoftware.org/isinfo.php))

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/build-windows.ps1
```

This builds `nuflow-epub-optimizer.exe` (`--release --locked`, GUI subsystem, embedded `assets/icon.ico` + `VERSIONINFO`), creates `dist\Nuflow-0.14.0-windows-x64-portable.zip`, runs `ISCC.exe` against `installer/windows/nuflow.iss` to produce `dist\Nuflow-0.14.0-windows-x64-setup.exe`, and writes lowercase `.sha256` files plus `SHA256SUMS-windows.txt`.

### Linux (`x86_64` & `aarch64` AppImage)
- **Ubuntu 22.04+ / Debian 12+ / Fedora / Arch / Raspberry Pi OS (64-bit)** with X11 or Wayland + OpenGL/EGL
- **System development libraries (for building from source):** `libgtk-3-dev`, `libxkbcommon-dev`, `pkg-config`, `desktop-file-utils`, `file` (and `curl` for `appimagetool`)
- **Rust toolchain:** [https://rustup.rs](https://rustup.rs) (1.96+, `--locked` build against `Cargo.lock`)

```sh
sudo apt-get update && sudo apt-get install -y libgtk-3-dev libxkbcommon-dev pkg-config desktop-file-utils file
bash scripts/build-linux.sh
```

This builds `target/release/nuflow-epub-optimizer` (`--release --locked`), stages `AppRun`, `installer/linux/io.github.rustednewfie.nuflow-epub-optimizer.desktop`, and `assets/icon.png` into an `AppDir`, packages `dist/Nuflow-0.14.0-linux-x86_64.AppImage` or `dist/Nuflow-0.14.0-linux-aarch64.AppImage` using pinned `AppImage/appimagetool` (`APPIMAGETOOL_VERSION=1.9.1`, with `APPIMAGE_EXTRACT_AND_RUN=1 --no-appstream` and default-pinned `1.9.1` SHA-256 verification for `x86_64` and `aarch64`, overridable via `APPIMAGETOOL_SHA256` / enforced with `APPIMAGETOOL_REQUIRE_SHA256=1` in release CI), and writes a matching `.sha256` checksum. At runtime the AppImage uses the host system's GTK3 (`libgtk-3-0`) and OpenGL/EGL; on Ubuntu 22.04+/24.04 without FUSE2 (`libfuse2`/`libfuse2t64`), run with `--appimage-extract-and-run`.

## Command line (headless)

The same binary works without the GUI, and a build without the default
`gui` feature (`cargo build --no-default-features`) contains no
eframe/egui at all:

```sh
nuflow-epub-optimizer optimize --output <dir> [--format jpeg|webp|png] \
    [--quality 1-100] [--lossless] [--no-suffix] <book.epub>...
nuflow-epub-optimizer --help
nuflow-epub-optimizer --version
```

Exit code is `0` when every book succeeded, `1` if any failed, `2` on a
usage error. The CLI uses the same pipeline guarantees as the GUI:
originals are never modified and existing outputs are never overwritten.
With no arguments (or plain EPUB paths, e.g. from "Open With") the GUI
starts as before.

## Unit and regression tests

The codebase includes **282 standalone integration tests** across 12 functional files in `tests/` (sharing `tests/common/mod.rs`), plus **9 cross-platform inline unit tests** (`src/app/worker.rs`, `src/css_cleanup/{layout,scanner,unused}.rs`, `src/pipeline/validator.rs`, `src/types.rs`), **1 Unix-only inline test** (`src/i18n/mod.rs`), and **3 macOS-only inline tests** (`src/macos_open.rs`) (**292 total on Linux, 291 on Windows, 295 on macOS**):

- `tests/html_cleanup_tests.rs` (27 tests): `is_html_file` detection, `<img>` `alt` removal (`alt="cover.png"`, `alt='image.jpg'`, `alt=""`, unquoted/boolean/`alt`-only, empty unquoted `alt= attr=...`, unquoted `alt=foo/>` self-closing preservation, missing `alt`, `data-alt` preservation, UTF-8-safe percent-decoded filename alt cleanup, meaningful alt preservation vs. filename-like removal, multi-word caption preservation, multiple images per XHTML, Polish filenames, comment/CDATA/PI/`<script>`/`<style>`/self-closing `<script/>`/`<style/>`/`<image>` skipping, backtick fallback), case-insensitive missing entity repair + underscore identifier boundary (`&amp_foo`) + tag-attribute/URL protection + consecutive `&amp&amp` repair, nested `<pre><code>` / `<textarea>` / `<kbd>` / `<samp>` / `<var>` / `<xmp>` / `<script>` / `<style>` / self-closing `<script/>` protection, bare `<` / quoted `>` edge cases, all invisible chars, ligatures, tabs, and `U+00A0` toggles, and Windows CRLF line-ending handling.
- `tests/css_cleanup_tests.rs` (32 tests): `is_font_file`/`is_css_file` checks, direct `strip_css_comments` scanner tests (strings, escapes, UTF-8, adjacent tokens, unclosed tails), embedded font file removal + no-font no-op + OPF/partial-`META-INF/encryption.xml` (incl. leading XML comment)/relative `META-INF/` fallback/SVG `<style>`/`@font-face`/`font-family` cleanup (incl. commented `@font-face`, comment before `:`, generic/kept family preservation, trailing comment after `!important`, quoted strings & paren preservation, external/data-URI/`local()`-only `@font-face` preservation, `quick-xml` `encryption.xml` handling), `fixed`/`sticky`/`absolute`/`flex`/`grid` CSS cleanup (incl. nesting depth cap, paren/bracket tracking, SVG `<style>`, comments before `!important`), quote-aware `style` attribute rewriting, attribute-order-independent `<meta name="viewport">` removal (ignoring raw HTML blocks, OPF XML comments, CDATA incl. `<!--` inside CDATA, and hyphenated `data-*`/`max-width` prefixes), comments/escaped quotes (`/* } */`, `\"}\"`, `content: "{"`), opt-in unused CSS cleanup (unreferenced `.css` + OPF sync, quote-aware & whitespace-less `@import` chaining & cycles, `.xhtml`/`.xml` `<?xml-stylesheet?>`, SVG `<style>`, short `<style>` blocks, `<script>` text inside `<style>`, quote-aware `<link>` + entity-decoded `href`, XML-entity class/id decoding, commented `<style>` skipping, empty `@supports`, UTF-8 selectors, quoted braces/escapes, protected at-rules/selectors, `<script>`/`.js`/non-UTF-8/unresolvable-link fail-closed guards), and Windows CRLF stylesheets/media queries.
- `tests/resources_tests.rs` (38 tests): multi-script UTF-8 percent-encoded URI resolution/round-trip, invalid/escaping/external URI rejections, directory collisions, query + `#fragment` preservation, XML entity decoding in markup refs and cover meta IDs (without XML-decoding CSS `url()`), CSS quoted-string safety (incl. inline `<style>`), quoted/unquoted CSS `url()` & `@import`, `srcset`, `imagesrcset`, `poster`, `data`, SVG `href`/`xlink:href`, hyphenated `data-*` prefix exclusion, byte-exact length-bucketed deduplication (incl. hash+equality multi-buffer regression and fail-closed no-rewrite when uncertain or protected), uppercase `CONTENT.OPF`, section-scoped OPF `<manifest>`/`<guide>`/`<metadata>` parsing, self-closing `<manifest/>` expansion, quote-aware `remove_opf_items()`/`reconcile_manifest()` `media-type`/`<meta name="cover">`/`<spine toc>`/`<guide><reference>` handling `title="a > b"` and strict `UnsupportedEncoding` UTF-8 errors, namespace-prefixed/whitespace `</manifest>` closing tags & XML comment/CDATA skipping, `container.xml` primary rootfile selection, image/non-image & external-item manifest ID collision handling, inline `<script>` unreferenced-image protection, fail-closed `.js`/unresolved-cover guards, EPUB2/EPUB3 cover & `nav` & `cover`-name protection, multi-rendition OPF handling, `<spine toc>` preference, `img_added_*` ID collision avoidance, and macOS/Windows OS junk detection & removal (including Windows backslash paths without false positives).
- `tests/imaging_tests.rs` (25 tests): `is_convertible_image` extension checks, direct `ensure_image_format_matches_extension` (`ImageFormatMismatch`/`ImageDecode`), `convert_entries_cancellable` (`Cancelled`), `TargetExists` error code, `ImageTraits` (`must_preserve`/`describe`), WebP (lossless & lossy, finite quality validation)/JPEG (including clamped quality & fast-path RGB/L8)/PNG (L8/RGB/RGBA preservation) encoding magic headers, bounded decoding limits (`MAX_IMAGE_WIDTH`/`MAX_IMAGE_HEIGHT` = `16,383` matching libwebp) + bounded GIF trait detection (incl. truncated/corrupt trailing frame) + animated GIF/WebP, multi-page TIFF & 16-bit PNG detection/preservation with warnings + APNG `acTL` animated preservation + WebP `encode_image` oversized/`0×0`/NaN guard, EXIF orientation across JPEG (little/big-endian APP1 `0x0112`, orientations 2–8), PNG (`eXIf`), WebP (`EXIF`), and TIFF, structured RIFF/PNG/JPEG segment scanning (skipping `0xFF` fill bytes & standalone markers, `APP2 ICC_PROFILE\0`, extended SOF markers preserving flags) and TIFF magic `42`, tag `262` `field_count == 1`, offset-followed `BitsPerSample`, empty trailing IFD & IFD cycle guard, 4-level E-Ink grayscale quantization, proportional oversized image resizing (`limits: None` & non-upscaling), directory/SVG skipping, case-only extension normalization, case-insensitive target collision checks, corrupt byte decoding errors, misnamed-format rejection (PNG bytes in a `.jpg` entry), and GIF/BMP/TIFF/WebP input conversion.
- `tests/pipeline_process_tests.rs` (28 tests): end-to-end synthetic EPUB `process()` across all output formats (plus `limits: None` + experimental repair/clean stats), missing/malformed `META-INF/container.xml` (`ErrorCode::MissingContainer`), directory ZIP entry `Stored` compression & extraction-loop `process_cancellable` halt, fail-fast existing-output & canonical same-path refusal (before ZIP parsing), ZIP bomb compression-ratio limit guard, large passthrough entry spooling & archive shape caps, parallel conversion determinism/cancellation, BOM vs. `<?xml encoding="..."?>` mismatch rejection, UTF-16 transcoding, UTF-32 LE/BE BOM rejection, typed error codes (missing OPF, NaN quality, existing output), and pre-cancelled token short-circuit, uppercase `CONTENT.OPF` end-to-end, automatic OS junk scrubbing + opt-in unused CSS cleanup end-to-end, Windows CRLF OPF/XHTML/CSS + Windows junk handling, animated GIF preservation unchanged, corrupt ZIP / missing OPF guards, zero dangling references after deduplication, font + reflow layout cleanup end-to-end, unquoted CSS `url()`/`srcset`/SVG `xlink:href`, duplicate EPUB2 cover ID preservation, case/NFC-variant entry and existing-output collision refusal, multi-byte XML declaration/comment `encoding=` handling + odd-length UTF-16 rejection, and byte-identical reproducible output with normalized ZIP-epoch timestamps.
- `tests/pipeline_validator_tests.rs` (28 tests): Sigil-inspired `validate()` checks covering UTF-8 BOM + XML/XHTML well-formedness (incl. HTML void tags, `xml:id`, and query fragments), malformed OPF XML reporting, broken fragment & missing metadata rejection, OPF manifest ID / nested `<metadata>` depth / `<spine>` / `toc` / `cover` / `<guide>` / image MIME cross-checks, CRC-corrupt binary entry & truncated preserved image rejection (incl. BMP `bfSize` and TIFF IFD offset bounds), XML nesting depth cap, checked-in fuzz seed corpus presence, `< 3`-entry / container `mimetype` (incl. directory rejection & oversized entry cap) / archive entry-name length cap / POSIX, Windows backslash/drive-letter, and reserved/trailing-dot ZIP path rejections, non-ASCII percent-encoded fragment safety, quote-aware & whitespace-less CSS `url()`/`@import`/`image-set()`/`-webkit-image-set()` ref extraction (incl. prefixed ASCII & UTF-8 identifiers), uppercase `CONTENT.OPF` validation, and post-rewrite internal link/CSS/SVG/SMIL/NCX/inline-`<script>` target checks. Plus 1 inline `#[cfg(test)]` unit test in `src/pipeline/validator.rs` (`missing_required_metadata_scopes_to_metadata_and_matches_end_tags`).
- `tests/types_tests.rs` (20 tests): `OutputFormat` metadata & path matching, `AppTheme` key aliases & localized labels, `ErrorCode::ALL` uniqueness/`Display`/plain-anyhow handling, `Stats::default()` & `Settings::default()` & `Stats::report()` formatting, `Settings` validation & `CleanCategories` (incl. `get_mut`), checked settings & `NuflowError` source chaining, `validate_dimensions_localized` & resize dimension bounds validation (`240–4,320 px` width × `320–7,680 px` height), E-Ink presets, O(1) Greek/Cyrillic `collision_key` folding, cross-platform `resolve_settings_path` (macOS, Windows `%APPDATA%`/`%LOCALAPPDATA%`/`%USERPROFILE%`, Linux XDG/`$HOME`), CRLF settings loading & `remove_unused_css` default `false`, 64 KiB prefs read cap, legacy & invalid `language_explicit` fallback, atomic `save_prefs_to` temp-file replacement, unknown-key preservation (last-wins duplicate collapse) & duplicate-key warnings, and persistent prefs save/load round-trip with fallback on partial or invalid values (safely ignoring legacy `app_icon=` keys). Plus 1 inline `#[cfg(test)]` unit test in `src/types.rs` (`invalid_language_explicit_records_warning`).
- `tests/i18n_tests.rs` (12 tests): all 96 `Translations` fields (including all 25 hover tooltips) plus exhaustive `src/i18n/extra.rs` helpers (`AppTheme` labels, appearance/section headings, short labels, console header/buttons/empty-state/scan-failure helpers, OS junk & unused CSS labels/tooltips/logs, localized error labels, `msg_worker_stopped`/`format_duplicate_output_warning`, numeric parity, and savings vs. net-growth batch summaries), unique codes/native names, heart-glyph presence, dimension-range validation across all 44 language files, macOS `AppleLanguages` and POSIX locale alias/edge-case parsing, Windows UTF-16 locale / multi-sz parsing, and candidate priority/fallback (plus 1 Unix-only inline test in `src/i18n/mod.rs` verifying non-deadlocking worker-thread stdout draining and child timeout reap).
- `tests/app_tests.rs` (54 tests): bundled `BitterPro-Regular.ttf` & `BitterPro-Bold.ttf` + `DejaVuSans.ttf`, `FONT-LICENSE.txt` (`SIL Open Font License`), `660×440` `dmg_background.png`, 13 Lucide PNG assets + `LUCIDE-LICENSE.txt` (ISC), default 512×512 E-Ink app icon + multi-res `assets/icon.ico` header/resolution check, Light/Dark `eink_visuals` contrast invariants, `made_with_layout_job` red About-panel heart styling across all 44 languages + position edge cases, `display_file_name` edge cases, compact filename-only console logs (incl. missing sizes, `0.0 KB` formatting & all optional counters) + copyable `LayoutJob` parity (incl. `FontFamily::Monospace` preservation) + amber `⚠` warning line tinting, conversion efficiency / zero-orig-bytes / partial `LogKind::Warning` / net-growth / localized summary lines, asset hygiene & strict cross-file version sync (`Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json` root + `packages[""]`, `nuflow.iss`, `build.rs`, `build-windows.ps1`, `build-linux.sh`, Linux `.desktop`), `rustArchive.ts` completeness (covering `src/`, `tests/`, and `examples/`), Windows `nuflow.iss` (21 languages) & `build.rs` `VERSIONINFO` hygiene, Linux `.desktop` & AppImage pinning/script + `.with_app_id` hygiene, workflow `macos-15`/SHA-pinning/`appimagetool` SHA-256/`cargo-audit`/macOS & Windows `fmt`+`clippy` hygiene, Polish/uppercase `.EPUB` queue ordering + `> 4`-book retention, queue cap & drop-detach recovery, `App::queue_cli_files` flag/extension filtering, non-recursive folder drop/deduplication & unreadable-dir handling, `open_settings()` discard, `settings_lang_explicit` dirty tracking, valid/invalid/reset/I/O-failure Settings state preservation (incl. Reset Defaults active-language error), accessibility & disabled-zoom source guards (incl. `labelled_by`, `Role::Slider`, queue `!self.busy`, `zoom_with_keyboard = false`), worker parallelism/key-release after failed convert/intermediate progress filename/preview cache/cancellation/disconnect recovery + `attach_worker()` progress reset, output filename collision detection (incl. case/NFC folding), CI/nightly/release timeout + EPUBCheck export + MSRV/pinned-`cargo-audit` hygiene, and `spawn_batch_worker` Preview/Convert/error batch execution.
- `tests/cli_tests.rs` (6 tests, headless-safe): CLI argument parsing, `wants_cli` aliases, `--flag=value` inline args & full `Settings` options (`--max-width`/`--max-height`/`--grayscale`/etc.), `-o`/`jpg`/`PNG`/`--` separator, usage/quality/inline-bool/missing-output-dir errors, `--no-suffix`/`--lossless` WebP, partial batch failure exit codes (`0`/`1`/`2`), and end-to-end `optimize` execution without the `gui` feature.
- `tests/property_tests.rs` (6 tests in 1 `proptest!` block, headless-safe): property-based tests for `href` relative/resolve round-trip & root-escape, alt cleanup idempotence, `strip_css_comments` idempotence, and Unicode NFC/NFD & case-folded `collision_key` invariants across Latin/Polish/German/Greek/Cyrillic.
- `tests/corpus_tests.rs` (6 tests): inventory and Public Domain/CC0 license verification across 132 multilingual EPUB fixtures (`tests/corpus/`), OCF `mimetype` / container conformance, WebP + embedded `dummy.ttf` font removal + layout/text cleanup across all 44 languages, JPEG/PNG conversion, and 4-level E-Ink grayscale + meaningful `alt` preservation.

GitHub Actions (`.github/workflows/ci.yml`) runs these checks automatically on `macos-15`, `windows-latest`, and `ubuntu-22.04` / `ubuntu-22.04-arm` (`x86_64` + `aarch64`, with Cargo caching, `--locked` builds, Rust `1.96+`, `desktop-file-validate`, plus PowerShell AST & Windows/Linux asset validation) alongside an Ubuntu preview web lint/build job (`npm ci` against the committed `package-lock.json`), an EPUBCheck 5.4.0 job validating both the raw `pan-tadeusz.epub` fixture and Nuflow's JPEG/WebP/PNG/`full_opts` outputs generated via `examples/epubcheck_export.rs`, an informational `cargo-llvm-cov` coverage job uploading `coverage-summary.txt`, and a `cargo-audit` security audit job, with `permissions: contents: read`, job-level `timeout-minutes` across CI/nightly/release workflows, and SHA-pinned Actions (`dtolnay/rust-toolchain` pinned to a commit SHA with explicit `toolchain:`); Dependabot (`.github/dependabot.yml`) proposes weekly Cargo/npm/GitHub Actions updates. Patch updates auto-merge after green CI (`.github/workflows/dependabot-auto-merge.yml`); minor/major updates are reviewed manually. A nightly macOS-only build (`.github/workflows/nightly-macos.yml`, 02:30 UTC) stores the DMGs as non-public artifacts for 30 days, and a release can promote them via the `macos_run_id` input instead of rebuilding on a macOS runner (same commit only).

For on-demand GitHub Releases, `.github/workflows/release.yml` (**Actions → Release (macOS, Windows & Linux) → Run workflow**, with optional `draft` / `prerelease` flags, or pushing a matching `v<version>` tag) runs a multi-platform pipeline (`validate` → parallel `build-macos` + `build-windows` + `build-linux` [`x86_64` + `aarch64`] → `publish-release`), packaging all three **ad-hoc signed** macOS installers (`Nuflow-<version>-universal.dmg`, `Nuflow-<version>-apple-silicon.dmg`, `Nuflow-<version>-intel.dmg`), the **Windows x64 Inno Setup installer** (`Nuflow-<version>-windows-x64-setup.exe`), the **Windows x64 portable archive** (`Nuflow-<version>-windows-x64-portable.zip`), and both **Linux AppImages** (`Nuflow-<version>-linux-x86_64.AppImage`, `Nuflow-<version>-linux-aarch64.AppImage`), generating unified `SHA256SUMS.txt` and per-file `*.sha256` checksums, and attaching all assets to the GitHub Release alongside extracted `CHANGELOG.md` notes plus macOS Gatekeeper, Windows SmartScreen, and Linux AppImage notes.

Run checks locally before creating release `v0.14.0`:

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
bash -n scripts/build-universal.sh scripts/build-linux.sh scripts/check-version-sync.sh
bash scripts/check-version-sync.sh
```

After verifying builds, inspect representative output EPUBs with **EPUBCheck**, **Apple Books**, **Sigil**, and **Calibre**.

## Safety and known limitations

- Original files are never modified; existing destination paths are never overwritten.
- Animated GIF/WebP, multi-page TIFF, and CMYK images are preserved unchanged (with a log warning) instead of being flattened or converted.
- EXIF orientation (`0x0112`) is applied automatically for JPEG, PNG (`eXIf`), WebP (`EXIF`), and TIFF during bounded image decoding before re-encoding strips embedded camera/editorial metadata (EXIF, XMP, ICC).
- Converting transparent PNG/WebP images to JPEG composites alpha onto a white background.
- Lossy WebP and JPEG compression may blur exact 4-level E-Ink grayscale steps.
- Some legacy e-readers lack WebP support; choose JPEG or PNG for maximum compatibility.
- DRM-protected EPUBs are unsupported.
- Batches of small books convert with bounded book-level parallelism (large books stay sequential); Preview results are cached per unchanged book+settings. Cancelling stops between stages — a single large image decode/encode cannot be interrupted mid-stage, but closing the window never blocks on it.
- The queue holds at most 10,000 books; excess files are reported as skipped.
- Built-in `validate()` stream-decompresses **every** entry verifying length and CRC-32 (binary entries included), checks image head/tail sanity for preserved images, and verifies ZIP packaging, UTF-8 text integrity, XML/XHTML well-formedness, OPF manifest IDs/`<spine>`/`toc`/`cover` cross-references, image MIME types, and internal file references; it is **not** a substitute for full W3C/IDPF EPUBCheck conformance validation.

## Repository structure

```text
Nuflow/
├── .github/
│   ├── workflows/
│   │   ├── ci.yml            # macOS, Windows & Linux (x86_64/aarch64) Rust CI + web preview CI
│   │   ├── release.yml       # Release workflow (15 files: 3 macOS DMGs + Windows Setup/ZIP + 2 Linux AppImages + per-file *.sha256 + SHA256SUMS.txt; optional macos_run_id nightly promotion)
│   │   ├── nightly-macos.yml # Nightly macOS-only DMG build, non-public artifacts kept 30 days
│   │   └── dependabot-auto-merge.yml # Auto-merges Dependabot patch updates after green CI
│   └── dependabot.yml        # Weekly Cargo/npm/GitHub Actions dependency updates
├── .preview/                 # Interactive monochrome E-Ink web preview (44-language workbench, icon/preset browser, filterable Rust explorer)
├── build.rs                  # Windows-only icon/VERSIONINFO/application-manifest resource embedder (rc.exe / windres, zero build-deps)
├── Cargo.toml                # Defines [lib] nuflow_epub_optimizer + [[bin]] nuflow-epub-optimizer
├── Cargo.lock                # Pinned Rust dependencies for reproducible builds
├── package.json              # Web preview dependencies & scripts (version synced with Cargo.toml)
├── package-lock.json         # Pinned preview dependencies for `npm ci`
├── metadata.json             # Project metadata for preview/tooling
├── CHANGELOG.md
├── LICENSE
├── README.md
├── SKILL.md
├── USER_GUIDE.md             # End-user guide covering macOS, Windows 11 & Linux installation, formats & troubleshooting
├── assets/
│   ├── icons/                      # 13 monochrome Lucide E-Ink PNG icons (64x64)
│   ├── banner.png                  # README banner (light E-Ink)
│   ├── LUCIDE-LICENSE.txt          # Lucide Icons ISC attribution & notice
│   ├── BitterPro-Bold.ttf          # Bold E-Ink slab-serif font for headings & CTAs (bundled, SIL OFL 1.1)
│   ├── BitterPro-Regular.ttf       # Primary E-Ink slab-serif UI font (bundled, SIL OFL 1.1)
│   ├── DejaVuSans.ttf              # Secondary Unicode fallback & monospace UI font (bundled)
│   ├── FONT-LICENSE.txt            # Bitter Pro (SIL OFL 1.1) & Bitstream Vera / DejaVu license
│   ├── dmg_background.png          # Monochrome E-Ink macOS DMG installer background (660x440, v0.13.0 banner)
│   ├── icon.ico                    # Multi-res Windows icon (256/128/64/48/32/24/16 px, embedded via build.rs)
│   └── icon.png                    # Default macOS/Linux bundle & window icon (Line-Art Squircle, 512x512)
├── examples/
│   └── epubcheck_export.rs         # Converts sample EPUB to JPEG/WebP/PNG/full_opts outputs for CI EPUBCheck validation
├── fuzz/                           # Standalone cargo-fuzz workspace (opf_validate, zip_entries, html_cleanup, imaging_detect, css_cleanup)
├── installer/
│   ├── linux/
│   │   └── io.github.rustednewfie.nuflow-epub-optimizer.desktop # Freedesktop .desktop entry for Linux AppImage
│   └── windows/
│       └── nuflow.iss              # Inno Setup 6 x64 installer script (21 languages, LZMA2/max, per-user default)
├── scripts/
│   ├── build-linux.sh              # Linux AppImage builder (x86_64 & aarch64) reading version from Cargo.toml
│   ├── build-universal.sh          # macOS E-Ink .dmg builder reading version from Cargo.toml
│   ├── build-windows.ps1           # Windows x64 Setup .exe + portable .zip + SHA-256 builder
│   ├── check-version-sync.sh       # Cross-file version sync & stale/platform-asset guard run in CI
│   ├── generate-preview-locales.py # Generates .preview locale strings from src/i18n
│   └── generate-corpus.py          # Generator for the 132 multilingual public-domain EPUB test fixtures
├── src/
│   ├── lib.rs                      # Library crate root exposing modules for binary & standalone tests
│   ├── main.rs                     # Thin launcher (Windows GUI subsystem in release) delegating to app::run()
│   ├── app/                        # Modularized egui GUI (public API re-exported from mod.rs)
│   │   ├── mod.rs                  # App state, cached log text, layout, eframe::App, run()
│   │   ├── console.rs              # Compact log formatting, localized summaries, LayoutJob builder
│   │   ├── theme.rs                # E-Ink Light/Dark visuals, Lucide icon helpers, app icon loader
│   │   ├── flags.rs                # Painted 18x12 country/region flag renderer (44 languages)
│   │   ├── dialogs.rs              # Localized Settings & About windows, red heart LayoutJob
│   │   ├── options.rs              # Standard Optimizations & Experimental Features option cards
│   │   ├── queue.rs                # Drag-and-drop EPUB queue card with solid scrollbar
│   │   └── worker.rs               # Unified Preview & Convert background batch worker (panic-safe DoneGuard)
│   ├── types.rs                    # AppTheme, OutputFormat, Settings, Stats & atomic cross-platform prefs persistence
│   ├── macos_open.rs               # macOS Finder "Open With" kAEOpenDocuments handler (macOS-only)
│   ├── errors.rs                   # Typed NuflowError / ErrorCode definitions
│   ├── menu.rs               # Localized macOS native menu (About/Settings/Hide/Quit)
│   ├── i18n/                 # 44 separate language files + extra helpers + locale auto-detection
│   │   ├── mod.rs            # Language enum, macOS/Windows/POSIX locale detector, 96-field Translations
│   │   ├── extra.rs          # Macro-driven 44-language UI helpers & batch summary formatter
│   │   └── *.rs              # 44 language modules (be, bg, ca, cs, cy, da, de, el, en, es, et, eu, fi, fil, fr, ga, gl, hr, hu, hy, id, is, it, ka, lt, lv, mk, ms, mt, nb, nl, pl, pt, ro, ru, sk, sl, sq, sr, sv, sw, tr, uk, vi)
│   ├── imaging.rs            # Bounded decoding, EXIF orientation, WebP/JPEG/PNG fast-path encoding, resizing & E-Ink grayscale
│   ├── html_cleanup.rs       # Standard <img> alt cleanup & experimental state-machine text-node cleanup
│   ├── css_cleanup.rs        # Facade re-exporting the CSS cleanup public API
│   ├── css_cleanup/          # fonts.rs, layout.rs, unused.rs, scanner.rs (shared UTF-8 CSS lexer), shared.rs
│   ├── resources.rs          # Case-insensitive OPF detection, XML entity-safe manifest sync, O(N) image dedup, OS junk scrub
│   └── pipeline/             # Modularized EPUB processor & structural validator
│       ├── mod.rs            # Canonical no-overwrite check, bounded ZIP extraction, cleanup & atomic save
│       └── validator.rs      # Single-pass Sigil-inspired validator (bounded reads, XML/OPF/spine/toc/cover/guide/links)
└── tests/
    ├── common/mod.rs               # Shared EPUB/PNG fixture builders
    ├── corpus/                     # 132 public-domain EPUB fixtures (3 per language × 44 langs) + CORPUS.md + LICENSE-CORPUS.md
    ├── app_tests.rs                # Bundled fonts, 13 Lucide icons, logs, lockfile/archive/Windows hygiene, worker & accessibility tests
    ├── cli_tests.rs                # Headless CLI argument parsing and end-to-end optimize tests
    ├── corpus_tests.rs             # End-to-end 132-book 44-language open-source EPUB corpus tests
    ├── css_cleanup_tests.rs        # Font removal, reflow CSS, comments/quotes, unused CSS & fail-closed tests
    ├── html_cleanup_tests.rs       # <img> alt stripping and text-node cleanup tests
    ├── i18n_tests.rs               # 44-language schema (96 fields + extra.rs), parity, error labels & locale parser tests
    ├── imaging_tests.rs            # WebP/JPEG/PNG encoding, animated/multi-page preservation & 4-level grayscale tests
    ├── pipeline_process_tests.rs   # End-to-end EPUB optimization, spool/caps, parallelism, UTF-16, OS junk & GIF tests
    ├── pipeline_validator_tests.rs # Structural validator, CRC/image integrity, XML depth cap, fuzz seeds & traversal tests
    ├── property_tests.rs           # Property-based (proptest) href, alt-cleanup & Unicode collision_key tests
    ├── resources_tests.rs          # OS junk scrubbing, comments, ID collisions, dedup, script guards & OPF tests
    └── types_tests.rs              # Dimension bounds, settings validation, error sources & persistent preferences tests
```

## Documentation

- [USER_GUIDE.md](USER_GUIDE.md) — End-user guide covering macOS, Windows 11 & Linux installation, formats & troubleshooting.
- [CHANGELOG.md](CHANGELOG.md) — Version history and release notes.
- [SKILL.md](SKILL.md) — Architecture, conventions, and contributor/agent reference.

## License

**Nuflow - EPUB Optimizer** is licensed under the [MIT License](LICENSE).

The bundled `assets/BitterPro-Regular.ttf` and `assets/BitterPro-Bold.ttf` fonts are licensed under the **SIL Open Font License, Version 1.1**, and `assets/DejaVuSans.ttf` is distributed under the permissive Bitstream Vera / DejaVu Fonts license; see [`assets/FONT-LICENSE.txt`](assets/FONT-LICENSE.txt).

Desktop GUI icons in `assets/icons/` are sourced from **Lucide Icons** (`lucide.dev`) under the **ISC License**; see [`assets/LUCIDE-LICENSE.txt`](assets/LUCIDE-LICENSE.txt).

## Author

- Website: [RustedNewfie.github.io](https://RustedNewfie.github.io)
- Contact: [RustedNewfie@iCloud.com](mailto:RustedNewfie@iCloud.com)

Made with ❤️ by RustedNewfie
