# Changelog

All notable changes to **Nuflow - EPUB Optimizer** are documented in this file.

## [0.9.8] - 2026-12-16

### Added
- **Arcticons E-Ink monochrome GUI icons (`assets/icons/` & `app.rs`):** bundled 15 crisp 64×64 white-on-transparent PNG icons from **Arcticons** (`CC BY-SA 4.0`, attribution in `assets/ARCTICONS-LICENSE.txt` and About dialog) with theme-adaptive Light/Dark tinting across header, toolbar buttons, queued book items, format/resize/font/layout/cleanup rows, and Settings headings.
- **25 localized hover tooltips across all controls (`i18n` & `app.rs`):** added `tooltip_*` fields to `Translations` and wired `.on_hover_text` / `.on_disabled_hover_text` across queue actions, output formats (`WebP`, `JPEG`, `PNG`), Lossless WebP, quality slider, resize toggles/bounds, **Use default**, embedded font removal, every experimental cleanup toggle, output folder selection, **Preview**, **Convert**, and Settings language/persistence buttons.

### Changed
- **Self-explanatory UI, dialogs, and log wording across all 44 languages:** refined field labels, helper notes, Settings/About descriptions, and preview/conversion log wording across all 44 `src/i18n/<lang>.rs` modules for clarity without reading external docs.
- **Expanded i18n & asset tests (`tests/i18n_tests.rs`, `tests/app_tests.rs`):** verified all 106 `Translations` fields across all 44 languages and verified all 15 bundled Arcticons 64×64 PNG icons + `CC BY-SA 4.0` license (**45 tests total**).
- **3-variant macOS `.dmg` packaging (`scripts/build-universal.sh`):** updated the build script to produce three compressed `.dmg` disk images in `dist/` (`Nuflow-0.9.8-universal.dmg`, `Nuflow-0.9.8-apple-silicon.dmg`, and `Nuflow-0.9.8-intel.dmg`), each bundling signed `Nuflow.app` (`CFBundleName` / `CFBundleDisplayName` = `Nuflow`) and an `Applications` shortcut.
- Bumped version to `0.9.8` (`CFBundleVersion` `17` in `scripts/build-universal.sh`, source archive `nuflow-epub-optimizer-v0.9.8-src.zip`) and updated `README.md`, `USER_GUIDE.md`, `SKILL.md`, and Web Source Explorer.

---

## [0.9.7] - 2026-12-16

### Fixed
- **Unquoted CSS `url(...)` and `@import` rewriting (`resources.rs`):** aligned `resources::rewrite` with `pipeline::validate` so unquoted CSS `url(...)` paths and `@import "..."` references are rewritten cleanly on image conversion and deduplication.
- **EPUB2 duplicate cover ID retention (`resources.rs`):** updated OPF manifest duplicate-`href` reconciliation to prioritize retaining `<item>` IDs referenced by `<meta name="cover" content="...">` or `<spine toc="...">`.
- **Nested protected tag depth (`html_cleanup.rs`):** replaced the boolean `protected` state in `transform_html` with depth tracking (`protected_depth`) that ignores self-closing `<script .../>` tags and keeps outer `<pre>` protection active when an inner `<code>...</code>` closes.
- **Order-independent fixed viewport removal (`css_cleanup.rs`):** fixed `<meta name="viewport" content="width=...">` stripping so attribute order (`content` before `name`, etc.) no longer bypasses reflow cleanup.
- **Case-insensitive image target collision check (`imaging.rs`):** prevents silent overwrites on macOS case-insensitive APFS filesystems when converting two distinct images to colliding lowercase targets, while preserving case-only extension normalization (`.JPG` → `.jpg`).

### Changed
- **Performance & architecture:** cached compiled regexes across `html_cleanup.rs`, `css_cleanup.rs`, `resources.rs`, and `pipeline.rs` using `std::sync::OnceLock`; shared `css_cleanup::is_css_file` with `pipeline.rs`; and grouped OPF validation tracking into `OpfValidationState`.
- **Expanded standalone test suite (32 → 44 tests):** added 12 new tests covering oversized proportional resizing, APFS target collisions, nested `<pre><code>`/self-closing `<script/>` protection, per-category experimental toggles, reversed-attribute viewport cleanup, unquoted CSS `url()`/`@import`/`srcset`/SVG `xlink:href` rewrites, duplicate EPUB2 cover ID preservation, bad `mimetype`/container/traversal/`<guide>` rejections, non-recursive folder drops, and invalid Settings rejection.
- Bumped version to `0.9.7` (`CFBundleVersion` `16` in `scripts/build-universal.sh`, source archive `nuflow-epub-optimizer-v0.9.7-src.zip`).

