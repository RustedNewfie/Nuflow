---
name: nuflow-epub-optimizer-maintainer
description: maintain and extend the rust macos nuflow - epub optimizer project; use for its gui, macos menu, output formats (webp/jpeg/png), automatic img alt cleanup, embedded font removal, reflow css cleanup, epub reference graph, image deduplication, unused resource detection, tests, validation, and documentation.
---
# Nuflow - EPUB Optimizer maintenance

## Read first
Read `README.md`, `USER_GUIDE.md`, `CHANGELOG.md`, `Cargo.toml`, `LICENSE`, `src/lib.rs`, `src/app.rs`, `src/pipeline.rs`, `src/resources.rs`, and `src/css_cleanup.rs` before making changes. The user speaks Polish; UI supports 44 languages and repository documentation is in English. This is a Rust-only macOS desktop project (no web build).

## Product invariants
- Application window/menu display name is **Nuflow - EPUB Optimizer** (`About Nuflow - EPUB Optimizer`, `Hide Nuflow - EPUB Optimizer`, `Quit Nuflow - EPUB Optimizer`), while `[package.metadata.bundle]` and the packaged macOS `.app` bundle name (`CFBundleName` / `CFBundleDisplayName`) are **Nuflow** (`Nuflow.app`); Cargo package/binary slug is `nuflow-epub-optimizer` (`[[bin]] name = "nuflow-epub-optimizer"`). Licensed under the **MIT** license (`LICENSE`).
- UI, macOS menus, prompts, errors, dialogs, and worker logs support 44 languages (`en`, `es`, `fr`, `pt`, `de`, `tr`, `pl`, `cs`, `sv`, `fi`, `nb`, `da`, `sk`, `sl`, `hr`, `it`, `nl`, `hu`, `ro`, `lt`, `lv`, `et`, `is`, `ca`, `eu`, `gl`, `cy`, `ga`, `mt`, `sq`, `vi`, `id`, `ms`, `fil`, `sw`, `uk`, `bg`, `sr`, `ru`, `be`, `mk`, `el`, `hy`, `ka`), each in its own `src/i18n/<lang>.rs` file; defaults to the OS language (`AppleLanguages`/`AppleLocale`/`LC_ALL`/`LANG`) unless saved otherwise in Settings (native names + painted country/region flags).
- About window displays clickable `RustedNewfie.github.io`, clickable `RustedNewfie@iCloud.com`, and `Made with ❤️ by RustedNewfie`.
- Never modify original EPUBs or overwrite existing outputs.
- Preserve EPUB ZIP `mimetype` as first uncompressed member; DEFLATE level 9 for all other entries.
- Supported output formats: **WebP** (default lossy quality 80, optional lossless), **JPEG** (default quality 80, white-composited alpha), **PNG** (lossless RGBA). The format selector sits directly above the output quality slider.
- Standard `<img>` `alt` attribute cleanup (`html_cleanup::strip_img_alt`) runs automatically during conversion (not experimental) on all `.html`, `.xhtml`, and `.htm` files, preserving `src`, `style`, `class`, `id`, and all other attributes.
- **Remove embedded fonts** (`css_cleanup::remove_embedded_fonts`) is enabled **by default** (`true`) and toggleable per batch/book.
- Default max width 800 px and max height 1280 px (customizable & saved persistently via the **Settings…** menu/dialog), proportional resize only when oversized, and strict dimension bounds (**240–4,320 px** width × **320–7,680 px** height) enforced in both the main UI and Settings.
- Preview must execute the real conversion pipeline in temporary storage and report actual output size, saved percentage, and issue counts.
- Experimental features (**Drop layout the reader can't do**, **Repair HTML**, **Clean invisible chars/ligatures**, **Remove duplicate images**, **Remove unused images**, **4-level E-Ink grayscale**) all default **OFF** (`false`) and have no numeric prefixes in labels.
- Preserve all UTF-8 Unicode filenames, directories, and content across all languages and scripts, EPUB2/EPUB3 cover metadata, navigation (`nav`/`ncx`), and relative references.
- Validate structural output via `pipeline::validate` before saving; clearly distinguish from full EPUBCheck validation.

## Current code architecture
- `src/lib.rs`: library crate root (`nuflow_epub_optimizer`) exporting all modules for both the binary entrypoint and standalone `tests/` suites.
- `src/main.rs`: thin `[[bin]]` launcher calling `nuflow_epub_optimizer::app::run()`.
- `src/app.rs`: `egui` GUI shell, 44-language UI wiring, 25 localized hover/disabled tooltips across all controls, 15 theme-tinted **Arcticons** monochrome E-Ink icons (`assets/icons/*.png`), painted 18×12 country/region flag icons, per-file queue controls, worker coordination, Settings & About dialogs (with Arcticons `CC BY-SA 4.0` credit), and bundled `DejaVuSans.ttf` setup.
- `src/i18n/mod.rs` + `src/i18n/<lang>.rs`: 44 separate translation modules (106 `Translations` fields each, including 25 `tooltip_*` strings) and system language auto-detector.
- `src/types.rs`: `OutputFormat` (`Webp`, `Jpeg`, `Png`), `Settings`, `Stats`, `Entry`, dimension bounds (`240–4,320 × 320–7,680`), and persistent default dimension + language store.
- `src/menu.rs`: localized macOS `muda` native application menu (`About`, `Settings…`, `Hide`, `Quit`, `Edit`, `Window`).
- `src/imaging.rs`: WebP/JPEG/PNG encoding (JPEG alpha-over-white compositing), proportional resizing, and 4-level E-Ink grayscale quantization.
- `src/html_cleanup.rs`: automatic `strip_img_alt` scanner on `.html`/`.xhtml`/`.htm` files and experimental text-node cleanup (`transform_html`) with depth-tracked `<pre>`/`<script>`/`<style>` protection and `OnceLock` regex caching.
- `src/css_cleanup.rs`: embedded font removal (removes font files, OPF items via `resources::remove_opf_items`, `META-INF/encryption.xml` font entries, `@font-face` blocks, and removed `font-family` overrides) and reflow-breaking CSS layout cleanup (`fixed`/`absolute`/`sticky`, `flex`/`grid`, and attribute-order-independent fixed `<meta name="viewport">` removal while preserving body typography & TOC), plus `OnceLock` regex caching and shared `is_css_file`.
- `src/resources.rs`: percent-encoded UTF-8 URI resolution, relative URI rewriting across HTML/SVG/CSS (including `@import` and quoted/unquoted `url(...)`), duplicate image detection, EPUB3 `cover-image` + EPUB2 `<meta name="cover">` + `<guide>` cover protection (preferring cover/toc IDs during duplicate reconciliation), shared `remove_opf_items`, OPF `reconcile_manifest`, and `OnceLock` regex caching.
- `src/pipeline.rs`: ZIP processing (`process`) and Sigil-inspired validator (`validate`: UTF-8 & XML/XHTML well-formedness, `OpfValidationState` ID/`<spine>`/`toc`/`cover`/`<guide>` checks, and post-rewrite internal link/CSS/NCX target existence).
- `tests/*.rs`: 8 standalone per-module Cargo integration test suites (`app_tests.rs` 5, `css_cleanup_tests.rs` 3, `html_cleanup_tests.rs` 9, `i18n_tests.rs` 2, `imaging_tests.rs` 4, `pipeline_tests.rs` 9, `resources_tests.rs` 11, `types_tests.rs` 2; 45 tests total).

## Known gaps: prioritize correctness
- Resource, CSS, and HTML parsers use targeted scanners/regexes rather than full DOM/CSSOM AST parsers; malformed XML or script-generated dynamic asset paths can still edge-case.
- Fail closed on uncertain references in `resources::optimize`: preserve uncertain images rather than risking broken book content.
- `CipherReference` URIs in `META-INF/encryption.xml` are resolved relative to both container root (OCF spec) and `META-INF/` fallback.
- Deduplication compares post-conversion encoded image bytes, not perceptual similarity.

## UT and release workflow
1. Keep all tests in standalone `tests/*_tests.rs` suites (`45` tests total across `html_cleanup_tests.rs`, `css_cleanup_tests.rs`, `resources_tests.rs`, `imaging_tests.rs`, `pipeline_tests.rs`, `types_tests.rs`, `i18n_tests.rs`, and `app_tests.rs`) rather than mixing `#[cfg(test)]` blocks into `src/`.
2. Before publishing on GitHub, run on macOS with a real Rust toolchain:
   `cargo fmt --check && cargo check && cargo test && cargo clippy --all-targets -- -D warnings`
   Never claim compilation or tests succeeded without actually running them.
3. Validate representative converted EPUBs with **EPUBCheck** and inspect them in **Apple Books**, **Sigil**, or **Calibre**.
4. Keep `USER_GUIDE.md`, `CHANGELOG.md`, `README.md` limitations, repository tree, `scripts/build-universal.sh` (`CFBundleShortVersionString`, `CFBundleVersion`, binary/bundle names), and verification status synchronized with `Cargo.toml` changes.
5. Keep `assets/DejaVuSans.ttf`, `assets/FONT-LICENSE.txt`, `assets/icons/*.png`, and `assets/ARCTICONS-LICENSE.txt` in `assets/` when building locally or tagging releases.

## Release changelog summary
- **v0.9.8**:
  - Integrated 15 monochrome **Arcticons** E-Ink icons (`assets/icons/*.png`, `CC BY-SA 4.0` attribution in `assets/ARCTICONS-LICENSE.txt` and About dialog) with Light/Dark theme tinting across the desktop GUI (`src/app.rs`), verified by a new bundled-asset test in `tests/app_tests.rs` (**45 tests total**).
  - Extended `Translations` with **25 localized hover tooltip fields** (`tooltip_*`) and wired `.on_hover_text` / `.on_disabled_hover_text` across all interactive controls, format selectors, Settings controls, and main actions in `src/app.rs`.
  - Updated all field labels, helper notes, Settings/About descriptions, and log wording across all **44 `src/i18n/<lang>.rs` files** to be clear and self-explanatory, and expanded `tests/i18n_tests.rs` to assert all 106 `Translations` fields are non-empty across all 44 languages.
  - Updated `scripts/build-universal.sh` to build three separate compressed `.dmg` files in `dist/` (`Nuflow-0.9.8-universal.dmg`, `Nuflow-0.9.8-apple-silicon.dmg`, `Nuflow-0.9.8-intel.dmg`), each containing signed `Nuflow.app` (`Nuflow` display name) and an `Applications` symlink.
  - Bumped version to `0.9.8` (`CFBundleVersion` `17`, source archive `nuflow-epub-optimizer-v0.9.8-src.zip`) across Rust metadata, macOS build script, docs, and Web UI.
- **v0.9.7**:
  - Fixed unquoted CSS `url(...)` & `@import` rewriting (`resources.rs`), EPUB2 duplicate cover ID preference during OPF reconciliation (`resources.rs`), nested `<pre><code>`/self-closing `<script/>` protection (`html_cleanup.rs`), attribute-order-independent `<meta name="viewport">` removal (`css_cleanup.rs`), and case-insensitive image target collision rejection (`imaging.rs`).
  - Cached compiled regexes across core modules via `std::sync::OnceLock`, reused `css_cleanup::is_css_file`, and refactored OPF validator tracking into `OpfValidationState`.
  - Expanded standalone integration tests from 32 to **44 tests** and bumped version to `0.9.7` (`CFBundleVersion` `16`, source archive `nuflow-epub-optimizer-v0.9.7-src.zip`).
- **v0.9.6**:
  - Added detailed `USER_GUIDE.md` covering installation, queue usage, image formats/bounds, standard & experimental options, 44-language Settings persistence, built-in validation, reader presets, and troubleshooting.
  - Bumped version to `0.9.6` (`CFBundleVersion` `15`, source archive `nuflow-epub-optimizer-v0.9.6-src.zip`).
- **v0.9.5**:
  - Expanded UI and macOS menu localization from 16 to **44 languages**, adding 28 separate `src/i18n/<lang>.rs` translation modules, locale matchers, painted 18×12 flags, and a scrollable Settings dropdown (`nl`, `hu`, `ro`, `lt`, `lv`, `et`, `is`, `ca`, `eu`, `gl`, `cy`, `ga`, `mt`, `sq`, `vi`, `id`, `ms`, `fil`/`tl`, `sw`, `uk`, `bg`, `sr`, `ru`, `be`, `mk`, `el`, `hy`, `ka`).
  - Strengthened `pipeline::validate()` with Sigil-inspired XML/XHTML well-formedness & UTF-8 checks, OPF manifest ID/`<spine>`/`toc`/`cover`/`<guide>` cross-checks, and post-rewrite broken-link/CSS/NCX target checks (32 tests total).
  - Separated all 32 tests out of `src/*.rs` into 8 standalone `tests/*_tests.rs` files backed by `src/lib.rs` and `src/app.rs` (with `src/main.rs` as a thin binary launcher).
  - Added MIT `LICENSE` file and `license = "MIT"` in `Cargo.toml`; bumped version to `0.9.5` (`CFBundleVersion` `14`).
- **v0.9.4**:
  - Added full 16-language UI and macOS menu localization (`English`, `Español`, `Français`, `Português`, `Deutsch`, `Türkçe`, `Polski`, `Čeština`, `Svenska`, `Suomi`, `Norsk`, `Dansk`, `Slovenčina`, `Slovenščina`, `Hrvatski`, `Italiano`), each in a dedicated `src/i18n/<lang>.rs` file, with automatic system language detection and a persistent **Settings** language selector showing country flags and native names.
  - Added strict resize dimension validation (**240–4,320 px** width × **320–7,680 px** height) with clear inline restriction prompts in both the main GUI and Settings, plus persistent **Settings…** menu/dialog support to save new default dimensions and language across launches (covered by new tests, bringing suite to 29 tests), and added `CHANGELOG.md`.
  - Fixed `css_cleanup::apply_to_html_style_blocks_and_attrs` inline `style` regex so nested quotes like `style="font-family: 'BookFont';"` and `style='font-family: "BookFont", monospace;'` are parsed accurately (while avoiding `data-style="..."` false matches), resolving the `remove_embedded_fonts_strips_files_opf_encryption_and_font_face` test failure.
  - Fixed `css_cleanup::strip_unsupported_layout_css` UTF-8 char-boundary panic when CSS comments/selectors contain multi-byte non-ASCII characters (all scripts/languages), updated GUI wording to reflect all Unicode scripts, and expanded multi-script UTF-8 tests (Cyrillic, Japanese, Arabic, Greek, Polish).
  - Fixed `cargo clippy --all-targets -- -D warnings` issues: changed `resources::reconcile_manifest` parameter to `&mut [Entry]` (`clippy::ptr_arg`) and removed redundant `.into()` on `egui::FontData::from_static(...)` in `src/main.rs` (`clippy::useless_conversion`).
  - Applied `rustfmt` formatting across all Rust source modules (`src/css_cleanup.rs`, `src/html_cleanup.rs`, `src/imaging.rs`, `src/main.rs`, `src/menu.rs`, `src/pipeline.rs`, `src/resources.rs`) so `cargo fmt --check` passes cleanly.
  - Bumped release version to `0.9.4` (`CFBundleVersion` `13`).
- **v0.9.3**:
  - Fixed `egui 0.29` compile error in `src/main.rs` (`egui::SmallButton::new("×")` → `egui::Button::new("×").small()`) and verified all remaining `egui` 0.29 APIs (`Margin::symmetric`, `FontData::from_static`, `ViewportBuilder`, `run_native`, `SelectableValue`, `Slider`).
  - Removed unused `html-escape` dependency warning from `Cargo.toml` so `cargo clippy --all-targets -- -D warnings` stays clean.
  - Bundled `assets/DejaVuSans.ttf` directly inside `assets/` and the downloadable source ZIP so no manual copying is needed.
  - Bumped release version to `0.9.3` (`CFBundleVersion` `12`).
- **v0.9.2**:
  - Bumped release version to `0.9.2` (`CFBundleVersion` `11`) and added synchronized `scripts/build-universal.sh` Universal macOS `.app` bundling script (`arm64` + `x86_64`, `nuflow-epub-optimizer` binary, `Nuflow - EPUB Optimizer.app` bundle).
  - Fixed `Cargo.toml` binary slug (`nuflow-epub-optimizer`) and test UTF-8 string conversions (`Vec::from(r#...#)` / `.as_bytes()`) so `cargo check`/`cargo test`/`cargo clippy` pass cleanly.
- **v0.9.1**:
  - Rebranded application name across all occurrences (Cargo package `nuflow-epub-optimizer`, binary/bundle metadata, macOS native menu, GUI/About windows, `README.md`, `SKILL.md`, and source archive `nuflow-epub-optimizer-v0.9.1-src.zip`) to **Nuflow - EPUB Optimizer**.
  - Updated `README.md` and `SKILL.md` for GitHub release packaging.
- **v0.9.0**:
  - Modularized codebase from monolithic `main.rs` into `types.rs`, `menu.rs`, `imaging.rs`, `html_cleanup.rs`, `css_cleanup.rs`, `resources.rs`, and `pipeline.rs`, and removed redundant OPF MIME/item duplication.
  - Added macOS native menu (`muda`) and About dialog (`RustedNewfie.github.io`, `RustedNewfie@iCloud.com`, `Made with ❤️ by RustedNewfie`).
  - Added automatic standard `<img>` `alt` removal (`html_cleanup::strip_img_alt`) across `.html`/`.xhtml`/`.htm`.
  - Added selectable output format (**WebP**, **JPEG**, **PNG**) above the quality slider across encoding, OPF `media-type`, deduplication, manifest reconciliation, and validator checks.
  - Added **Remove embedded fonts** (enabled by default, toggleable per batch/book) and **Drop layout the reader can't do** (Experimental, disabled by default).
  - Expanded test suite to 24 unit and end-to-end tests; compile/test status remains **unverified** in container without `cargo` — verify on macOS before publishing.
