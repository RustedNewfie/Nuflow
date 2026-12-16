# Nuflow - EPUB Optimizer

A native macOS desktop GUI written in Rust (`eframe`/`egui`). Batch-convert EPUB images to **WebP**, **JPEG**, or **PNG**, resize oversized illustrations, automatically strip stale `alt` attributes from `<img>` tags, remove bloated embedded fonts, clean reflow-breaking CSS layouts, reconcile OPF manifests, preview resulting sizes, and save optimized copies without modifying originals.

> **v0.9.8 pre-release status:** source modules, bundled Arcticons E-Ink desktop icons, and 45 standalone integration tests are authored in Rust, but verification in a real macOS environment (`cargo fmt --check`, `cargo test`, `cargo clippy`, `eframe` GUI build) has not been executed in this container. Run the verification commands below on macOS before tagging `v0.9.8` on GitHub Releases. See [USER_GUIDE.md](USER_GUIDE.md) for usage instructions and [CHANGELOG.md](CHANGELOG.md) for release notes.

## Features

- **Native macOS integration & Arcticons E-Ink icon set:** `About Nuflow - EPUB Optimizer`, `Settings…`, `Hide Nuflow - EPUB Optimizer`, and `Quit Nuflow - EPUB Optimizer` application menu (`muda`), Settings and About dialogs with clickable links (`RustedNewfie.github.io`, `RustedNewfie@iCloud.com`), and crisp **Arcticons** monochrome E-Ink icons (`assets/icons/`, theme-adaptive Light/Dark tinting) across headers, buttons, queue rows, and options.
- **44-language self-explanatory UI & hover tooltips:** automatically detects the macOS/system language on first launch (`defaults read -g AppleLanguages` / `AppleLocale` / `LC_ALL` / `LANG`, falling back to English), lets you switch and save any of 44 languages in **Settings** from a dropdown displaying native names prefixed with country/region flags (`English`, `Español`, `Français`, `Português`, `Deutsch`, `Türkçe`, `Polski`, `Čeština`, `Svenska`, `Suomi`, `Norsk`, `Dansk`, `Slovenčina`, `Slovenščina`, `Hrvatski`, `Italiano`, `Nederlands`, `Magyar`, `Română`, `Lietuvių`, `Latviešu`, `Eesti`, `Íslenska`, `Català`, `Euskara`, `Galego`, `Cymraeg`, `Gaeilge`, `Malti`, `Shqip`, `Tiếng Việt`, `Bahasa Indonesia`, `Bahasa Melayu`, `Filipino`, `Kiswahili`, `Українська`, `Български`, `Српски`, `Русский`, `Беларуская`, `Македонски`, `Ελληνικά`, `Հայերեն`, `ქართული`), and provides descriptive hover tooltips on every control, dialog option, and disabled button across all 44 `src/i18n/<lang>.rs` files.
- **Batch & drag-and-drop queue:** add `.epub` files or drop folders (non-recursive) with per-item removal; all UTF-8 Unicode filenames and EPUB paths across all languages and scripts are preserved end-to-end (with `DejaVuSans.ttf` bundled for Latin, Extended European/Polish, Greek, Cyrillic, Hebrew, and Arabic UI rendering).
- **Selectable output format** (positioned directly above the quality slider):
  - **WebP**: lossy quality **80 by default** or optional lossless encoding (`image/webp`).
  - **JPEG**: quality **80 by default**, alpha composited over a white background (`image/jpeg`).
  - **PNG**: lossless RGBA encoding (`image/png`).