---

## [0.9.6] - 2026-12-16

### Added
- **Detailed User Guide (`USER_GUIDE.md`):** added complete end-user documentation covering installation, queue management, output format trade-offs (WebP/JPEG/PNG), dimension limits, standard and experimental cleanup options, dry-run previews, 44-language Settings persistence, built-in validation vs. EPUBCheck, reader presets, and troubleshooting.

### Changed
- Bumped version to `0.9.6` (`CFBundleVersion` `15` in `scripts/build-universal.sh`, source archive `nuflow-epub-optimizer-v0.9.6-src.zip`).

---

## [0.9.5] - 2026-12-16

### Added
- **28 additional UI & macOS menu languages (44 languages total):** added standalone translation files (`src/i18n/<lang>.rs`), system locale matching, and painted 18×12 vector flags for **Dutch** (`nl`), **Hungarian** (`hu`), **Romanian** (`ro`), **Lithuanian** (`lt`), **Latvian** (`lv`), **Estonian** (`et`), **Icelandic** (`is`), **Catalan** (`ca`), **Basque** (`eu`), **Galician** (`gl`), **Welsh** (`cy`), **Irish** (`ga`), **Maltese** (`mt`), **Albanian** (`sq`), **Vietnamese** (`vi`), **Indonesian** (`id`), **Malay** (`ms`), **Filipino / Tagalog** (`fil` / `tl`), **Swahili** (`sw`), **Ukrainian** (`uk`), **Bulgarian** (`bg`), **Serbian** (`sr`), **Russian** (`ru`), **Belarusian** (`be`), **Macedonian** (`mk`), **Greek** (`el`), **Armenian** (`hy`), and **Georgian** (`ka`).
- **Scrollable language selector:** widened and added scrollable height (`260 px`) to the Settings language dropdown for smooth navigation across all 44 native language names and flags.
- **Sigil-inspired EPUB validation (`pipeline::validate`):**
  - **XML / XHTML well-formedness & UTF-8 pass:** validates UTF-8 encoding and balanced tag/root structure (`quick_xml`) across `META-INF/container.xml`, `.opf`, `.ncx`, `.xhtml`, `.svg`, `.smil`, and `.xml`, plus void-tag-tolerant checking for legacy `.html`/`.htm`.
  - **OPF cross-reference integrity:** enforces unique manifest `<item id="...">` values, a non-empty `<spine>` whose `<itemref idref="...">` values all resolve, and valid manifest/file targets for `<spine toc="...">`, `<meta name="cover" content="...">`, and `<guide><reference href="...">`.
  - **Post-optimization broken-link & asset verification:** scans `<img src>`, `<link href>`, `<a href>`, `<script src>`, `<video poster>`, `<source src>`, `<object data>`, `srcset`, inline/stylesheet CSS `url(...)` and `@import`, SVG `<image>`/`<use>`, and NCX `<content src>` (while skipping comments, `<script>` bodies, and external/`#anchor` URIs) to ensure every internal target file exists in the output ZIP.
  - **Tests:** added 3 validation tests in `tests/pipeline_tests.rs` (bringing the suite to **32 tests** across 8 standalone test files).
- **MIT License:** added `LICENSE` at the repository root and `license = "MIT"` metadata in `Cargo.toml`.

### Changed
- **Standalone test architecture:** added `[lib]` (`src/lib.rs`), extracted the desktop `App` from `src/main.rs` into `src/app.rs` (leaving `src/main.rs` as a thin binary launcher), and moved all **32 tests** out of inline `#[cfg(test)]` blocks into 8 per-module integration test files under `tests/` (`app_tests.rs`, `css_cleanup_tests.rs`, `html_cleanup_tests.rs`, `i18n_tests.rs`, `imaging_tests.rs`, `pipeline_tests.rs`, `resources_tests.rs`, `types_tests.rs`).
- Bumped version to `0.9.5` (`CFBundleVersion` `14` in `scripts/build-universal.sh`, source archive `nuflow-epub-optimizer-v0.9.5-src.zip`).

---

## [0.9.4] - 2026-12-16

