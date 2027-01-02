# Nuflow - EPUB Optimizer — User Guide

Welcome to **Nuflow - EPUB Optimizer** (`v0.14.0` in development; latest published download is `v0.13.0`), a native **macOS, Windows 11/10 & Linux** desktop application featuring high-contrast E-Ink slab-serif typography (`Bitter Pro` bold headings and regular body text) and crisp monochrome **Lucide** E-Ink icons for shrinking, cleaning, and preparing EPUB e-books for modern and classic e-readers without ever altering your original files. Every control, option, button, and setting in the interface also includes a localized hover tooltip explaining its exact behavior in all 44 languages.

---

## Table of Contents

1. [Key Guarantees](#1-key-guarantees)
2. [Installation & Launching (macOS, Windows & Linux)](#2-installation--launching-macos-windows--linux)
3. [Quick Start](#3-quick-start)
4. [Managing Your EPUB Queue](#4-managing-your-epub-queue)
5. [Output Image Formats & Quality](#5-output-image-formats--quality)
6. [Image Resizing & Allowed Bounds](#6-image-resizing--allowed-bounds)
7. [Standard & Image Optimizations (Left Column)](#7-standard--image-optimizations-left-column)
8. [Experimental Features (Right Column)](#8-experimental-features-right-column)
9. [Preview vs. Convert & Reading the Log](#9-preview-vs-convert--reading-the-log)
10. [Settings, Appearance, Languages & Persistent Defaults](#10-settings-appearance-languages--persistent-defaults)
11. [Built-In Validation & External Testing](#11-built-in-validation--external-testing)
12. [Recommended Presets by Reader](#12-recommended-presets-by-reader)
13. [Troubleshooting & Known Limitations](#13-troubleshooting--known-limitations)

---

## 1. Key Guarantees

- **Non-destructive by design:** Your source `.epub` files are strictly read-only. Nuflow never overwrites original files or previously generated output files in your destination folder.
- **Safe temporary validation:** Every converted EPUB is assembled in a temporary file, validated for ZIP packaging, UTF-8 text integrity, XML/XHTML well-formedness, OPF integrity, and internal links, and only then persisted atomically to the output folder.
- **Full Unicode support:** Book titles, folders, internal EPUB paths, CSS selectors, and text across Latin, Polish, Cyrillic, Greek, Arabic, Japanese, Armenian, Georgian, and all other scripts are preserved end-to-end.

---

## 2. Installation & Launching (macOS, Windows & Linux)

> **Note:** v0.14.0 is not released yet — the latest published release is **v0.13.0** (2027-01-02), so downloaded asset filenames carry `0.13.0` as shown in the pre-built download options below; building from source produces `0.14.0` artifact names.

### macOS — Option A: Homebrew (Recommended)
1. Install the latest published release from the author's Homebrew tap:
   ```sh
   brew install --cask rustednewfie/tap/nuflow
   ```
2. Launch **Nuflow** from `/Applications` (or Spotlight). There is **no Gatekeeper prompt** on first launch: the cask removes the macOS quarantine attribute from `Nuflow.app` after installation. Disclosure: Nuflow is ad-hoc signed and **not notarized** by Apple, so stripping quarantine bypasses Gatekeeper's first-launch check for this app — install this way only if you trust this repository and its releases.
3. Update later with `brew upgrade --cask rustednewfie/tap/nuflow`, or remove it with `brew uninstall --cask rustednewfie/tap/nuflow`.

### macOS — Option B: Pre-Built `.dmg` Installer
1. Download the `.dmg` matching your Mac (`Nuflow-0.13.0-universal.dmg`, `Nuflow-0.13.0-apple-silicon.dmg`, or `Nuflow-0.13.0-intel.dmg` for macOS 11.0+) from GitHub Releases (or build locally), along with its matching `.dmg.sha256` file or `SHA256SUMS.txt`.
2. Optional checksum verification in Terminal:
   ```sh
   shasum -a 256 -c Nuflow-0.13.0-universal.dmg.sha256
   ```
3. Open the E-Ink styled `.dmg` window (`E-Ink Edition for macOS · v0.13.0`) and drag `Nuflow.app` across the arrow into the `Applications` box.
4. If macOS Gatekeeper blocks the first launch of this ad-hoc signed (not notarized) release, open **System Settings → Privacy & Security**, scroll to the message about `Nuflow.app` being blocked, click **Open Anyway**, and confirm. On older macOS versions, **Control-click** (right-click) `Nuflow.app` in Finder, choose **Open**, and confirm **Open** instead. If the app only bounces in the Dock without any dialog, clear the quarantine flag in Terminal: `xattr -dr com.apple.quarantine /Applications/Nuflow.app`.

### macOS — Option C: Building from Source
1. Install **Xcode Command Line Tools** (`xcode-select --install`) and **Rust 1.96+** ([https://rustup.rs](https://rustup.rs); `rust-version` in `Cargo.toml`). Dependencies are pinned in the committed `Cargo.lock`, so builds are reproducible.
2. Clone the repository and run directly or build all three `.dmg` installers in `dist/` (`Nuflow-0.14.0-universal.dmg`, `Nuflow-0.14.0-apple-silicon.dmg`, `Nuflow-0.14.0-intel.dmg`):
   ```sh
   git clone https://github.com/RustedNewfie/Nuflow.git
   cd Nuflow
   cargo run --release
   ```
   Or package all three `Nuflow.app` DMGs into `dist/` (clean warning-free packaging with modern `diskutil eject` volume unmounting):
   ```sh
   chmod +x scripts/build-universal.sh scripts/check-version-sync.sh
   ./scripts/build-universal.sh
   ```
   The build log is concise by default (architectures, signing, output paths, sizes and SHA-256 per DMG, with hdiutil deprecation warnings and verbose tool output suppressed); prefix with `VERBOSE=1` for the full output of every tool.

### Windows 11 / 10 (x64) — Option A: Standard Setup `.exe` Installer
1. Download `Nuflow-0.13.0-windows-x64-setup.exe` from GitHub Releases (along with `Nuflow-0.13.0-windows-x64-setup.exe.sha256` or `SHA256SUMS.txt`).
2. Optional checksum verification in PowerShell:
   ```powershell
   Get-FileHash .\Nuflow-0.13.0-windows-x64-setup.exe -Algorithm SHA256
   ```
3. Run the installer (Inno Setup 6 wizard supporting 21 languages). By default it installs per-user without requiring Administrator rights; you can also choose all-users install if prompted.
4. Because the Windows binary is unsigned, **Windows SmartScreen** may show a prompt on first launch — click **More info** → **Run anyway**.

### Windows 11 / 10 (x64) — Option B: Portable `.zip`
1. Download `Nuflow-0.13.0-windows-x64-portable.zip` and verify its SHA-256 checksum with `Get-FileHash` if desired.
2. Extract the archive anywhere and launch `nuflow-epub-optimizer.exe` directly (no installation required).

### Windows 11 / 10 (x64) — Option C: Building from Source
1. Install **Visual Studio Build Tools** (C++ workload for `rc.exe`), **Rust 1.96+** (`x86_64-pc-windows-msvc`), and **Inno Setup 6** (`choco install innosetup`).
2. Run:
   ```powershell
   pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/build-windows.ps1
   ```
   This outputs `dist\Nuflow-0.14.0-windows-x64-setup.exe`, `dist\Nuflow-0.14.0-windows-x64-portable.zip`, `.sha256` files, and `SHA256SUMS-windows.txt`.

### Linux (`x86_64` & `aarch64`) — Option A: Pre-Built `.AppImage`
1. Download `Nuflow-0.13.0-linux-x86_64.AppImage` (Intel/AMD) or `Nuflow-0.13.0-linux-aarch64.AppImage` (ARM64) from GitHub Releases (along with its matching `.sha256` file or `SHA256SUMS.txt`).
2. Optional checksum verification:
   ```sh
   sha256sum -c Nuflow-0.13.0-linux-x86_64.AppImage.sha256
   ```
3. Make the file executable and launch:
   ```sh
   chmod +x Nuflow-0.13.0-linux-*.AppImage
   ./Nuflow-0.13.0-linux-x86_64.AppImage
   ```
4. **Runtime notes:** Built on Ubuntu 22.04 (`glibc 2.35+`) using your host GTK3 (`libgtk-3-0`) and OpenGL/EGL drivers. On Ubuntu 22.04+ / 24.04 if FUSE2 (`libfuse2` / `libfuse2t64`) is not installed, launch with `--appimage-extract-and-run` (or install `libfuse2t64`).

### Linux (`x86_64` & `aarch64`) — Option B: Building from Source
1. Install build dependencies and **Rust 1.96+**:
   ```sh
   sudo apt-get update && sudo apt-get install -y libgtk-3-dev libxkbcommon-dev pkg-config desktop-file-utils file
   ```
2. Build the `.AppImage` in `dist/`:
   ```sh
   bash scripts/build-linux.sh
   ```
   This outputs `dist/Nuflow-0.14.0-linux-<arch>.AppImage` and `dist/Nuflow-0.14.0-linux-<arch>.AppImage.sha256`.

---

## 3. Quick Start

1. **Add EPUBs:** Click **Add EPUB files…** or drag-and-drop `.epub` files (or folders containing `.epub` files) onto the window.
2. **Choose Image Settings:** Pick **WebP**, **JPEG**, or **PNG**, adjust quality (if applicable), and confirm max resize limits (default `800 × 1280 px`).
3. **Review Standard Cleanup:** Keep **Remove embedded fonts** checked unless a book relies on specialized fonts (such as sheet music, math symbols, or custom display typography).
4. **Pick Output Folder:** Click **Select output folder…** and choose a destination directory.
5. **Preview or Convert:**
   - Click **Preview savings & issues (dry run)** to run a dry-run in temporary storage and inspect exact MB savings and report counts before writing anything.
   - Click **Convert, validate & save** to save `<book>_webp.epub`, `<book>_jpeg.epub`, or `<book>_png.epub` into the chosen folder (or the original filename, if **Append format suffix** is turned off in **Settings**).

---

## 4. Managing Your EPUB Queue

- **Add EPUB files…:** Opens a multi-select file picker filtered to `.epub` files inside the bordered drop-zone & queue card.
- **Drag and drop:** Drop one or more `.epub` files or folders anywhere onto the app window (the drop-zone border highlights automatically while hovering files).
  - Dropped folders are scanned **non-recursively** (only `.epub` files directly inside the dropped folder are queued).
  - Duplicate queue paths are ignored automatically.
- **Scrollable queue (>4 books):** Queued books appear numbered inside a dedicated scroll region with an always-visible solid E-Ink scrollbar whenever more than 4 books are queued, so large batches remain easy to inspect.
- **Remove a single book:** Click **`×`** on the right side of any queued file row (hover over a filename to see its full disk path).
- **Clear all:** Empties the file queue and clears the activity log.
- **Open With (v0.12.0):** right-click an `.epub` in Finder (macOS) or Explorer (Windows, if the installer's "Open With" registration task was left checked) and choose **Open With → Nuflow** to queue it — also while Nuflow is already running on macOS. This does not change your default EPUB reader. On Linux the AppImage `.desktop` entry declares the EPUB MIME type, and EPUB paths passed on the command line are queued at startup.
- While a batch is running (**Processing…**), queue changes and option edits are temporarily locked to guarantee consistent results.

---

## 5. Output Image Formats & Quality

The **Output image format** selector sits directly above the quality controls (hover over any format option for a quick reader compatibility summary):

| Format | Output Filename Suffix | Quality Setting | Alpha / Transparency | Best For |
|---|---|---|---|---|
| **WebP** | `_webp.epub` | Lossy quality slider (`1–100`, default **80**) or **Lossless WebP** checkbox | Preserved | Modern readers (Kobo, Apple Books, PocketBook, KOReader, Thorium, modern Kindles via Send to Kindle) seeking smallest file sizes |
| **JPEG** *(default)* | `_jpeg.epub` | Quality slider (`1–100`, default **80**) | Composited onto a **solid white** background | Older e-readers or strict compatibility with legacy EPUB2 devices |
| **PNG** | `_png.epub` | Lossless (slider disabled) | Preserved | Line art, manga/diagrams, or exact **4-level E-Ink grayscale** without compression artifacts |

### Output filename suffix
- **Append format suffix (_jpeg, _webp, _png)** in **Settings** is **on by default**: outputs are saved as `name_jpeg.epub`, `name_webp.epub`, or `name_png.epub`, matching the selected format.
- Turn it off to keep the original filename. Originals and existing files are never overwritten either way.

### Notes on Image Handling
- Animated GIF/WebP, multi-page TIFF, and CMYK images are preserved unchanged with a log warning instead of being flattened or converted.
- EXIF orientation metadata (JPEG, PNG `eXIf`, WebP `EXIF`, and TIFF) is applied automatically before re-encoding strips embedded camera/editorial metadata (`EXIF`, `XMP`, `ICC`).
- Nuflow automatically updates image extensions and MIME types (`image/webp`, `image/jpeg`, `image/png`) in all HTML/XHTML, SVG, CSS (including `@import` and both quoted and unquoted `url(...)`), NCX, and OPF manifest files.

---

## 6. Image Resizing & Allowed Bounds

- **Resize oversized images (proportional downscale only):** Enabled by default.
- Images larger than **Max width** or **Max height** are scaled down proportionally so both sides fit inside the box.
- Images already smaller than or equal to the limits keep their original pixel dimensions (Nuflow never upscales small illustrations).
- Uncheck **Resize oversized images** to re-encode images at their original resolution.
- **Allowed range:**
  - **Max width:** `240–4,320 px` (default `800 px`)
  - **Max height:** `320–7,680 px` (default `1,280 px`)
- If an entered number falls outside these bounds or is invalid, an inline warning appears and **Preview** / **Convert, validate & save** stay disabled (with a hover tooltip explaining why) until corrected.
- Click **Use default** next to the inputs to restore your saved defaults (set in **Settings**).

---

## 7. Standard & Image Optimizations (Left Column)

### Remove duplicate images *(optional, off by default)*
Compares the **post-conversion** bytes of all images in the archive. When two paths produce identical bytes, Nuflow keeps the primary copy, rewrites all HTML/XHTML/CSS/OPF/SVG/NCX references across relative paths, and removes the duplicate image and its OPF manifest entry.

### Remove unreferenced images *(optional, off by default)*
Scans OPF, HTML/XHTML, CSS, NCX, and SVG files for references and deletes orphaned OPF-declared images. It operates **conservatively**:
- Only declared OPF image items proven unreferenced by any HTML/XHTML, CSS, SVG, or NCX file are pruned (and non-HTML/script/ambiguous assets disable pruning automatically).
- EPUB3 `properties="cover-image"` items, `nav` items, EPUB2 `<meta name="cover">` targets, `<guide><reference type="cover">` targets, and cover-named assets are always protected.
- If a book contains `<script>` logic or ambiguous unresolvable URIs, Nuflow skips deletion rather than risking a broken page.

### Convert images to 4-level E-Ink grayscale *(0, 85, 170, 255 — optional, off by default)*
Quantizes luminance into 4 crisp grayscale tones (`0`, `85`, `170`, `255`) while keeping alpha transparency intact.
- **Tip:** Pair with **PNG** or **Lossless WebP** to keep the exact 4 tonal levels; lossy WebP and JPEG may introduce intermediate shades during compression.

### Remove embedded fonts *(ON by default)*
Many EPUBs bundle megabytes of `.ttf` / `.otf` / `.woff` / `.woff2` fonts that override your e-reader's own typography settings. When enabled, Nuflow:
1. Deletes embedded font files (`.ttf`, `.otf`, `.woff`, `.woff2`, `.eot`, `.ttc`, `.dfont`).
2. Removes those items from the OPF `<manifest>` and strips font-only entries from `META-INF/encryption.xml` (removing `encryption.xml` entirely if no other encrypted entries remain).
3. Removes `@font-face` blocks and stripped font family names from stylesheets and inline `<style>` / `style="..."` attributes while preserving generic CSS font families (`serif`, `sans-serif`, `monospace`, etc.).

> Tip: Uncheck this option per batch if you are optimizing a book with essential custom icon fonts, phonetics, or decorative scripts.

### Automatic OS junk & `<img>` `alt` cleanup
During every conversion, Nuflow automatically removes OS-generated junk entries from the EPUB archive (`__MACOSX/`, `.DS_Store`, AppleDouble `._*` files, `Thumbs.db`, and `desktop.ini`, matched case-insensitively) plus any stray OPF manifest items pointing to them before decoding images. It also scans all `.html`, `.xhtml`, and `.htm` files and removes only empty or filename-like `alt="..."` attributes from `<img>` tags (like `alt="cover.png"`); meaningful alt text is preserved for accessibility unless you enable the **Strip all image alt text** checkbox. Animated GIF/WebP, multi-page TIFF, and CMYK images are preserved unchanged with a log warning instead of being flattened. Batches can be cancelled with the **Cancel** button while processing. It keeps `src`, `style`, `class`, `id`, `data-*`, comments, and scripts intact.

---

## 8. Experimental Features (Right Column)

All experimental options start **OFF by default** so your text, layout, and chapter structure remain untouched unless you opt in.

### Drop fixed, flex, and grid layout CSS that breaks e-reader reflow
Useful for poorly converted fixed-layout or web-scraped EPUBs that clip text or overlap elements on e-readers:
- Strips `position: fixed`, `position: absolute`, and `position: sticky` declarations along with offset/stacking properties (`top`, `right`, `bottom`, `left`, `inset`, `z-index`).
- Strips `display: flex` / `display: grid` (including `-webkit-flex` / `-ms-flexbox` / `inline-flex` / `inline-grid`) and related flex/grid/gap properties.
- Removes fixed-pixel `<meta name="viewport">` tags and changes OPF `<meta property="rendition:layout">pre-paginated</meta>` to `reflowable`.
- Preserves body typography (`line-height`, `margin`, `padding`, `text-indent`, colors) and leaves chapters and navigation (`nav` / `ncx`) untouched.

### Remove unused CSS rules & stylesheets
Conservatively cleans dead CSS from static EPUBs (skipped automatically if any `.js` file or `<script>` tag is present):
- Removes unreferenced `.css` files (respecting `<link rel="...stylesheet...">`, `<?xml-stylesheet?>`, and `@import` chains) and removes their OPF manifest items. Skips stylesheet file deletion if any unresolvable stylesheet link exists.
- Prunes demonstrably unused `.class` and `#id` rules across `.css` files and inline HTML/SVG `<style>` blocks (UTF-8-safe), preserving `@font-face`, `@page`, `@keyframes`, `*`, `html`, `body`, `:root`, bare element rules (`p`, `h1`, etc.), `[class]`/`[id]` attribute selectors, CSS escapes, and `:not()`/`:is()`/`:where()`/`:has()`.

### Repair unclosed HTML entities and legacy OCR markup
Safely closes unclosed legacy named HTML entities (`&nbsp`, `&amp`, `&lt`, `&gt`, `&quot`, `&apos` without trailing `;`) inside text nodes while leaving tags, attributes, comments, `<script>`, `<style>`, and `<pre>` blocks untouched.

### Clean invisible characters, extra spacing, and legacy ligatures
When enabled, you can toggle any combination of 5 text cleanup categories (content inside `<pre>`, `<code>`, `<script>`, and `<style>` blocks is preserved):
1. **Zero-width & BOM characters:** strips `U+200B` (ZWSP), `U+200C` (ZWNJ), `U+200D` (ZWJ), `U+2060` (WORD JOINER), and `U+FEFF` (BOM).
2. **Soft hyphens (`U+00AD`):** removes invisible discretionary hyphenation artifacts from PDF/OCR imports.
3. **Legacy ligatures:** expands compatibility ligature characters (`ﬁ`, `ﬂ`, `ﬀ`, `ﬃ`, `ﬄ`, `ﬅ`/`ﬆ`) into standard ASCII letter pairs (`fi`, `fl`, `ff`, `ffi`, `ffl`, `st`) so e-reader search and custom fonts work cleanly.
4. **Repeated spaces and tabs:** collapses runs of spaces/tabs inside text nodes into a single space.
5. **Non-breaking spaces (`U+00A0`):** converts excessive non-breaking spaces into regular spaces.

---

## 9. Preview vs. Convert & Reading the Log

- **Preview savings & issues (dry run)**
  - Requires at least one queued EPUB and valid dimensions (does **not** require an output folder).
  - Runs the full optimization pipeline into temporary storage and logs a compact filename-only summary (`✓ book.epub:` **`10.08→2.59 MB (+74.3%)`** `· 23 images (WebP), 19 resized, 23 img alt removed`) showing only non-zero cleanup counts, plus an indented details line when experimental text repairs/cleanups find items.
  - Concludes with a localized final batch efficiency summary: `<success> out of <total> successfully converted - ` **`Saved <saved MB> (<% saved>)`** (e.g., `2 out of 2 successfully converted - Saved 12.63 MB (71.8%)`), or **`Larger by <mb> MB (+<pct>%)`** if an output grew larger than the source.
  - Nothing is written to your output folder during Preview.
- **Convert, validate & save**
  - Enabled once an output folder is selected.
  - Saves `<filename>_<format>.epub` (e.g., `MyBook_webp.epub`) into the chosen folder **only after** `validate()` passes, logging the same compact filename-only summary and concluding with the final batch efficiency summary.
  - If the target output file already exists in the output folder (or resolves to the input file path), Nuflow refuses to overwrite it and logs an error for that book while continuing the rest of the batch; if multiple queued files from different folders share the same output filename, Nuflow also logs an upfront amber **`⚠`** warning line.
- **Copying from the console:** Drag-select text with the mouse (or use the context menu / press `Cmd+A` then `Cmd+C`) directly inside the console output area.

---

## 10. Settings, Appearance, Languages & Persistent Defaults

Open **Settings** from the **Settings** button in the top-right corner of the main window or via the macOS application menu (**Nuflow - EPUB Optimizer → Settings…**), or open **About** to view the app version and MIT license note, a short description, Lucide Icons license attribution, clickable author and companion-app (Nufolio · Nuframe) links, a GitHub star request (financial support is never expected — a star helps more people discover Nuflow; the **Star Nuflow on GitHub** button opens the repository), and the red heart signature across all 44 languages. The Settings dialog is resizable on desktop and scrollable on small viewports in the web preview. You can also test themes, all 44 UI languages, optimization options, zoom scaling, inline dimension validation, and all 22 E-Ink hardware resolution presets live in the repository's interactive `.preview/` web workbench.

### E-Ink Appearance & Themes
Nuflow features a dedicated monochrome E-Ink aesthetic with crisp 1px borders, zero rounding, and high contrast. You can choose between two themes in the **Appearance & Theme** section:
- **⚪ E-Ink Paper (Light)** *(default)*: Paper white background (`#FFFFFF`) with solid black (`#000000`) typography, borders, and buttons.
- **⚫ E-Ink Inverted (Dark)**: Deep black background (`#000000`) with pure white (`#FFFFFF`) typography, borders, and buttons.
Clicking either theme applies an **immediate live preview** to the application. Click **Save as default** to remember your chosen theme across launches.

### Default Image Dimensions
- Enter custom default **Max width** (`240–4,320 px`) and **Max height** (`320–7,680 px`), or pick from 22 concise E-Ink reader presets (with redundant `"CrossPoint ESP32 · "` prefixes removed).
- Click **Save as default** to persist the dimensions for future app launches and immediately update the main window inputs.
- Click **Reset defaults** to restore `800 × 1280 px`, the Light theme, and the default format suffix and restore automatic OS language detection (a language explicitly picked in Settings is saved as an override; Reset clears it).

### Language Support (44 Languages)
- On first launch, Nuflow checks your OS language (`AppleLanguages` / `AppleLocale` on macOS, `GetUserPreferredUILanguages` / `GetUserDefaultLocaleName` on Windows, or `LC_ALL` / `LC_MESSAGES` / `LANG` on POSIX), falling back to **English** if unsupported.
- In **Settings**, open the **App language** dropdown (showing painted 18×12 flags and native language names) to switch both the GUI and macOS native menu immediately. Click **Save as default** to remember your choice across launches.
- Supported languages:
  - **Western & Northern Europe:** English, Español, Français, Português, Deutsch, Nederlands, Italiano, Svenska, Suomi, Norsk, Dansk, Íslenska, Català, Euskara, Galego, Cymraeg, Gaeilge, Malti
  - **Central, Eastern & Southeastern Europe:** Polski, Čeština, Slovenčina, Slovenščina, Hrvatski, Magyar, Română, Lietuvių, Latviešu, Eesti, Shqip, Українська, Български, Српски, Русский, Беларуская, Македонски, Ελληνικά
  - **Caucasus, Asia & Africa:** Türkçe, Հայերեն, ქართული, Tiếng Việt, Bahasa Indonesia, Bahasa Melayu, Filipino, Kiswahili

### Where Preferences Are Saved
- **macOS:** `~/Library/Application Support/io.github.rustednewfie.nuflow-epub-optimizer/settings.cfg`
- **Windows:** `%APPDATA%\io.github.rustednewfie.nuflow-epub-optimizer\settings.cfg` (fallback: `%LOCALAPPDATA%` or `%USERPROFILE%\AppData\Roaming\io.github.rustednewfie.nuflow-epub-optimizer\settings.cfg`)
- **Linux:** `$XDG_CONFIG_HOME/nuflow-epub-optimizer/settings.cfg` (fallback: `~/.config/nuflow-epub-optimizer/settings.cfg`)

Settings file (updated atomically via a temporary file so existing settings remain intact if a write fails) stores:
- `default_width=<number>` (default `800`)
- `default_height=<number>` (default `1280`)
- `language=<code_or_auto>` (default `auto`)
- `theme=light` or `theme=dark` (default `light`)
- `append_format_suffix=true` or `false` (default `true`)

---

## 11. Built-In Validation & External Testing

Before saving any output file, Nuflow runs `pipeline::validate()`:
- Verifies ZIP structure (`mimetype` exists as the first **uncompressed** member containing `application/epub+zip`, plus valid `META-INF/container.xml` pointing to the OPF).
- Verifies **UTF-8** validity and **XML/XHTML well-formedness** across `.opf`, `.ncx`, `.xhtml`, `.svg`, `.smil`, `.xml`, and legacy `.html`/`.htm` (tolerating HTML void tags like `<br>`, `<img>`, `<meta>`).
- Verifies OPF `<manifest>` ID uniqueness, a non-empty `<spine>`, valid `<itemref idref="...">` and `toc` references, valid `<meta name="cover">` and `<guide><reference>` targets, and matching image `media-type` values.
- Stream-decompresses **every** entry (images and other binaries included) verifying decompressed length and CRC-32, and checks image header/trailer sanity, so corrupt or truncated preserved images fail validation instead of being copied through.
- Scans HTML/XHTML, CSS (`url(...)`, `@import`), SVG, and NCX references (ignoring comments, `<script>` bodies, external URLs, and `#fragments`) to ensure no broken internal file links exist.
- Nuflow's automated regression suite (**282 standalone integration tests** across 12 functional test files in `tests/`, including `tests/cli_tests.rs`, `tests/property_tests.rs`, and `tests/corpus_tests.rs`, sharing `tests/common/mod.rs`, plus **9 cross-platform / 10 Linux / 13 macOS inline unit tests** in `src/`, **292 total on Linux, 291 on Windows, 295 on macOS**) also verifies packaging, OS junk scrubbing, Windows backslash/drive-letter/reserved/trailing-dot ZIP traversal guards, CRLF handling, uppercase `CONTENT.OPF`, XML/CSS comment handling (incl. commented `<style>`, comment before `:` in `font-family`, trailing `!important` comments, and OPF comments), nested/scoped OPF `<metadata>` & `<manifest>`/`<guide>` boundaries, self-closing `<manifest/>` expansion, malformed OPF XML reporting, and archive entry-name caps, UTF-8-safe XML declaration/percent-decoding, BOM vs. XML encoding mismatch and odd-length UTF-16 rejection, unused CSS pruning (incl. whitespace-less `@import`, `.xml` `<?xml-stylesheet?>`, nesting depth cap, non-UTF-8 fail-closed & `@import` cycles), `imagesrcset` rewriting & `container.xml` primary rootfile selection, hyphenated `data-*` attribute boundary safety, quote-aware `remove_opf_items()` & strict UTF-8 rejection, font stripping (preserving generic/kept families), layout cleanup, image conversion (incl. libwebp-aligned `16,383 × 16,383` bounded decoding, WebP encode/NaN quality bounds, `ensure_image_format_matches_extension`, `TargetExists`, `convert_entries_cancellable`, structured RIFF/PNG/JPEG/TIFF trait scanning with extended SOF preservation, empty trailing TIFF IFD handling, and IFD cycle guard, chunked pool sizing & in-worker spooling to the system temp directory, accurate spooled aggregate RAM tracking, and EXIF orientation for JPEG/PNG/WebP/TIFF), BMP `bfSize` & TIFF IFD offset validation bounds, CSS `image-set()`/`-webkit-image-set()` validation, animated GIF preservation unchanged, APNG `acTL` preservation, fail-closed safety guards, empty unquoted `alt=`, self-closing `<img alt=foo/>`, descriptive caption preservation, backtick fallback & `<script/>`/`<style/>`/`<textarea>`/`<kbd>`/`<samp>`/`<var>`/`<xmp>` handling, URL-safe case-insensitive & underscore-bounded entity repair, UI/settings state (incl. `labelled_by`/slider/queue accessibility, `Space`/`Enter` checkbox toggling, fixed 1:1 GUI scale with `zoom_with_keyboard = false`, `settings_lang_explicit` dirty tracking, atomic save, 64 KiB prefs cap, invalid `language_explicit` warning, amber `⚠` warning tint, `0.0 KB` formatting, `FontFamily::Monospace` bold-range preservation, partial `LogKind::Warning` summaries, unreadable-dir skipping, disconnect/`attach_worker` progress reset & I/O failure preservation) & batch worker execution (incl. FIFO preview cache, key release on failed convert, and intermediate progress filenames), headless CLI `optimize` execution (incl. aliases, `--flag=value` options, `App::queue_cli_files`, `--` separator, `--no-suffix`, `--lossless` WebP, and partial/missing-dir failure exit codes) without the GUI feature, `ErrorCode::ALL` invariants & `MissingContainer` handling, cross-platform settings paths, 44-language parity + console/scan helpers + Win32/Unix non-deadlocking locale subprocess handling, O(1) Unicode NFC/NFD/case-folding `collision_key` and `strip_css_comments` idempotence properties (incl. Greek/Cyrillic), asset & CI/workflow hygiene (13 Lucide icons, `assets/icon.ico`, `nuflow.iss`, `build.rs`, Linux `.desktop` & pinned `appimagetool` `1.9.1` SHA-256, `macos-15`, `cargo-audit`, macOS/Windows `fmt`+`clippy`, pinned `1.96` nightly/release toolchains, EPUBCheck output export incl. `full_opts` via `examples/epubcheck_export.rs`, job timeouts across CI/nightly/release, SHA-pinned Actions, `rustArchive.ts` covering `examples/`, strict cross-file version sync), and `validate()` across a 132-book Public Domain / CC0 EPUB corpus covering all 44 supported languages (`tests/corpus/`).

> **Important:** Nuflow's built-in validator catches packaging, XML, OPF, and broken-link errors quickly, but it is **not** a substitute for full W3C/IDPF conformance testing. For publishing workflows, double-check final files with **EPUBCheck**, **Sigil**, **Calibre**, and **Apple Books**.

### Command-line use

For scripts and headless machines, the same binary optimizes without the
window: `nuflow-epub-optimizer optimize --output <dir> [--format jpeg|webp|png]
[--quality 1-100] [--lossless] [--no-suffix] <book.epub>...`
(`--help`/`--version` also work; exit codes 0 = all books OK, 1 = some
failed, 2 = usage error). A build made with
`cargo build --no-default-features` omits the GUI entirely. Originals are
never modified and existing outputs are never overwritten, exactly as in
the GUI.

---

## 12. Recommended Presets by Reader

| Target Reader / Goal | Format | Quality | Resize Limits | Font & Experimental Options |
|---|---|---|---|---|
| **Modern E-Ink (Kobo, PocketBook, KOReader)** | WebP | 80 (or Lossless) | `1072 × 1448` or `800 × 1280` | Remove embedded fonts: **ON** |
| **Apple Books / iPad / Tablets** | WebP | 85 | `1600 × 2560` | Remove embedded fonts: **ON** (or OFF for illustrated books) |
| **Classic / Legacy Readers** | JPEG | 80 | `800 × 1280` | Remove embedded fonts: **ON** |
| **Manga / Sharp Black & White Diagrams on E-Ink** | PNG (or Lossless WebP) | Lossless | Reader screen height/width | Grayscale 4-level: **ON**; Remove duplicate images: **ON** |
| **Broken PDF/OCR Conversion Rescue** | WebP | 80 | `800 × 1280` | Remove fonts: **ON**; Drop layout + Repair HTML + Clean invisible chars/ligatures: **ON** |

---

## 13. Troubleshooting & Known Limitations

- **"Output exists or matches original" error:** Delete or move the existing `<name>_<format>.epub` file in your output folder, or pick a fresh output folder. Nuflow intentionally refuses to overwrite existing files.
- **"Convert, validate & save" button is disabled:** Make sure (1) at least one `.epub` file is queued, (2) **Select output folder…** has been set, and (3) width/height fields show no range error when **Resize oversized images** is checked. Hover over the disabled button to see its tooltip.
- **Cancelling a large book:** cancellation takes effect between processing stages; one very large image decode/encode or archive write finishes first. Closing the window does not wait for it.
- **DRM-protected EPUBs:** Encrypted commercial books (Adobe ADEPT, Apple FairPlay, Kindle DRM, etc.) are unsupported and will fail validation/processing.
- **Transparent images turned white:** When converting to **JPEG**, transparent pixels are composited onto white because JPEG does not support alpha transparency. Use **WebP** or **PNG** if you need true transparency.
- **Some older e-readers show missing images with WebP:** Re-run the original `.epub` using **JPEG** or **PNG** output format.
- **Need help or want to report a bug?** Visit [RustedNewfie.github.io](https://RustedNewfie.github.io) or email [RustedNewfie@iCloud.com](mailto:RustedNewfie@iCloud.com).