- **Proportional resizing & persistent Settings defaults:** defaults to **800 px max width** and **1280 px max height** (smaller images are kept untouched), enforces allowed bounds (**240–4,320 px** width, **320–7,680 px** height) with live restriction prompts, and lets you save custom default dimensions and language persistently via **Settings**.
- **Automatic `<img>` `alt` cleanup:** runs standardly on all `.html`, `.xhtml`, and `.htm` files during conversion, stripping `alt` attributes completely while preserving `src`, `style`, `class`, `id`, `data-*`, and EPUB structure.
- **Remove embedded fonts (on by default, toggleable per batch):** removes embedded font files (`.ttf`, `.otf`, `.woff`, `.woff2`, `.eot`, `.ttc`, `.dfont`), cleans OPF manifest items and font-only `META-INF/encryption.xml` entries, and strips `@font-face` blocks and removed font family names from CSS while preserving generic fallbacks (`serif`, `monospace`, etc.).
- **Safe dry-run preview & non-destructive output:** runs the real conversion pipeline in temporary storage to report actual output size, percent saved, image/font/layout/`alt` counts, and experimental text findings; saves `<book>_webp.epub`, `<book>_jpeg.epub`, or `<book>_png.epub` without overwriting existing files.
- **Standard EPUB packaging & Sigil-inspired validation:** writes uncompressed `mimetype` as the first ZIP member, compresses remaining entries with DEFLATE level 9, and validates ZIP container structure/UTF-8, XML/XHTML well-formedness (`quick_xml` balanced-tag & root checks across `.opf`, `.ncx`, `.xhtml`, `.svg`, `.smil`, plus void-tag-aware `.html`/`.htm`), OPF manifest ID uniqueness + `<spine>`/`toc`/`meta name="cover"`/`<guide>` cross-references, image `media-type` values, and post-rewrite internal file references (`src`, `href`, `xlink:href`, `srcset`, CSS `url(...)`/`@import`, NCX `content/@src`).

### Experimental features (off by default)

| Option | What it does |
|---|---|
| Drop fixed, flex, and grid layout CSS that breaks e-reader reflow | Strips `position: fixed/absolute/sticky` (plus `top`/`right`/`bottom`/`left`/`inset`/`z-index`), `display: flex/grid`, flex/grid/gap CSS rules, and fixed-width `<meta name="viewport">`, and switches `rendition:layout` from `pre-paginated` to `reflowable` while leaving chapters, body typography, and TOC (`nav`/`ncx`) untouched. |
| Repair unclosed HTML entities and legacy OCR markup | Repairs unclosed named HTML entities (`&nbsp`, `&amp`, `&lt`, `&gt`, `&quot`, `&apos`) in text nodes only. |
| Clean invisible characters, extra spacing, and legacy ligatures | Independently toggle zero-width/BOM characters, soft hyphens (`U+00AD`), legacy ligatures (`fi`, `fl`, `ff`, `ffi`, `ffl`, `st`), repeated spaces/tabs, and non-breaking spaces (`U+00A0`). |
| Remove duplicate images | Compares post-conversion image bytes, rewrites references via normalized EPUB-relative paths, and removes duplicate files and OPF items. |
| Remove unreferenced images | Performs a conservative reference scan across OPF, HTML/XHTML, CSS, NCX, and SVG; deletes unreferenced images only when paths are resolvable and no dynamic scripts or ambiguous cover references exist. |
| Convert images to 4-level E-Ink grayscale | Quantizes luminance to 4 levels (`0`, `85`, `170`, `255`) while preserving alpha. Pair with **Lossless WebP** or **PNG** to preserve exact levels. |

## Image references and OPF manifest reconciliation

`src/resources.rs` performs path-aware rewriting and cleanup:

1. Resolves resource URIs relative to their source document (`OPS/text/ch.xhtml` + `../images/a.jpg` → `OPS/images/a.jpg`).
2. Decodes percent-encoded UTF-8 filenames (including Polish characters) for archive lookup and re-encodes rewritten URLs cleanly.
3. Preserves URL `#fragments` and `?queries`.
4. Rewrites `href`, `src`, `poster`, `xlink:href`, `data`, `srcset`, CSS `@import`, and both quoted and unquoted CSS `url(...)` references.
5. Protects EPUB3 `cover-image` items, `nav` items, EPUB2 `<meta name="cover" .../>` targets, `<guide><reference type="cover" .../>` files, and cover-named assets.
6. Reconciles OPF `<manifest>` entries after conversion: enforces the selected output format `media-type`, drops duplicate `href`/`id` entries and deleted image items, and inserts missing converted images.

## Requirements and building on macOS