### Added
- **16-language UI & macOS native menu localization:** full translation support across menus, buttons, prompts, Settings/About dialogs, dimension restriction errors, and worker/preview logs in **English**, **Español**, **Français**, **Português**, **Deutsch**, **Türkçe**, **Polski**, **Čeština**, **Svenska**, **Suomi**, **Norsk**, **Dansk**, **Slovenčina**, **Slovenščina**, **Hrvatski**, and **Italiano**, with each language stored in its own `src/i18n/<lang>.rs` file.
- **System language auto-detection:** detects macOS (`AppleLanguages` / `AppleLocale`) and POSIX (`LC_ALL` / `LC_MESSAGES` / `LANG`) locale preferences on launch when no saved language override exists, falling back to English.
- **Settings dialog & persistent preferences (`Settings…`):** added a macOS menu action and header button opening Settings where users can:
  - Set and save custom default resize limits (`default_width`, `default_height`), or reset to `800 × 1280 px`.
  - Choose and save the app language from a dropdown showing each language's native name prefixed by a crisp painted 18×12 country flag.
- **Strict resize dimension validation:** enforces `240–4,320 px` max width and `320–7,680 px` max height with inline localized restriction prompts in both the main window and Settings.
- **Tests:** expanded the test suite to **29 tests** across 8 modules (`types.rs`, `i18n/mod.rs`, `main.rs`, and expanded multi-script UTF-8 URI/CSS tests in `resources.rs`).
- **Documentation:** added `CHANGELOG.md`.

### Fixed
- **CSS inline font cleanup (`css_cleanup::apply_to_html_style_blocks_and_attrs`):** fixed the `style` attribute parser so nested quotes (e.g., `style="font-family: 'BookFont';"`) are handled properly without false-matching `data-style="..."`.
- **Multi-script CSS layout cleanup (`css_cleanup::strip_unsupported_layout_css`):** eliminated a UTF-8 char-boundary panic when CSS comments or selectors contain multi-byte characters across Polish, Cyrillic, Japanese, Arabic, Greek, and other scripts; updated UI wording to state all Unicode filenames and scripts are preserved.
- **Clippy & formatting:** switched `resources::reconcile_manifest` to `&mut [Entry]`, removed redundant `.into()` on `egui::FontData::from_static(...)` in `src/main.rs`, and formatted all Rust files to pass `cargo fmt --check`.

### Changed
- Bumped version to `0.9.4` (`CFBundleVersion` `13` in `scripts/build-universal.sh`).

---

## [0.9.3] - 2026-12-15

### Added
- Bundled `assets/DejaVuSans.ttf` directly alongside `assets/FONT-LICENSE.txt` inside the repository and source ZIP archive so no manual font copying is required before building.

### Fixed
- **egui 0.29 compatibility:** replaced `egui::SmallButton::new("×")` in `src/main.rs` with `egui::Button::new("×").small()`.
- **Unused dependency cleanup:** removed unused `html-escape` dependency from `Cargo.toml` for a clean `cargo clippy --all-targets -- -D warnings` build.

### Changed
- Bumped version to `0.9.3` (`CFBundleVersion` `12`).

---

## [0.9.2] - 2026-12-15

### Added
- Synchronized `scripts/build-universal.sh` Universal macOS `.app` bundle builder (`aarch64-apple-darwin` + `x86_64-apple-darwin`, `lipo`, `Info.plist`, ad-hoc `codesign`).

### Fixed
- Fixed `Cargo.toml` binary target name (`[[bin]] name = "nuflow-epub-optimizer"`) to comply with Cargo crate naming rules while keeping `"Nuflow - EPUB Optimizer"` as the display/bundle name.
- Replaced non-ASCII raw byte literals (`br#"..."#`) in `src/css_cleanup.rs` tests with UTF-8 string byte slices so tests compile cleanly.

### Changed
- Bumped version to `0.9.2` (`CFBundleVersion` `11`).

---

## [0.9.1] - 2026-12-15

### Changed
- Rebranded the application across all UI labels, Cargo metadata, macOS menu items, `README.md`, `SKILL.md`, and archive packaging to **Nuflow - EPUB Optimizer** (`0.9.1`).

---

## [0.9.0] - 2026-12-14

### Added
- Modularized codebase from monolithic `main.rs` into `types.rs`, `menu.rs`, `imaging.rs`, `html_cleanup.rs`, `css_cleanup.rs`, `resources.rs`, and `pipeline.rs`.
- Native macOS menu bar (`muda`) and About dialog (`RustedNewfie.github.io`, `RustedNewfie@iCloud.com`, `Made with ❤️ by RustedNewfie`).
- Automatic standard `<img>` `alt` attribute cleanup (`html_cleanup::strip_img_alt`) across `.html`, `.xhtml`, and `.htm` files.
- Selectable output image format (**WebP**, **JPEG** with white alpha compositing, **PNG**) above the quality slider.
- **Remove embedded fonts** option (enabled by default) and experimental **Drop layout the reader can't do** (fixed/flex/grid CSS removal, disabled by default).
- Expanded synthetic EPUB and unit test suite to 24 tests.