- **macOS** (Apple Silicon or Intel)
- **Xcode Command Line Tools:** `xcode-select --install`
- **Rust toolchain:** [https://rustup.rs](https://rustup.rs)
- **Bundled font & E-Ink icon assets:** `assets/DejaVuSans.ttf` (`assets/FONT-LICENSE.txt`) and monochrome Arcticons PNG icons in `assets/icons/` (`assets/ARCTICONS-LICENSE.txt`) are embedded at compile time via `include_bytes!` in `src/app.rs`.

```sh
git clone https://github.com/RustedNewfie/nuflow-epub-optimizer.git
cd nuflow-epub-optimizer
cargo run --release
```

To build three compressed macOS `.dmg` disk images (each containing signed `Nuflow.app` plus an `Applications` shortcut) in `dist/`:
- `dist/Nuflow-0.9.8-universal.dmg` (`arm64` + `x86_64`)
- `dist/Nuflow-0.9.8-apple-silicon.dmg` (`arm64`)
- `dist/Nuflow-0.9.8-intel.dmg` (`x86_64`)

```sh
chmod +x scripts/build-universal.sh
./scripts/build-universal.sh
```

The script matches `Cargo.toml` (`[[bin]] name = "nuflow-epub-optimizer"`, `[package.metadata.bundle] name = "Nuflow"`, identifier `io.github.rustednewfie.nuflow-epub-optimizer`, version `0.9.8`).

## Unit and regression tests

The codebase includes **45 standalone integration tests** across 8 per-module files in `tests/`:

- `tests/html_cleanup_tests.rs` (9 tests): `<img>` `alt` removal (`alt="cover.png"`, `alt='image.jpg'`, `alt=""`, missing `alt`, `data-alt` preservation, multiple images per XHTML, Polish filenames, comment/script skipping), nested `<pre><code>` / self-closing `<script/>` protection, and per-category experimental toggles.
- `tests/css_cleanup_tests.rs` (3 tests): embedded font file removal + OPF/`META-INF/encryption.xml`/`@font-face`/`font-family` cleanup (including single/double-quoted inline `style`), and `fixed`/`flex`/`grid` CSS cleanup preserving non-ASCII selectors/comments, body typography, and TOC (`nav`/`ncx`), plus attribute-order-independent `<meta name="viewport">` removal.
- `tests/resources_tests.rs` (11 tests): multi-script UTF-8 (Polish, Cyrillic, Japanese, Arabic, Greek) percent-encoded URI resolution/round-trip, directory collisions, quoted/unquoted CSS `url()` & `@import`, `srcset`, SVG `xlink:href`, byte-exact deduplication, EPUB2/EPUB3 cover & guide protection (including duplicate cover ID preference), and OPF manifest reconciliation across WebP, JPEG, and PNG.
- `tests/imaging_tests.rs` (4 tests): WebP/JPEG/PNG encoding magic headers, 4-level E-Ink grayscale quantization, proportional oversized image resizing without upscaling smaller images, and case-insensitive target path collision checks.
- `tests/pipeline_tests.rs` (9 tests): end-to-end synthetic EPUB `process()` + `validate()` across all output formats, zero dangling references after deduplication, font + reflow layout cleanup end-to-end, unquoted CSS `url()`/`srcset`/SVG `xlink:href` + duplicate EPUB2 cover ID preservation, XML/XHTML well-formedness + UTF-8 checks (with legacy HTML void-tag handling), OPF manifest ID / `<spine>` / `toc` / `cover` / `<guide>` cross-checks, container `mimetype` / traversal rejections, and post-rewrite internal link/CSS/NCX target checks.
- `tests/types_tests.rs` (2 tests): resize dimension bounds validation (`240–4,320 px` width × `320–7,680 px` height) and persistent default dimensions + language save/load round-trip with fallback on invalid values.
- `tests/i18n_tests.rs` (2 tests): all 106 translation fields (including all 25 hover tooltips) and dimension-range validation across all 44 language files, plus macOS `AppleLanguages` and POSIX locale parsing.
- `tests/app_tests.rs` (5 tests): bundled `DejaVuSans.ttf` and 15 Arcticons PNG assets + `CC BY-SA 4.0` license verification, Polish path handling, non-recursive folder drop/deduplication, and valid vs. invalid Settings dialog persistence state updates.

Run checks locally on macOS before creating release `v0.9.8`:

```sh
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
```

After verifying builds, inspect representative output EPUBs with **EPUBCheck**, **Apple Books**, **Sigil**, and **Calibre**.

## Safety and known limitations

- Original files are never modified; existing destination paths are never overwritten.
- Animated GIFs retain only their first frame when converted.
- Re-encoding strips embedded image metadata (EXIF/XMP/ICC).
- Converting transparent PNG/WebP images to JPEG composites alpha onto a white background.
- Lossy WebP and JPEG compression may blur exact 4-level E-Ink grayscale steps.
- Some legacy e-readers lack WebP support; choose JPEG or PNG for maximum compatibility.
- DRM-protected EPUBs are unsupported.
- Built-in `validate()` verifies ZIP packaging, UTF-8 text integrity, XML/XHTML well-formedness, OPF manifest IDs/`<spine>`/`toc`/`cover` cross-references, image MIME types, and internal file references; it is **not** a substitute for full W3C/IDPF EPUBCheck conformance validation.

## Repository structure

```text
nuflow-epub-optimizer/
├── Cargo.toml                # Defines [lib] nuflow_epub_optimizer + [[bin]] nuflow-epub-optimizer
├── CHANGELOG.md
├── LICENSE
├── README.md
├── SKILL.md
├── USER_GUIDE.md             # End-user guide covering UI, formats, settings & troubleshooting
├── assets/
│   ├── icons/                # 15 monochrome Arcticons E-Ink PNG icons (64x64)
│   ├── ARCTICONS-LICENSE.txt # Arcticons CC BY-SA 4.0 attribution & notice
│   ├── DejaVuSans.ttf        # Bundled Unicode font
│   └── FONT-LICENSE.txt      # Bitstream Vera / DejaVu license
├── scripts/
│   └── build-universal.sh    # macOS .dmg builder (universal, apple-silicon, intel Nuflow.app DMGs in dist/)
├── src/
│   ├── lib.rs                # Library crate root exposing modules for binary & standalone tests
│   ├── main.rs               # Thin binary launcher delegating to app::run()
│   ├── app.rs                # egui GUI, 44-language UI, painted flags, Settings/About, worker loop
│   ├── types.rs              # OutputFormat, Settings, Stats, bounds validation & prefs persistence
│   ├── menu.rs               # Localized macOS native menu (About/Settings/Hide/Quit)
│   ├── i18n/                 # 44 separate language files + system locale auto-detection
│   │   ├── mod.rs            # Language enum, macOS/POSIX locale detector, Translations
│   │   └── *.rs              # 44 language modules (be, bg, ca, cs, cy, da, de, el, en, es, et, eu, fi, fil, fr, ga, gl, hr, hu, hy, id, is, it, ka, lt, lv, mk, ms, mt, nb, nl, pl, pt, ro, ru, sk, sl, sq, sr, sv, sw, tr, uk, vi)
│   ├── imaging.rs            # WebP/JPEG/PNG encoding, resizing, 4-level E-Ink grayscale
│   ├── html_cleanup.rs       # Standard <img> alt cleanup & experimental text-node cleanup
│   ├── css_cleanup.rs        # Embedded font removal & reflow-breaking layout CSS cleanup
│   ├── resources.rs          # URI rewriting, cover protection, OPF cleanup & reconciliation
│   └── pipeline.rs           # EPUB ZIP processing and Sigil-inspired structural validator
└── tests/
    ├── app_tests.rs          # Bundled font, Polish path queue, and Settings dialog state tests
    ├── css_cleanup_tests.rs  # Font removal and reflow CSS cleanup tests
    ├── html_cleanup_tests.rs # <img> alt stripping and text-node cleanup tests
    ├── i18n_tests.rs         # 44-language schema completeness and locale parser tests
    ├── imaging_tests.rs      # WebP/JPEG/PNG encoding and 4-level grayscale tests
    ├── pipeline_tests.rs     # End-to-end EPUB optimization and structural validator tests
    ├── resources_tests.rs    # Multi-script URI rewrite, deduplication, cover & OPF tests
    └── types_tests.rs        # Dimension bounds and persistent preferences tests
```

## License

**Nuflow - EPUB Optimizer** is licensed under the [MIT License](LICENSE).

The bundled `assets/DejaVuSans.ttf` font is distributed under the permissive Bitstream Vera / DejaVu Fonts license; see [`assets/FONT-LICENSE.txt`](assets/FONT-LICENSE.txt).

Desktop GUI icons in `assets/icons/` are sourced from **Arcticons** (`Arcticons-Team/Arcticons`) under the [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) license; see [`assets/ARCTICONS-LICENSE.txt`](assets/ARCTICONS-LICENSE.txt).

## Author

- Website: [RustedNewfie.github.io](https://RustedNewfie.github.io)
- Contact: [RustedNewfie@iCloud.com](mailto:RustedNewfie@iCloud.com)

Made with ❤️ by RustedNewfie
