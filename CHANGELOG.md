# Changelog

All notable changes to **Nuflow - EPUB Optimizer** are documented in this file.


## [0.13.0] - Unreleased

### Added
- **Headless CLI + `gui` feature (NF2-01, 2026-12-31 audit):** `nuflow-epub-optimizer optimize --output <dir> [--format jpeg|webp|png] [--quality N] [--lossless] [--no-suffix] <book.epub>...` plus `--help`/`--version` (exit 0/1/2) in every build; the egui GUI (`app`/`menu`/`macos_open`, eframe/rfd/muda/objc2) is behind the default `gui` Cargo feature, so `cargo build --no-default-features` builds the core + CLI with no GUI stack. Fuzz crate also builds headless. Full crate split (`nuflow-core`) intentionally not done — the feature gate gives the compile/audit benefit without API churn.
- **Fuzz seed corpora (NF2-04):** checked-in seeds under `fuzz/corpus/<target>/` for all 5 targets plus `fuzz/README.md` (local run + regression-corpus rules); scheduled time-boxed fuzz workflow prepared as `.github/workflows/fuzz.yml` but not yet landed: the GitHub connector cannot push workflow files (403), so it needs a web-UI/`workflows`-scoped push (exact file in the PR description).
- **Homebrew install (recommended on macOS):** `brew install --cask rustednewfie/tap/nuflow` installs the latest published release with no Gatekeeper prompt — the cask removes the macOS quarantine attribute after installation (disclosed in `README.md`/`USER_GUIDE.md` §2: the app is ad-hoc signed and not notarized, so this bypasses Gatekeeper's first-launch check). The DMG download remains available as the alternative, using **System Settings → Privacy & Security → Open Anyway** on first launch.

### Fixed
- **CI repair after workflow landing (2027-01-01):** first run of the landed NF2-10 workflow was red on main — the workflow-shape test still expected 8 `timeout-minutes:` jobs (the cargo-deny job made 9; test updated + asserts the deny job), and the first `cargo deny check` rejected the bundled-font licenses (`OFL-1.1`, `Ubuntu-font-1.0` via `epaint_default_fonts`) and `bzip2-1.0.6` (`libbz2-rs-sys`), now explicitly allowed in `deny.toml`; yanked-crate policy is `warn` (only yanked crate is the known transitive `field-offset` 0.3.7, `bans.skip-tree` cannot exempt advisories) and stale advisory/license allowances were pruned. Also bumped `zbus`/`zbus_macros` 5.19.2 → 5.19.3 in `Cargo.lock` for RUSTSEC-2026-0752 (D-Bus service deadlock, published 2026-12-31); `cargo update -p zbus` also repaired six `windows-sys` lock references (0.61.2/0.101.0 → the 0.52.0 those crates actually require). Pinning CI to Rust 1.96 also surfaced two `clippy::nonminimal_bool` errors hidden behind the failing tests (Linux jobs only; newer stable clippy accepts both) — simplified in `src/app/dialogs.rs` and restructured the attribute-value scan loop in `src/css_cleanup/shared.rs` with identical short-circuit semantics.
- **NF2 waves 2–3 (NF2-05..16):** bounded book-level parallelism for small-book batches with deterministic ordered logs + preview result cache keyed by (path, size, mtime, settings) (NF2-05); window close detaches the worker to a reaper thread instead of joining on the UI thread (NF2-06; single decode/encode/deflate remains non-interruptible, documented); queue cap 10,000 + folder-scan cap, 256 worker events/frame, `VecDeque` log (NF2-07); pipeline transform/write stages extracted (NF2-08; `Entry` tuple→struct deferred as a wide API break, see SKILL.md); `NuflowError::with_source`/`source()` chaining + `Settings::checked()` (NF2-09); stale RUSTSEC-2026-0724 audit ignore removed after review + `deny.toml` cargo-deny policy (NF2-10, CI job in workflow fallback); `/usr/bin/defaults` absolute path with 2 s timeout on macOS startup (NF2-11, release attestation/SBOM in workflow fallback); duplicate detection buckets by length before hashing + `scripts/bench-corpus.sh` (NF2-12); dead `Translations::menu_edit` removed from all 44 languages (97→96 fields, preview locales regenerated) + numeric-parity tests (NF2-13); prefs `version=1`, unknown keys preserved across save, duplicate-key warning, parent-dir fsync on Unix (NF2-14); `SECURITY.md`/`CONTRIBUTING.md` + SKILL.md drift fixes (NF2-15); XML depth cap (NF2-16, wave 1). Workflow-file parts (CI dedupe/toolchain pin/cargo-deny job, fuzz schedule, release attestation/SBOM, auto-merge required-checks note) are prepared as fallback files — the GitHub connector cannot push `.github/workflows/*` (403).
- **Output validation now decompresses binaries (NF2-03/NF2-02/NF2-16):** `pipeline::validate()` stream-decompresses every entry verifying actual length vs the central directory and CRC-32, checks JPEG/PNG/GIF/WebP/BMP/TIFF head/tail sanity (truncated preserved images fail), reads text documents one at a time instead of holding all XML/CSS in a map, caps XML nesting at 512, and always returns a typed `ErrorCode`. Aggregate RAM budgets (NF2-02): spoolable entries and converted image outputs spool once cumulative RAM payload passes 64 MiB, not only per-item above 4 MiB. Image conversion uses rayon work-stealing instead of chunk barriers (NF2-05, deterministic ordered apply kept); `encode_image` rejects lossless+JPEG itself (NF2-09; quality clamping preserved); DEFLATE level 6 for text entries over 1 MiB (NF2-12).
- **CI repair after `18bd048` (2026-12-31):** restored consistent `Cargo.lock`/`package-lock.json` graphs matching the unchanged `Cargo.toml`/`package.json` (the pushed lockfiles dropped required packages such as `proptest`/`quick-xml` 0.43, downgraded `zbus`/`zvariant` below the RUSTSEC-2026-0740/0741 fixes, and pinned preview deps below their `package.json` ranges, failing every `--locked`/`npm ci` job) applied `cargo fmt`, kept the console bold-range as its own `LayoutJob` section under a Monospace base font (`LayoutJob::append` merges same-format sections), and bundled the reader-preset combo style into an enum to satisfy `clippy::too_many_arguments`.
- **Startup language stuck in French:** versions before 0.13 persisted the auto-detected language into `settings.cfg` on every Settings **Save**, so the pre-fix French mis-detection on Polish macOS became a permanent saved override, and **Reset defaults** re-saved the active language instead of restoring auto-detection. Now only an explicitly picked language is persisted (`language=` + `language_explicit=true`); a bare legacy `language=` is treated as auto-detected, so affected installs return to the OS language (Polish/English) on first launch, and Reset restores OS auto-detection as its tooltip promises. Note: a language explicitly picked in an old version is indistinguishable from an auto-persisted one, so it also reverts to auto once — re-pick it in Settings to keep it.
- **Rust audit hardening (`REV-01`–`REV-24`):**
  - **Version/lockfile parity (`REV-01`):** aligned root package version to `0.13.0` in `Cargo.lock` and `package-lock.json` (`""`).
  - **Imaging & concurrency (`REV-02`, `REV-08`, `REV-15`, `REV-21`, `REV-22`):** chunked `convert_entries_spooled` execution by worker pool size with early abort between chunks; prevented empty trailing TIFF IFDs from flagging `multi_page`; added PNG (`eXIf`), WebP (`EXIF`), and TIFF EXIF orientation handling in `decode_image_bounded`; wrapped `execute_job` in `catch_unwind` inside `run_job`; extended JPEG SOF marker detection (`0xC5..=0xC7`, `0xCD..=0xCF`).
  - **CSS/HTML/resources/validator correctness (`REV-03`, `REV-04`, `REV-07`, `REV-09`, `REV-12`, `REV-16`, `REV-22`, `REV-23`):** accepted whitespace-less `@import"..."`/`@import'...'` in `unused.rs` and `validator.rs`; removed OPF items before dropping `.css` entries; switched Pass 1 `<style>` scanning to zero-allocation `for_each_style_block`; guarded unchanged buffer rewrites in `fonts.rs` and `pipeline/mod.rs`; preserved generic/CSS-wide and still-referenced `@font-face` families and skipped CSS comments before `:` in `font-family`; added `imagesrcset` rewriting and `container.xml` primary-rootfile resolution in `resources.rs`; propagated malformed OPF XML errors as `ErrorCode::ValidationFailed` via `validator::check_required_metadata`; rejected Windows reserved/trailing-dot ZIP entry segments in `is_unsafe_zip_entry_path`; refined extension-based `is_meaningless_alt` to skip multi-word captions; protected `<textarea>`, `<kbd>`, `<samp>`, `<var>`, and `<xmp>` in `transform_html`.
  - **GUI, Settings, console, queue & i18n (`REV-05`, `REV-06`, `REV-10`, `REV-13`, `REV-17`, `REV-18`, `REV-19`, `REV-20`, `REV-23`):** tracked `settings_lang_explicit` in `has_unsaved_settings()` and staged language selection until Save (reverting cleanly on Cancel); used `eink_checkbox` for `settings_append_format_suffix`, guarded `Escape` with `!egui::Popup::is_any_open(ctx)`, lowered Settings `.min_height` to `260.0`, and used `self.settings_theme.is_dark()` in the footer; removed redundant `layout_no_wrap` and O(N) `file_keys` rebuild in `queue.rs`; added 8 localized helpers across all 44 languages in `src/i18n/extra.rs` for console chrome and output scan failures; formatted `0` bytes as `"0.0 KB"` / `"0.0→0.0 KB (+0.0%)"`, classified partial batch summaries as `LogKind::Warning`, and preserved `FontFamily::Monospace` for `bold_range`; reported invalid `language_explicit` values in `types.rs`; handled `read_dir` errors explicitly in `pipeline/mod.rs` and `App::add_with_report` (deduplicated via `enqueue_file`); dropped removed OS artifacts from `spool`; consolidated reader preset combo helpers in `theme.rs`.
  - **Platform build & macOS Open With (`REV-11`, `REV-14`):** called `replyToOpenOrPrint:` in `macos_open.rs`; escaped `build.rs` resource paths per `target_env` (`gnu` vs `msvc`) and set `$env:NUFLOW_REQUIRE_WIN_RESOURCES = "1"` in `scripts/build-windows.ps1`.
  - **Deferred / kept unchanged:** `Translations::menu_edit` (public struct API compatibility), macOS `defaults read -g` (`CFPreferencesCopyAppValue` FFI unverified without macOS/rustc toolchain), HTML5 `<script>` raw `<` handling inside `quick_xml`, and `.github/workflows/ci.yml` (already runs fuzz `cargo check` and EPUBCheck 5.4.0 across 4 output modes; preserves the 8 `timeout-minutes:` invariant). Note: `cargo`/`rustc` are unavailable in this container, so Rust compile/test/clippy/fmt/audit/fuzz verification remains pending on a Rust host.

### Changed
- **Closed test coverage gaps (2027-01-01):** added 10 targeted headless tests covering previously untested public APIs and typed error paths across `tests/cli_tests.rs` (+3: `wants_cli` aliases/exit codes `0`/`1`/`2`, `-o`/`jpg`/`PNG`/`--` separator and quality/format errors, `--no-suffix`/`--lossless` WebP and partial batch failure), `tests/imaging_tests.rs` (+2: `ensure_image_format_matches_extension`, `convert_entries_cancellable`, `TargetExists`, and `ImageTraits`), `tests/pipeline_process_tests.rs` (+1: missing/malformed `META-INF/container.xml` returning `ErrorCode::MissingContainer`), `tests/css_cleanup_tests.rs` (+1: `strip_css_comments` strings/escapes/UTF-8/unclosed tails), `tests/types_tests.rs` (+2: `ErrorCode::ALL` uniqueness/`Display`/plain-anyhow handling, `CleanCategories::get_mut`, and `validate_dimensions_localized`), and `tests/property_tests.rs` (+1: `strip_css_comments_idempotent`). Updated `.preview/src/lib/rustArchive.ts` and docs (**273 integration + 5 inline = 278 tests on Linux/Windows, +2 macOS-only**).
- **Test suites reorganized by function (2027-01-01):** removed the 4 unclear wave-named test files (`tests/nf2_wave1_tests.rs`, `tests/nf2_wave2_tests.rs`, `tests/wave2_tests.rs`, `tests/wave3_tests.rs`; 39 tests total) and moved every test verbatim into 2 new self-explanatory headless suites (`tests/cli_tests.rs` and `tests/property_tests.rs`) and the 9 matching functional suites (`app_tests.rs`, `css_cleanup_tests.rs`, `html_cleanup_tests.rs`, `i18n_tests.rs`, `imaging_tests.rs`, `pipeline_process_tests.rs`, `pipeline_validator_tests.rs`, `resources_tests.rs`, `types_tests.rs`). Updated `.github/workflows/ci.yml` (`--test cli_tests`), `.preview/src/lib/rustArchive.ts`, and docs; test totals remain unchanged (**263 integration + 5 inline = 268 on Linux/Windows, +2 macOS-only**).
- Bumped version from `0.12.0` to `0.13.0` (`CFBundleVersion` `39`) across Cargo/package manifests, lockfiles, installer metadata, documentation, and web preview; regenerated `assets/dmg_background.png` for v0.13.0 (660×440) from scratch from the shared companion template. Latest published release is v0.12.0 (2026-12-30).
- Updated and expanded automated tests to **273 standalone integration tests + 5 inline unit tests (278 total on Linux/Windows, plus 2 macOS-only inline tests)** across 12 functional suites in `tests/` (`app_tests.rs`, `cli_tests.rs`, `corpus_tests.rs`, `css_cleanup_tests.rs`, `html_cleanup_tests.rs`, `i18n_tests.rs`, `imaging_tests.rs`, `pipeline_process_tests.rs`, `pipeline_validator_tests.rs`, `property_tests.rs`, `resources_tests.rs`, `types_tests.rs`) plus inline unit tests in `src/`.

## [0.12.0] - 2026-12-30

### Fixed
- **CI repair after `5b3ac14` (2026-12-30):** regenerated `Cargo.lock`/`package-lock.json` (stale graphs restored again, zbus 5.19.2/zvariant 5.15.2), applied `cargo fmt`, corrected latest-published-release docs to v0.11.0.

### Changed
- **E-Ink GUI layout aligned with web preview (`src/app/{theme,queue,options,console,mod}.rs`):** updated the native desktop UI below the top bar to match the `.preview/` E-Ink layout — framed drop-zone/queue rows with WCAG 24×24 `×` controls, hairline-divided 2-column option cards, segmented `JPEG` / `WEBP` / `PNG` control, custom E-Ink checkboxes and quality slider, and a console card header with **Copy log** / **Clear log** actions.
- **macOS DMG build logging:** `scripts/build-universal.sh` now logs hybrid-style — concise step lines with architectures, ad-hoc signing/verification, output paths, sizes and SHA-256 per DMG, plus cargo's per-crate `Compiling` lines streamed live under each architecture (`aarch64-apple-darwin` / `x86_64-apple-darwin`) heading, while hdiutil deprecation warnings and other tool chatter are suppressed (captured output is replayed, deprecation lines stripped and already-shown `Compiling` lines omitted, only on failure); `VERBOSE=1 ./scripts/build-universal.sh` shows the full output of every tool exactly as emitted. Build behavior and artifacts are unchanged.
- **Security patch bumps in `Cargo.lock`:** `zbus` 5.19.1 → 5.19.2, `zbus_macros` 5.19.1 → 5.19.2, `zvariant` 5.15.1 → 5.15.2 and `zvariant_utils` 4.2.0 → 4.2.1, fixing RUSTSEC-2026-0740 / RUSTSEC-2026-0741 (2026-12-29, transitive via eframe/accesskit on Linux); `cargo audit` passes again (3 allowed unmaintained warnings remain).
- Bumped version from `0.11.0` to `0.12.0` (`CFBundleVersion` `38`) across Cargo/package manifests, lockfiles, installer metadata, documentation, and web preview; regenerated `assets/dmg_background.png` for v0.12.0 (660×440). Latest published release is v0.11.0 (2026-12-29).

### Removed
- **GUI font/interface scaling (`src/app/mod.rs`, `src/i18n/extra.rs`):** removed the `A-`, `{zoom}%`, and `A+` scaling controls from the Rust GUI top bar and explicitly disabled keyboard zoom scaling (`zoom_with_keyboard = false` in `App::new`). Removed the four unused zoom localization helpers (`tooltip_zoom`, `label_zoom_in`, `label_zoom_out`, `label_zoom_reset`) from `src/i18n/extra.rs`, synced `scripts/generate-preview-locales.py` and `.preview/src/lib/locales.generated.json`, and updated `tests/i18n_tests.rs` and `tests/wave2_tests.rs` (`nf11_accessibility_guards_in_source`).

## [0.11.0] - Unreleased

### Added
- **GitHub star request in About (2026-12-29):** the About window (native + web preview) now carries an E-Ink card under the companion-app links — "Financial support is never expected. A star on GitHub helps more people discover Nuflow and makes a real difference to its development." — with a primary **★ Star Nuflow on GitHub** button opening https://github.com/RustedNewfie/Nuflow (modeled on Vorssaint's About, restyled to the shared E-Ink/Nufolio layout instead of its dark card). New `Translations` fields `about_star_text` + `btn_star_github` in all 44 languages (95 → 97 fields); preview locale snapshot regenerated.

### Fixed
- **macOS startup language:** Nuflow could start in French on a Polish macOS. `CFLocaleCopyPreferredLanguages` is filtered by the localizations the bundle declares, and the generated `Info.plist` declared none, so macOS assigned a non-system language. Detection now reads the global `AppleLanguages`/`AppleLocale` via `defaults read -g` first (like Nufolio, CFLocale kept as fallback), and the bundle declares `CFBundleDevelopmentRegion` (`en`) plus `CFBundleLocalizations` for all 44 languages.
- **Settings window height:** the settings dialog now opens 640pt tall (capped by the viewport) with the scroll-area cap raised from 460pt to 640pt, so all sections — including Output Filenames and two-line Polish descriptions — fit without scrolling at the default window size; scrolling only remains on short viewports. Web preview settings modal likewise uses the full viewport height.
- **CI repair after `4dd3fcd` (2026-12-28 evening):** regenerated both lockfiles (stale graphs restored again), applied `cargo fmt`, fixed broken raw string (`#sec1`), missing `clean_img_alt` import, private `App` queue fields/methods used by tests, deprecated `egui::WidgetType` → `egui::Role`, clear-queue log test setup, and namespaced `<opf:meta property="rendition:layout">` rewriting (was silently skipped); synced test counts (235 integration + 4 inline, +2 macOS-only).
- **Windows application manifest, fuzz cleanup, language selection (`4dd3fcd`):** embedded Windows manifest via `build.rs`, fuzz target cleanup, streamlined language selection settings.
- **CI repair (2026-12-28):** regenerated `Cargo.lock` (`cargo update -w`; drops the stale wgpu/ravif graph, restores `proptest`, `quick-xml` 0.43 and `objc2-core-services`, fixing `--locked` builds) and `package-lock.json` (restores `@vitejs/plugin-react` ^6.4.0 / `lucide-react` ^1.95.0 / `vite` ^8.4.5 resolution so `npm ci` passes), applied `cargo fmt`, fixed compile errors in `src/imaging.rs` (GIF `ImageReader` needs a `BufRead` — wrapped in `BufReader`; TIFF next-IFD `Option<Option<usize>>` flattening), removed dead `load` closure and unused `css_cleanup` re-exports, fixed Clippy `manual_checked_ops`/`never_loop`, corrected the `AddReport::skipped_duplicate` test field, fixed `<?xml-stylesheet?>` href parsing (`for_each_tag_attr_raw` stopped at the PI `?`, so PI-linked stylesheets looked orphaned and were pruned), corrected two Round 7 test expectations (layout-strip count is declarations removed; Vietnamese `collision_key` decomposed fixture), fixed the new CI fuzz-target check (exported `strip_css_comments` in the curated public API, fixed `RefCell` borrow destructuring in `zip_entries`), and synced test counts in docs/preview (222 integration + 4 inline unit tests, +2 macOS-only).
- **Round 7 audit hardening (`9b1ac67`, 2026-12-28):** streaming image-trait readers with bounded parallel conversion, Vietnamese multi-mark `collision_key` decomposition with canonical combining-class ordering, CSS paren/bracket-aware unused-rule pruning and position-cascade (`!important`) layout stripping, deferred-drop/canonical-dedup/log-truncation handling with localized notice (44 languages), CI fuzz-target check, and `SKIP_CARGO_TEST` gate for release DMG builds.
- **macOS build:** import `AnyClass`/`Bool`/`Sel`/`Imp` from `objc2::runtime` (not crate root / `ffi`) in `macos_open.rs`.
- **macOS "Open With" cold launch:** claim the open-documents event during `finishLaunching` via an `NSApplicationWillFinishLaunchingNotification` observer that re-registers the Apple Event handler and injects `application:openFiles:`/`application:openFile:` into winit's delegate class (`class_addMethod`); AppKit decides odoc dispatch before `App::new`, so cold launches still showed "cannot open files in the EPUB publication format" while warm opens worked. Mirrors Nufolio PR #58.
- **macOS copy/paste:** removed the predefined Cut/Copy/Paste/Select All menu items; they dispatched AppKit selectors the egui view does not implement and swallowed Cmd+X/C/V/A, breaking copy/paste in all text fields. Shortcuts now reach egui directly.
- **macOS "Open With" timing:** re-register the `kAEOpenDocuments` handler in `App::new` (after NSApp launch) in addition to `main()`; AppKit overwrites a handler registered before launch, so Finder opened the app but showed "cannot open files in the EPUB publication format" (diagnosed on Iwo's Mac with Nufolio, PR #52). Also declare `CFBundleTypeExtensions: [epub]` alongside the UTI in `Info.plist`.
- **macOS build fix:** enabled `objc2-foundation`'s `objc2-core-services` feature; without it `paramDescriptorForKeyword` and `setEventHandler_andSelector_forEventClass_andEventID` are cfg-gated out and `src/macos_open.rs` fails with E0599.
- **Dropdown scrollbar alignment:** Settings language rows and reader-preset rows now fill the popup width, so the scroll area matches the popup and its scrollbar sits at the right edge instead of floating inside it; the selected-item highlight spans the full row. Mirrors Nufolio PR #49.
- **macOS "Open With" now works:** the app bundle declares the EPUB document type (`org.idpf.epub-container`, Editor role, handler rank Alternate) in `Info.plist`, so LaunchServices no longer rejects EPUBs with "Nuflow cannot open files in the EPUB publication format". Finder delivers opened files as a `kAEOpenDocuments` Apple Event (not argv), so a macOS-only `NSAppleEventManager` handler (`src/macos_open.rs`, objc2) queues the paths and `App::ui` adds them to the batch queue like dropped files — including opening more EPUBs while Nuflow is already running. Mirrors the Nufolio fix.
- **Windows "Open With" association:** the Inno Setup installer optionally registers Nuflow for `.epub` files (ProgID `Nuflow.EPUB`, `OpenWithProgids`, `RegisteredApplications` capabilities under `HKA`, task `fileassoc` checked by default) without changing the default EPUB handler; command-line EPUB paths are queued at startup like dropped files.

### Changed
- **About window + fonts unified with Nufolio (2026-12-29):** About now mirrors the Nufolio layout — 40pt icon beside the heading with `Version X (MIT License)` underneath, a localized one-line description (`about_desc`, 44 languages), separator, Website / E-mail / Icons rows, companion-app links (`Nufolio · Nuframe`, localized `label_companion_apps` in 44 languages, as in Nuframe), `Made with ❤️ by RustedNewfie`, and Close at the bottom-left; window widened to 440pt so the heading fits on one line. Typography now matches Nufolio app-wide: same BitterPro/DejaVu font files (already byte-identical), DejaVu Sans leading the monospace family, and egui default text-style sizes in regular Proportional (Heading 18 / Body 13 / Button 13 / Small 9 / Monospace 13) instead of the previous bold 16pt heading / 12pt button / 11pt small / 12pt mono overrides; the main-window title uses the Heading style. Web preview mirrors this: BitterPro `@font-face` from the bundled `assets/` fonts (Google Fonts Plus Jakarta Sans / JetBrains Mono removed), system mono stack, and the same About structure with companion links. `Translations` grows from 93 to 95 fields.
- Bumped version from `0.10.9` to `0.11.0` (`CFBundleVersion` `37`) across Cargo/package manifests, lockfiles, installer metadata, documentation, and web preview; regenerated `assets/dmg_background.png` for v0.11.0 (660×440).

## [0.10.9] - 2026-12-27

### Added
- Web preview accessibility pass (`5dd8a74`, `e9e6142`): centralized the displayed app version in `.preview/src/lib/version.ts` (`APP_VERSION`), added modal focus management (`.preview/src/lib/useModalFocus.ts`: initial focus, Tab/Shift+Tab trap, focus restore), `aria-current` on primary navigation, `aria-pressed`/`aria-label`/`aria-invalid`/`aria-describedby` on toggles, zoom and dimension inputs, `role="alert"`/`role="progressbar"`/`role="log"` live regions, Escape-to-close for the settings modal, surface-aware `:focus-visible` outlines, localized preview strings for the new labels (44 languages via `scripts/generate-preview-locales.py`), and byte-size formatting mirroring `src/app/console.rs::format_byte_size` (KB below 1,000,000 bytes, MB otherwise).
- README i18n badge (`i18n | 44 languages`, shields.io flat-square), matching the companion apps.

### Fixed
- DMG background regenerated from the shared companion template (660×440) for visual parity with Nufolio/Nuframe; Finder window bounds already matched (660×468 including title bar).
- macOS build: fixed `src/menu.rs` Settings accelerator for muda 0.22 — `Accelerator::new` now takes `Modifiers` directly (not `Option<Modifiers>`) and `Modifiers::SUPER` is deprecated in favour of `Modifiers::META` (Cmd+,), matching the Nuframe fix. The macOS-only menu code was not compiled by Linux/Windows CI, so this only surfaced in a local macOS build.
- Security Audit: added `.cargo/audit.toml` ignoring RUSTSEC-2026-0724 (zbus 5.19.0, medium) — zbus is transitive via eframe/accesskit_unix for Linux accessibility and the patched zbus >=6.9.0 is not yet reachable upstream; remove the ignore once it is.
- **CI repair (2026-12-27):** restored lockfile root versions to `0.10.9` (`package-lock.json` root/`packages[""]`) and regenerated `Cargo.lock` against current `Cargo.toml` (root package back to `0.10.9`, dropping the stale wgpu/ravif dependency graph the preview accessibility pushes had reintroduced), which had broken `scripts/check-version-sync.sh` and `--locked` builds; applied `cargo fmt`, replaced deprecated `egui::Id::new` with `egui::Id::unique`, fixed Clippy `type_complexity` (new `CollisionCache` alias) and `collapsible_if` findings in `src/app/mod.rs`, and updated the `wave2_tests` guards for the new per-file progress event (`0/1` before, `1/1` after) and `WidgetInfo::labeled` dimension-input names.
- Fixed Dependabot auto-merge workflow: corrected the `dependabot/fetch-metadata` pin (the v2.2.0 SHA was mistyped and unresolvable, failing every run) and updated it to v3.1.0 (`25dd0e34…`), matching Nuframe.

### Changed
- Bumped version from `0.10.8` to `0.10.9` across Cargo/package manifests, lockfiles, installer metadata, documentation, and web preview; regenerated `assets/dmg_background.png` for v0.10.9 (660×440).

## [0.10.8] - 2026-12-26

### Fixed
- **CI repair (2026-12-26):** regenerated `Cargo.lock` with `cargo update -w` against current `Cargo.toml` (restoring `--locked` builds; drops the stale wgpu/ravif dependency graph and restores `proptest`), applied `cargo fmt` across `src/` and `tests/` (fixing the failing `cargo fmt --check` step in CI), removed a duplicated `impl Drop for App`, widened `is_css_ident_char` to `pub(crate)` so its `css_cleanup` re-export compiles, dropped a needless `Option::as_deref_mut()` (plus the now-unused `mut`) flagged by Clippy, and corrected the LZW streams in the hand-written animated-GIF test fixture (`process_preserves_animated_gif_unchanged`), whose second frame did not decode and so was flattened instead of preserved.

### Changed
- Updated `quick-xml` from `0.41` to `0.43` (Dependabot PR #47), adapting XML name/text handling to the 0.42 `&str`-based API via `.as_bytes()` at existing byte-comparison sites in `src/resources.rs`, `src/css_cleanup/fonts.rs`, and `src/pipeline/validator.rs`.
- Bumped version from `0.10.7` to `0.10.8` across Cargo/package manifests, lockfiles, installer metadata, documentation, and web preview; regenerated `assets/dmg_background.png` for v0.10.8 (660×440).

## [0.10.7] - Unreleased

### Fixed
- **CI repair (2026-12-25):** regenerated `Cargo.lock` against current `Cargo.toml` (restores `proptest`/`rayon`, drops stale wgpu/ravif graph), applied `cargo fmt`, fixed `App::new` move-out-of-`Drop` struct-update (E0509) by assigning overridden fields, and removed unused `bail` import.
- **Round 3 audit hardening (`R3-01`–`R3-25`):**
  - **Resources & OPF safety (`R3-01`, `R3-13`, `R3-18`, `src/resources.rs`):** added `read_chunk_full()` retrying short reads and `Interrupted` inside `content_equal()`; gated `candidate_basenames` building/scanning on `unused`, deduplicated basenames via `HashSet`, and short-circuited when all candidates are seen; replaced regex `<item ...>` scanning in `remove_opf_items()` with quote-aware `find_xml_tag_end()` (handles `title="a > b"`) and strict UTF-8 error propagation.
  - **Pipeline streaming, cancellation & encoding (`R3-02`, `R3-06`, `R3-15`, `R3-23`, `src/pipeline/mod.rs`):** added `copy_bounded_cancellable()` (64 KiB chunks, `cancel.check()?`, `max_bytes` cap) probing `is_spoolable` entries up to `SPOOL_THRESHOLD_BYTES + 1` regardless of declared size before spilling to `NamedTempFile`; added `cancel.check()?` before every pass; rejected BOM vs. `<?xml encoding="..."?>` mismatch with `ErrorCode::UnsupportedEncoding`; extracted `pub(crate) output_filename()` and made `check_declared_limits` `pub(crate)`.
  - **Validator nesting & archive guards (`R3-03`, `R3-25`, `src/pipeline/validator.rs`):** tracked `metadata_depth: usize` with matching closing DC tag names (clearing `current_dc` when depth returns to 0); rejected `first.is_dir()` on `mimetype` and ran `check_declared_limits` before reading non-dir entries.
  - **CSS/HTML/OPF comment & entity accuracy (`R3-04`, `R3-07`, `R3-19`, `src/css_cleanup/{unused,fonts,layout}.rs`, `src/html_cleanup.rs`):** replaced `style_block_re` with `transform_style_blocks()` skipping comments, CDATA, and `<script>` blocks; stripped CSS comments before matching `!important` on `font-family`; skipped XML comments when rewriting `rendition:layout`; restricted backtick quoting in `find_closing_tag_bounds_ci()` to `is_script` with EOF comment-only fallback; replaced entity regex with single-pass `repair_missing_entities()` skipping `http://`/`https://` URLs and repairing consecutive `&amp&amp`.
  - **Imaging & bounds hardening (`R3-12`, `R3-14`, `src/imaging.rs`):** gated EXIF orientation parsing on JPEG format/magic; added `ImageLuma8`/`ImageRgb8` fast paths in `apply_eink_grayscale()`; validated finite WebP lossy quality (`1.0..=100.0`) and non-empty encoder output; added `read_spooled_bounded()` and typed `ErrorCode::Io` spool errors; switched `detect_jpeg()` to `|=` across `0xC0..=0xC3 | 0xC9..=0xCB` so later SOF segments cannot clear flags; added `HashSet` IFD cycle guard in `detect_tiff()`.
  - **Collision key, prefs cap & locale safety (`R3-13`, `R3-16`, `R3-23`, `src/types.rs`, `src/i18n/mod.rs`):** replaced linear `DECOMPOSITIONS` scan with an O(1) 97-arm `decompose_collision_char()` match (Vietnamese NFD additions deferred pending compiler verification); capped `load_saved_prefs_from()` reads at 64 KiB; clamped Windows locale buffer length to `LOCALE_NAME_MAX_LENGTH` and invoked `/usr/bin/defaults` directly on macOS.
  - **Worker shutdown, desktop UI & accessibility (`R3-05`, `R3-08`, `R3-21`, `R3-22`, `src/app/{worker,mod,console,options,queue,dialogs}.rs`):** replaced blocking `send` in `DoneGuard::drop` with a bounded 2 s `try_send` retry loop and used `saturating_add` for byte totals; reused `pipeline::output_filename()` in `detect_output_collisions()`, reset `self.progress = None` in `attach_worker()` (with read-only `App::progress()` getter), and removed dead `!finished` logic; tinted `⚠`-prefixed `LogKind::Info` lines amber without changing public `LogKind` (switching duplicate-output collision warnings from `LogKind::Error` to `LogKind::Info`); gave Width/Height distinct `widget_info` labels, included queue filename in remove-button label, enforced `24×24` `min_size` on `A-`/`A+`, and made the Settings window resizable.
  - **Preview workbench & archive sync (`R3-09`, `R3-10`, `R3-17`, `R3-21`, `R3-22`, `.preview/src/`):** wired `removeUnusedCss` and `cleanCats` into simulated metrics/logs, fixed `+` sign formatting (`pct >= 0`), wrapped clipboard writes in `try/catch`, switched zoom wrapper to `style={{ zoom: zoom / 100 }}`, fixed `stripAllAlt` label + helper caption, added scrollable `max-h-[90vh]` Settings modal with `240–4320 × 320–7680` dimension validation, aligned Reset defaults to preserve active `lang`, added `examples/epubcheck_export.rs` to `rustArchive.ts`, and synced all stale per-file/total test counts.
  - **Fuzz targets, CI & build scripts (`R3-11`, `R3-20`, `R3-23`, `R3-24`, `fuzz/`, `examples/epubcheck_export.rs`, `.github/workflows/{ci,release}.yml`, `scripts/`, `Cargo.toml`):** added zero-dep stored-ZIP builder + `pipeline::validate()` call to `opf_validate.rs`, reused temp dirs in `zip_entries.rs`, added `imaging_detect` and `css_cleanup` fuzz targets; added `full_opts` EPUB export to `examples/epubcheck_export.rs` and validated it in `ci.yml`; guarded `cargo-audit`/`cargo-llvm-cov` installs with `command -v` and uploaded `coverage-summary.txt` (pinned SHA `cf430e03…`; omitted unpinned `actions/cache@v4` to keep 40-char SHA pinning); added `SKIP_CARGO_TEST` / `-SkipTests` gates to `build-linux.sh` / `build-windows.ps1` invoked by `release.yml`; fixed `CFBundleVersion` fallback in `build-universal.sh` (`34` → `${version}`); documented why `webp = "0.3"` stays in `Cargo.toml` (`image` 0.25 lacks lossy WebP encoding).
  - **Deferred / unverified sub-items:** `LogKind::Warning` omitted (API/test compat), `(+50.0%)` formatting retained (`tests/app_tests.rs:408`), Inno Setup Chocolatey version pin unverified offline, Vietnamese NFD mappings deferred, `actions/cache@v4` omitted pending verified 40-char SHA, `webp = "0.3"` retained, and `cargo`/clippy/fuzz/EPUBCheck/live CI not run in this container.
- **Fuzz target import & temp cleanup (`R2-01`, `R2-22`, `fuzz/fuzz_targets/{opf_validate,zip_entries}.rs`):** switched `opf_validate.rs` from private `nuflow_epub_optimizer::resources::{relative, resolve}` to the curated public re-exports `nuflow_epub_optimizer::{relative, resolve}`, and added an RAII `Cleanup` `Drop` guard in `zip_entries.rs` so per-PID temp directories are removed after each fuzz iteration.
- **UTF-8-safe XML declaration & percent-decoding (`R2-02`, `R2-03`, `R2-04`, `R2-07`, `R2-20`, `src/pipeline/{mod,validator}.rs`, `src/html_cleanup.rs`):** added `xml_decl_encoding_span()` to scan only the leading `<?xml ... ?>` declaration (eliminating `&text[..256]` multi-byte panics and comment/HTML `encoding=` false positives), rejected odd-length UTF-16 payloads with `ErrorCode::UnsupportedEncoding`, replaced `&fragment[i + 1..i + 3]` slicing in `percent_decode_fragment()` with byte-based `hex_nibble()` decoding, and added UTF-8-safe byte `percent_decode()` to `is_meaningless_alt()` in `html_cleanup.rs`.
- **Structured image trait & JPEG segment scanning (`R2-05`, `R2-06`, `src/imaging.rs`):** extracted `visit_jpeg_segments()` skipping `0xFF` fill bytes and standalone markers (`0x01`, `0xD0..=0xD7`), rewrote `detect_webp()`, `detect_png()`, and `detect_jpeg()` around structured RIFF/PNG/JPEG chunk walks (`APP2 ICC_PROFILE\0`, `SOF0..=SOF2` bit depth/component count without exiting before later `APP2`), and fixed `detect_tiff()` to bounds-check IFD entries and follow the 32-bit offset for `BitsPerSample` (tag `258`) when `count * elem_size > 4`.
- **Decode-aware spooling & temp directory placement (`R2-08`, `R2-17`, `src/imaging.rs`, `src/pipeline/mod.rs`):** sized the rayon decode pool in `convert_entries_spooled()` from bounded header dimensions (`ImageReader::into_dimensions()`) via `est_decoded_bytes` and introduced `enum ConvertedPayload` (`Ram`/`Spooled`) to spool outputs above `SPOOL_THRESHOLD_BYTES` directly inside each worker; placed `.nuflow-spool-*` scratch files in `std::env::temp_dir()` while keeping the final EPUB temp file in `output_dir` for atomic `persist_noclobber`.
- **Scoped OPF metadata validation & archive shape caps (`R2-10`, `R2-16`, `src/pipeline/validator.rs`):** enforced `MAX_ARCHIVE_ENTRIES` and `MAX_ENTRY_NAME_BYTES` inside `validate()`, and tracked `metadata_depth` plus matching closing tag names in `missing_required_metadata()` so elements outside `<metadata>` are ignored.
- **Deduplication & reference-scan cleanup (`R2-12`, `src/resources.rs`):** removed the redundant `load` closure copy in `content_equal()` (reading directly via `std::io::Cursor`) and hoisted `candidate_basenames` + `encode_uri` precomputation out of the inner text-entry loop.
- **GUI accessibility, zoom/button polish & localized errors (`R2-13`, `R2-14`, `R2-15`, `src/app/{options,dialogs,queue,mod}.rs`, `src/i18n/extra.rs`, `src/pipeline/mod.rs`):** chained `.labelled_by(...)` onto the height `TextEdit` in `options.rs` and both dimension `TextEdit`s in `dialogs.rs`; passed `!self.busy` to `egui::WidgetInfo::labeled` in `queue.rs`; cleared `self.progress = None` on worker disconnect, synced `A+`/`A-` zoom from `ctx.zoom_factor()`, switched Cancel to `.min_size(egui::vec2(72.0, 24.0))`, typed `check_entry_limits`/`check_declared_limits`/`File::open`/`ZipArchive::new`/spool/`persist_noclobber` errors with `NuflowError`, and added 44-language `msg_worker_stopped` (`En => "worker stopped unexpectedly"`) and `format_duplicate_output_warning` helpers to `src/i18n/extra.rs`.
- **Deferred (`R2-21`, `src/app/worker.rs`):** `DoneGuard::drop` was left unchanged in Round 2; subsequently addressed in `R3-05` with a bounded 2 s `try_send` retry loop preserving `spawn_batch_worker_cancellable`'s public return type.

### Security & CI
- **EPUBCheck validates actual Nuflow outputs (`R2-09`, `examples/epubcheck_export.rs`, `.github/workflows/ci.yml`):** added the zero-new-dependency `examples/epubcheck_export.rs` example and updated the `epubcheck` CI job (still 8 `timeout-minutes:` entries) to convert `tests/corpus/pl/pan-tadeusz.epub` and run EPUBCheck 5.4.0 on the raw sample plus `pan-tadeusz_jpeg.epub`, `pan-tadeusz_webp.epub`, `pan-tadeusz_png.epub`, and (added in `R3-20`) `pan-tadeusz_full_opts.epub`.
- **Workflow timeouts (`R2-19`, `.github/workflows/{nightly-macos,release}.yml`):** added `timeout-minutes: 45` to `nightly-macos.yml` `build-macos` and `timeout-minutes` to all 6 jobs in `release.yml` (`validate`: 15, `build-macos`: 45, `build-windows`: 45, `build-linux`: 45, `fetch-macos-nightly`: 15, `publish-release`: 15).
- **appimagetool digest verification (`R2-11`, `scripts/build-linux.sh`, `.github/workflows/release.yml`, `tests/app_tests.rs`):** verified `ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0` against the GitHub `AppImage/appimagetool` `1.9.1` release (`x86_64`) and kept both `ed4ce84f…` and `aarch64` `f0837e74…` pins intact (`aarch64` awaiting live CI confirmation).

### Changed
- Version bump to `0.10.7` (`CFBundleVersion` `34`) after unreleased `0.10.6`, synchronized across `Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `scripts/build-universal.sh`, `installer/windows/nuflow.iss`, `assets/dmg_background.png` (`E-Ink Edition for macOS · v0.10.7`), all 4 `.md` files, and `.preview/` (`nuflow-epub-optimizer-v0.10.7-src.zip`). Also brings `Cargo.lock` and `package-lock.json` root versions back in sync (they were still at `0.10.5`).
- **Web preview UI/UX overhaul (`.preview/src/`):** unified the preview shell onto Nuflow's crisp monochrome E-Ink design system with a clean 3-zone header, reduced-motion-safe tactile microinteractions (`Toast.tsx`, modal settle animations, press feedback), wired every previously static control in `EInkShowcaseView.tsx` (format segmented selector, Lossless WebP, quality slider, 22 E-Ink device presets + bounds validation, queue add/remove/empty state, live 44-language switching powered by `locales.generated.json`, A-/A+ zoom, deterministic Preview/Convert/Cancel progress simulation, and copyable console output), expanded the App Icon tab into `IconAndAssetsView.tsx` (showcasing `assets/icon.png`, all 13 bundled Lucide E-Ink PNGs, and a searchable hardware preset table with one-click workbench application), and added path/group filtering plus line counts to `SourceExplorerView.tsx`.
- **Expanded test suite (160 → 168 → 176 standalone integration tests + 1 inline unit test = 177 total):** Round 2 added regression tests in `tests/imaging_tests.rs` (12 → 14), `tests/pipeline_validator_tests.rs` (9 → 11), `tests/pipeline_process_tests.rs` (16 → 17), `tests/html_cleanup_tests.rs` (17 → 18), `tests/wave2_tests.rs` (9 → 10), `tests/wave3_tests.rs` (7 → 8, Unicode NFC/NFD/case-folding `collision_key` proptest), and `src/pipeline/validator.rs` (+1 `#[cfg(test)]` unit test). Round 3 (`R3-01`–`R3-25`) added 8 regression tests across `tests/resources_tests.rs` (24 → 25), `tests/pipeline_process_tests.rs` (17 → 18), `tests/pipeline_validator_tests.rs` (11 → 12), `tests/css_cleanup_tests.rs` (16 → 17), `tests/html_cleanup_tests.rs` (18 → 19), `tests/imaging_tests.rs` (14 → 15), `tests/types_tests.rs` (10 → 11), and `tests/app_tests.rs` (28 → 29, plus extended `rustArchive` check to cover `examples/`). Rust build/test/Clippy/audit/fuzz checks remain pending execution on a host with `cargo`/`rustc`.
- **Cleaner E-Ink preset labels (`src/types.rs`, `.preview/src/lib/showcaseData.ts`):** removed the redundant `"CrossPoint ESP32 · "` prefix from the four compact reader presets (`480 × 800`, `528 × 792`, `552 × 768`, `684 × 1216`).

## [0.10.6] - 2026-12-24

### Audit Wave 3
- **Streaming/spooled pipeline (`NF-01`, `src/pipeline/mod.rs`, `src/imaging.rs`, `src/resources.rs`):** non-text entries larger than 4 MiB (images, fonts, audio/video, unknown binary) are spooled to temp files and streamed copy-through instead of being held in RAM for the whole pipeline; converted outputs above the threshold are spooled back. Archive shape caps are checked from the central directory before decompression (20,000 entries, 1,024-byte entry names, declared entry/total size and compression-ratio pre-checks; actual reads remain bounded as before). Duplicate detection hashes/compares spooled entries in chunks, and the unused-image basename check no longer concatenates all text entries into one string. Text entries and in-flight image decodes remain in RAM by design.
- **Bounded parallel image conversion (`NF-06`, `src/imaging.rs`, `src/pipeline/mod.rs`):** image decode/resize/encode runs on a bounded rayon pool (max 8 workers, fewer for large inputs so concurrent decode allocations stay bounded); planning and applying results stay sequential in entry order, so output order, warnings, stats and the first reported error are deterministic, and cancellation is respected per job. Already-compressed media (JPEG/PNG/WebP/GIF/audio/video/WOFF) is stored instead of DEFLATE-9 in the output; text still uses DEFLATE-9 with normalized timestamps.
- **Preview locale single source (`NF-08`, `scripts/generate-preview-locales.py`, `.preview/src/lib/locales.generated.json`, `.preview/src/lib/rustArchive.ts`, `.github/workflows/ci.yml`):** the web preview's 44-language snapshot (93 fields) is generated from `src/i18n/*.rs` and CI drift-checks it; the preview contains no duplicated conversion engine (it imports the Rust sources raw), and its hand-written per-file summaries remain guarded by the `rustArchive.ts` file-list sync test.
- **Property tests, fuzz targets, coverage (`NF-12`, `tests/wave3_tests.rs`, `fuzz/`, `.github/workflows/ci.yml`):** `proptest` properties for href relative/resolve round-trip and root-escape, `collision_key` idempotence/case-folding, and alt-cleanup idempotence; `cargo-fuzz` targets for the EPUB pipeline entry, href/collision text handling, and HTML cleanup (separate workspace, nightly-only, not run in regular CI); informational `cargo-llvm-cov` coverage job in CI. Test suite 153 → 160.

### Audit Wave 2
- **No silent image content loss (`NF-02`, `src/imaging.rs`, `src/types.rs`, `src/app/console.rs`):** animated GIF/WebP, multi-page TIFF, and CMYK images are detected from their bytes and preserved unchanged with a log warning (`Stats.images_preserved`/`warnings`); 16-bit and ICC-profile images convert to 8-bit sRGB only with an explicit warning.
- **Accessible alt handling (`NF-04`, `src/html_cleanup.rs`, `src/app/options.rs`, 44 languages):** meaningful `alt` text is now preserved by default; only empty or filename-like alt is removed. A new opt-in checkbox (all 44 languages) strips all alt text.
- **Cancellable, observable batches (`NF-05`, `src/app/worker.rs`, `src/app/mod.rs`, `src/pipeline/mod.rs`, `src/imaging.rs`):** cancel token checked between files and images, per-file progress events and `done/total` label, per-file `catch_unwind` fault isolation, and a bounded (64) worker channel; Cancel button while busy.
- **Preflight (`NF-07`, `src/pipeline/mod.rs`):** container/rootfile OPF, required metadata, and text encodings are checked before image conversion; UTF-16 text entries are transcoded to UTF-8 (declaration normalized), other encodings are rejected early with a typed error.
- **Validator completeness (`NF-09`, `src/pipeline/validator.rs`, `.github/workflows/ci.yml`):** fragment (`#id`) targets, required `dc:title`/`dc:identifier`/`dc:language`, and spine media-types are validated; CI gains a pinned, checksum-verified EPUBCheck 5.4.0 job on a corpus sample.
- **Localized typed errors (`NF-10`, `src/errors.rs`, `src/i18n/extra.rs`, `src/app/worker.rs`):** pipeline/imaging failures carry stable error codes rendered as localized headlines in all 44 languages, with the English detail secondary.
- **GUI accessibility (`NF-11`, `src/app/{mod,queue,theme,options}.rs`):** accesskit label on the queue remove button, `labelled_by` on dimension fields, minimum 24px interactive targets, minimum window size 720×560, and visible A-/A+ zoom controls plus keyboard zoom.
- **API tightening (`NF-14`, `src/lib.rs`, `src/types.rs`):** internal modules are `pub(crate)` with curated root re-exports, magic `categories: [bool; 5]` is replaced by the named `CleanCategories` struct, and `Settings::validate()` rejects NaN/out-of-range quality, out-of-range limits, and lossless JPEG before processing.

### Fixed
- **appimagetool 1.9.1 SHA-256 pins (`scripts/build-linux.sh`, `.github/workflows/release.yml`, `tests/app_tests.rs`):** the pinned digests were those of the rolling `continuous` build, so Linux release jobs failed checksum verification deterministically; replaced with the actual `1.9.1` release digests for `x86_64` and `aarch64` (matching Nuframe).
- **Case/NFC filename collisions (`NF-15`, `src/types.rs`, `src/pipeline/{mod,validator}.rs`, `src/app/mod.rs`, `src/imaging.rs`):** duplicate ZIP entries, image-conversion targets, queued-output collisions, and pre-existing output files are now compared with a case-folded, normalization-insensitive `collision_key`, so `Foo.jpg`/`foo.jpg`, `Book.epub`/`book.epub`, and NFC/NFD spellings are refused up front instead of failing late on case-insensitive macOS/Windows volumes.
- **Reproducible, crash-safe output (`NF-16`, `src/pipeline/mod.rs`):** output ZIP entries carry normalized ZIP-epoch (1980-01-01) timestamps, so identical input and settings produce byte-identical EPUBs, and the temporary file is `sync_all`-ed before the atomic no-clobber persist.

### Security & CI
- **Image decoder surface reduction (`NF-03`, `Cargo.toml`, `src/imaging.rs`):** `image` is built with `default-features = false` and only the `jpeg`/`png`/`gif`/`bmp`/`tiff`/`webp` features Nuflow actually uses (lockfile 533 → 479 packages; EXR/QOI/AVIF and other unused decoders removed), and an image whose sniffed format does not match its extension family is rejected before decoding.
- **CI supply-chain hardening (`NF-13`, `.github/workflows/{ci,release,nightly-macos}.yml`):** `dtolnay/rust-toolchain` is pinned to a commit SHA with an explicit `toolchain:` input (`stable`, and `1.96` in the new MSRV job), every CI job has `timeout-minutes`, `cargo-audit` is installed at a pinned version (`0.23.0`), and a new `msrv` job runs `cargo check --locked --all-targets` on the declared Rust 1.96 MSRV (corrected from 1.92: eframe/egui 0.38.1 require Rust 1.95 and `parlance` 0.1.2, pulled in via eframe system fonts, requires Rust 1.96).
- **Expanded standalone integration test suite (136 → 144 tests):** misnamed-format rejection and GIF/BMP/TIFF/WebP conversion (`imaging_tests.rs` 10 → 12), `collision_key` folding (`types_tests.rs` 9 → 10), case/NFC entry and output collisions plus byte-identical reproducible output (`pipeline_process_tests.rs` 13 → 16), and case/NFC output-collision detection plus CI timeout/MSRV/pinned-audit hygiene (`app_tests.rs` 26 → 28).

### Changed
- Version bump to `0.10.6` (`CFBundleVersion` `33`) after unreleased `0.10.5`, synchronized across `Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `scripts/build-universal.sh`, `installer/windows/nuflow.iss`, `assets/dmg_background.png` (`E-Ink Edition for macOS · v0.10.6`), all 4 `.md` files, and `.preview/` (`nuflow-epub-optimizer-v0.10.6-src.zip`).

## [0.10.5] - Unreleased

### Fixed
- **Fail-closed duplicate-image rewriting (`AUD-01`, `src/resources.rs`):** `optimize()` now determines `uncertain` status (dynamic `.js`/`.json`/`.dtbook` files, non-UTF-8 text files, unresolved cover meta) and filters `!protected.contains(old)` + `declared` entries *before* rewriting duplicate image references, preventing refs from shifting away from protected covers or uncertain archives.
- **Self-closing XHTML `<img>` & `<script/>`/`<style/>` handling (`AUD-02`, `AUD-03`, `src/html_cleanup.rs`):** `strip_alt_from_img_inner()` stops unquoted attribute values before a trailing `/` delimiter so `alt=foo/>` keeps its closing `/>`, and `strip_img_alt()` detects self-closing `<script/>`/`<style/>` tags (and stops on unclosed raw blocks) instead of skipping cleanup to the next closing tag or EOF.
- **WebP dimension cap & EXIF orientation peak RAM (`AUD-04`, `src/imaging.rs`):** lowered `MAX_IMAGE_WIDTH`/`MAX_IMAGE_HEIGHT` from `16_384` to `16_383` (matching libwebp's hard maximum), added an explicit WebP dimension guard (`1..=16_383`) inside `encode_image()`, and switched `apply_exif_orientation()` to `image::metadata::Orientation::from_exif` + `DynamicImage::apply_orientation`.
- **Attribute regex boundaries (`AUD-05`, `src/resources.rs`, `src/css_cleanup/{unused,layout}.rs`):** replaced `\b` attribute regexes with explicit attribute/token boundaries so hyphenated prefixes (`data-id=`, `data-media-type=`, `data-href=`, `data-src=`, `data-rel=`, `data-name=`, `data-content=`, `data-type=`, `data-property=`, `data-toc=`, `max-width=`) are ignored while preserving leading separators when updating `media-type`.
- **macOS runner pin & Windows formatting gate (`AUD-06`, `.github/workflows/{ci,release,nightly-macos}.yml`):** restored `runs-on: macos-15` across all three workflows (matching docs) and added `cargo fmt --check` to `release.yml`'s `build-windows` job.
- **Raw-text closing tags inside strings:** `<script>`/`<style>` blocks are no longer cut at an apparent `</script>`/`</style>` inside a quoted string or comment (e.g. `var s = "</script>";`); the closing-tag scan is now quote- and comment-aware, so such blocks are preserved verbatim.
- **CI green again:** `cargo fmt` applied across `src/` and `tests/`, `Cargo.lock` regenerated (orphaned wgpu-era dependencies removed), the CSS edge-case test updated for the new layout API, and Clippy lints (`as_chunks`, saturating subtraction, while-let) fixed.

### Security & CI
- **Packaging & workflow supply-chain hardening (`AUD-07`, `scripts/build-linux.sh`, `.github/workflows/{ci,release,nightly-macos,dependabot-auto-merge}.yml`):** default-pinned verified SHA-256 checksums for `appimagetool` `1.9.1` (`x86_64` and `aarch64`) in `scripts/build-linux.sh`, enforced `APPIMAGETOOL_REQUIRE_SHA256: "1"` in `release.yml`, added top-level `permissions: contents: read` and a `cargo-audit` job to `ci.yml`, and pinned `actions/checkout`, `actions/setup-node`, `actions/upload-artifact`, `actions/download-artifact`, `Swatinem/rust-cache`, and `dependabot/fetch-metadata` to 40-char commit SHAs (`dtolnay/rust-toolchain@stable` kept on its branch ref).

### Changed
- Version bump to `0.10.5` (`CFBundleVersion` `32`) after unreleased `0.10.4`, synchronized across `Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `scripts/build-universal.sh`, `installer/windows/nuflow.iss`, `assets/dmg_background.png` (`E-Ink Edition for macOS · v0.10.5`), all 4 `.md` files, and `.preview/` (`nuflow-epub-optimizer-v0.10.5-src.zip`).
- **Expanded standalone integration test suite (129 → 136 tests across `tests/*_tests.rs`):** added regression tests covering `AUD-01`–`AUD-07` in `tests/resources_tests.rs` (22 → 24), `tests/html_cleanup_tests.rs` (15 → 17), `tests/imaging_tests.rs` (9 → 10), `tests/css_cleanup_tests.rs` (15 → 16), and `tests/app_tests.rs` (25 → 26).

## [0.10.4] - Unreleased

### Added
- **Append format suffix option:** new **Append format suffix (_jpeg, _webp, _png)** checkbox in Settings (on by default, persisted as `append_format_suffix` in `settings.cfg`, translated into all 44 languages). When enabled, outputs are saved as `name_jpeg.epub` / `name_webp.epub` / `name_png.epub`; when disabled, the original filename is kept. Originals and existing files are never overwritten.
- README banner (`assets/banner.png`), centered section links, and shields.io badges (CI, release, downloads, license, Rust, platforms).
- **Nightly macOS builds & release promotion:** `.github/workflows/nightly-macos.yml` builds the 3 macOS DMGs nightly at 02:30 UTC (macOS only) and stores them as a non-public artifact `nightly-macos-<version>-<sha>` with 30-day retention. Dispatching `release.yml` with `macos_run_id` set to a nightly run promotes those DMGs into the release (after verifying the nightly `head_sha` matches the current commit) instead of rebuilding on a macOS runner; Windows/Linux are still built in the release run. Promotion requires the identical commit within the 30-day window, so any new commit on `main` needs a fresh nightly first.
- **Dependabot patch auto-merge & branch protection:** `.github/workflows/dependabot-auto-merge.yml` auto-merges (squash) Dependabot **patch** updates once CI is green; minor/major updates remain manual. Branch protection on `main` requires the Windows, Linux, and web-preview checks (macOS deliberately not required, as free macOS runners can be cancelled in queue), and "Allow auto-merge" plus automatic head-branch deletion are enabled.
- Repository About description, website link, topics, and social preview image (README banner) set on GitHub.
- **macOS runner pinned to `macos-15`:** CI, release, and nightly workflows use `macos-15` instead of `macos-latest` (2026-12-22), after hosted macOS arm64 jobs were repeatedly cancelled in queue without a runner.

### Changed
- Version bump to 0.10.4 (`CFBundleVersion` `31`) after the v0.10.3 release (new app icon, README aligned with Nufolio), synchronized across `Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `scripts/build-universal.sh`, `installer/windows/nuflow.iss`, docs, and `.preview/` (preview references updated from `v0.10.2`), and updated `Cargo.toml` crate description to cover macOS, Windows, and Linux.
- Changed the default output format from **WebP** to **JPEG** (`OutputFormat::default()`, `Settings::default()`, `App::default()`, tests, `.preview/`, and docs).
- **Performance & image encoding improvements (`src/resources.rs`, `src/imaging.rs`):** replaced `Vec<u8>`-keyed cloning and linear lookup in duplicate image detection with indexed size/hash buckets + exact byte equality; added JPEG `L8`/`Rgb8` and PNG `L8`/`Rgb8`/opaque-stripped fast paths plus bounds-checked JPEG APP1 EXIF orientation normalization (`0x0112`, orientations 2–8) inside `decode_image_bounded`.
- **UI/UX polish (`src/app/{dialogs,theme,console,options,mod}.rs`):** made the **Settings** dialog body scrollable with footer actions pinned below, improved disabled button foreground contrast and light-mode console success color contrast (`(21, 128, 61)`), removed rigid minimum card heights in **Options**, truncated overly long selected output folder labels with full path tooltips, and added `App::with_prefs` for deterministic test isolation.

### Fixed & Hardened
- **Worker panic & disconnect recovery (`src/app/worker.rs`, `src/app/mod.rs`):** wrapped batch worker execution in `std::panic::catch_unwind` with a `DoneGuard` so panics report a `LogKind::Error` line and finish cleanly, and handled `TryRecvError::Disconnected` in `poll_worker_events` so unexpected worker termination resets busy state instead of hanging the UI.
- **Bounded ZIP extraction & image decoding (`src/pipeline/{mod,validator}.rs`, `src/imaging.rs`):** enforced per-entry (`256 MiB`), total archive (`1 GiB`), and compression ratio (`200:1` above `1 MiB`) guards in `read_zip_entry_bounded`, bounded `mimetype` reading (`<= 256` bytes), and bounded `ImageReader` dimensions (`16,384 × 16,384`) and decoded allocation (`256 MiB`) via `decode_image_bounded`.
- **Atomic settings writes & localization consistency (`src/types.rs`, `src/app/mod.rs`):** updated `save_prefs_to` to write and `sync_all` a sibling `NamedTempFile` before atomic `persist` (preserving existing `settings.cfg` on error), and fixed **Reset defaults** error reporting to use the active UI language (`lang_override.unwrap_or(self.lang).tr()`) rather than unsaved `settings_lang`.
- **XML/OPF, HTML & CSS parser hardening (`src/resources.rs`, `src/html_cleanup.rs`, `src/css_cleanup/{shared,layout,fonts,unused}.rs`):**
  - Switched OPF attribute reads to `quick_xml` entity-decoded parsing (`&amp;`, `&#38;`) and ignored commented/CDATA `</manifest>` tags while supporting `</opf:manifest>` and whitespace variants.
  - Replaced regex looping in `transform_html` with a comment/CDATA/`<script>`/`<style>`-aware state machine that preserves raw blocks, bare `<`, and quoted `>` inside attributes.
  - Made HTML style extraction/viewport stripping, `@font-face` / `font-family` stripping (preserving quoted `content:` strings and `!important`), brace detection (`content: "{"`), and unused CSS guards (`<!-- <script> -->`, quoted `>`, non-UTF-8 markup fail-closed) comment-, string-, and raw-block-aware.
- **Canonical path collision & batch duplicate warnings (`src/pipeline/mod.rs`, `src/app/mod.rs`):** canonicalized input/output paths with `symlink_metadata` collision checks in `process()`, and logged upfront collision warnings (`detect_output_collisions`) when multiple queued EPUBs map to the same output filename.
- **Build, Linux packaging & workflow hardening (`Cargo.toml`, `scripts/build-linux.sh`, `scripts/build-universal.sh`, `.github/workflows/{ci,release}.yml`):** pinned `APPIMAGETOOL_VERSION` (`1.9.1`) with optional `APPIMAGETOOL_SHA256` / `APPIMAGETOOL_REQUIRE_SHA256=1` verification hooks, removed unused `web_screen_reader` feature, enforced `--locked` and `CFBundleVersion` env override in `build-universal.sh`, added `cargo fmt --check` (`rust-windows`) + `npm audit --audit-level=high` (`preview-web`) to CI, and moved `${{ github.* }}`/`${{ inputs.* }}` workflow context values into `env:` blocks in `release.yml`.
- **Expanded test suite (117 → 129 standalone integration tests across `tests/*_tests.rs`):** added tests for worker disconnect recovery, Reset Defaults active-language error, duplicate output filename collisions, atomic `save_prefs_to`, bounded decoding + EXIF orientation + RGB/L8 fast paths, OPF entity decoding + manifest close tag variants + image dedup, HTML/CSS scanner edge cases + non-UTF-8 fail-closed guard, ZIP bomb ratio limits + canonical same-path refusal, oversized `mimetype` rejection, and `APPIMAGETOOL_*` script hygiene, and synchronized test counts across `README.md`, `USER_GUIDE.md`, and `SKILL.md`.

## [0.10.3] - 2026-12-20

### Changed
- Version bump to 0.10.3 (`CFBundleVersion` `30`) after the v0.10.2 release (first with Linux AppImages).
- **New app icon:** monochrome woodcut Newfoundland dog squashing a book like a press (modeled on the author's own dog), replacing `assets/icon.png` and the 7-resolution Windows `assets/icon.ico`; part of a matching icon pair with Nufolio.
- README: aligned structure and tone with the companion [Nufolio](https://github.com/RustedNewfie/Nufolio) README (sister-project link in the intro, new `## Documentation` section); no information removed.

## [0.10.2] - 2026-12-20

### Added
- **Linux (`x86_64` & `aarch64`) AppImage desktop release support:**
  - `src/app/mod.rs`: added `.with_app_id("io.github.rustednewfie.nuflow-epub-optimizer")` to `ViewportBuilder` for Wayland/X11 `.desktop` matching and taskbar icon integration.
  - `installer/linux/io.github.rustednewfie.nuflow-epub-optimizer.desktop` & `scripts/build-linux.sh`: added Freedesktop `.desktop` launcher entry (`MimeType=application/epub+zip`) and AppImage packaging script staging `AppRun`, `.desktop`, `assets/icon.png`, and docs via `AppImage/appimagetool` (`APPIMAGE_EXTRACT_AND_RUN=1 --no-appstream`) to produce `Nuflow-0.10.2-linux-x86_64.AppImage` / `Nuflow-0.10.2-linux-aarch64.AppImage` plus `.sha256` checksums.
  - `.github/workflows/ci.yml` & `.github/workflows/release.yml`: added native `ubuntu-22.04` (`x86_64`) and `ubuntu-22.04-arm` (`aarch64`) CI (`rust-linux` with `libgtk-3-dev` + `desktop-file-validate`) and release (`build-linux`) matrix jobs publishing both `.AppImage` artifacts and unified `SHA256SUMS.txt` checksums.
  - `scripts/check-version-sync.sh` & `tests/app_tests.rs`: guarded `scripts/build-linux.sh` and the Linux `.desktop` file, and added `linux_packaging_desktop_entry_and_appimage_script_hygiene` (**115 tests total**).

### Changed
- **Version bump to `0.10.2` (`Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `scripts/build-universal.sh`, `installer/windows/nuflow.iss`, `assets/dmg_background.png`, docs & `.preview/`):** bumped version from `0.10.1` to `0.10.2` (`CFBundleVersion` `29`), updated macOS DMG, Windows installer/portable, and Linux AppImage artifact references (`Nuflow-0.10.2-*`), regenerated `assets/dmg_background.png` (`E-Ink Edition for macOS · v0.10.2`), updated all 4 `.md` files, and updated `.preview/` (`nuflow-epub-optimizer-v0.10.2-src.zip`).

### Fixed
- **Snapshot merge deduplication:** removed duplicated definitions introduced during an external session merge in `src/app/theme.rs` (`render_app_icon`), `src/resources.rs` (`is_opf_file` and HTML/XML comment helpers), `tests/css_cleanup_tests.rs` (keeping **14** tests), `tests/resources_tests.rs` (keeping **20** tests), and `SKILL.md`.

---

## [0.10.1] - 2026-12-20

### Changed
- **Version bump to `0.10.1` (`Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `scripts/build-universal.sh`, `installer/windows/nuflow.iss`, `assets/dmg_background.png`, docs & `.preview/`):** bumped version from `0.10.0` to `0.10.1` (`CFBundleVersion` `28`), updated macOS DMG and Windows installer/portable artifact references (`Nuflow-0.10.1-*`), regenerated `assets/dmg_background.png` (`E-Ink Edition for macOS · v0.10.1`), updated all 4 `.md` files, and updated `.preview/` (`nuflow-epub-optimizer-v0.10.1-src.zip`).

### Fixed
- **Documentation & release-notes alignment:** moved the PR #17 `### Fixed` block above `---` in `CHANGELOG.md` so `.github/workflows/release.yml` includes it in extracted release notes; corrected the documented Windows `settings.cfg` directory to `io.github.rustednewfie.nuflow-epub-optimizer` (matching `src/types.rs`); synced the Inno Setup 6 `[Languages]` count across docs and `.preview/` to **21** languages (matching `installer/windows/nuflow.iss`).
- **Correctness & safety hardening (code audit):**
  - `src/resources.rs`: case-insensitive `is_opf_file` helper (handling uppercase `.OPF`), skipped XML comments across `rewrite`, `optimize`, `remove_opf_items`, and `reconcile_manifest`, and seeded non-image manifest IDs before image IDs so colliding image items are dropped and renamed cleanly.
  - `src/pipeline/mod.rs`: moved the existing-output/no-overwrite check ahead of `ZipArchive::new` (fail-fast) and skipped empty rewrite passes.
  - `src/pipeline/validator.rs`: switched to shared `css_cleanup::strip_css_comments`, shared `is_unsafe_zip_entry_path`, `resources::is_opf_file`, and single-pass `validate_xml_stream`.
  - `src/app/dialogs.rs`: Settings language/theme pickers now defer live chrome/visual/menu updates until **Save** succeeds, and **Reset defaults** preserves in-memory state on disk write failure.

### Refactored
- **Modularization & dead-code cleanup (staying at `0.10.1`):**
  - Extracted shared UTF-8-safe CSS lexer/scanner helpers into `src/css_cleanup/scanner.rs`, reusing them across `fonts.rs`, `layout.rs`, `unused.rs`, and `pipeline/validator.rs`.
  - Split `src/app/mod.rs` UI sections into `src/app/options.rs` and `src/app/queue.rs`, added cached `log_text_cache` (`log_dirty`) in `App`, removed unused `App::resize`, shared `render_app_icon`, and removed `format_compact_log_lines` / `format_summary_log_line` shims.
  - Removed 9 unused `Translations` fields across `src/i18n/mod.rs` and all 44 `src/i18n/<lang>.rs` files (`102 → 93`), and deduplicated `src/i18n/extra.rs` tables with `lang_const!`/`lang_match!` macros.
  - Deleted 4 unused Lucide icon PNGs (`ebook_converter`, `image_converter`, `fonts`, `clean`; **13** active icons remain).
- **Split & expanded test suite (103 → 114 tests across 10 files):** extracted `tests/common/mod.rs`, split `tests/pipeline_tests.rs` into `tests/pipeline_process_tests.rs` (11) and `tests/pipeline_validator_tests.rs` (8), tightened `package-lock.json` version parsing (checking root `"version"` and `packages[""].version`), and added 11 new tests covering fail-fast output refusal, uppercase `CONTENT.OPF`, XML/CSS comments & escaped quotes, non-UTF-8 CSS fail-closed, SVG `<style>`, empty `@supports`, `@import` cycles, image/non-image manifest ID collisions, `rustArchive.ts` completeness, Windows `nuflow.iss`/`build.rs` hygiene, Settings I/O failure state preservation, and `spawn_batch_worker`.

---

## [0.10.0] - 2026-12-19

### Added
- **Windows 11 / 10 x64 desktop support (zero new Cargo dependencies so `Cargo.lock` remains valid for `--locked` CI):**
  - `src/main.rs`: hides the console window in Windows release builds (`#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`).
  - `assets/icon.ico` & `build.rs`: generated multi-resolution Windows icon (256, 128, 64, 48, 32, 24, 16 px) from `assets/icon.png` and added a zero-dependency `build.rs` that embeds `icon.ico` and `VERSIONINFO` metadata via `rc.exe` (`windows-msvc`) or `windres` (`windows-gnu`).
  - `src/types.rs`: added pure, testable `resolve_settings_path` (`%APPDATA%` → `%LOCALAPPDATA%` → `%USERPROFILE%\AppData\Roaming\io.github.rustednewfie.nuflow-epub-optimizer\settings.cfg` on Windows; absolute `$XDG_CONFIG_HOME` → `$HOME/.config/nuflow-epub-optimizer/settings.cfg` on Linux; `$HOME/Library/Application Support/io.github.rustednewfie.nuflow-epub-optimizer/settings.cfg` on macOS).
  - `src/i18n/mod.rs`: added native Win32 locale auto-detection (`kernel32!GetUserPreferredUILanguages` + `GetUserDefaultLocaleName`) with testable UTF-16 multi-sz and locale-name parsers and candidate priority fallback.
  - `src/pipeline/mod.rs` & `src/pipeline/validator.rs`: hardened ZIP entry checks against Windows backslash traversal (`\`), leading `\`, and drive-letter prefixes (e.g., `C:`).
- **Standard Windows `.exe` installer & portable `.zip` packaging (`installer/windows/nuflow.iss`, `scripts/build-windows.ps1`):**
  - Added Inno Setup 6 script (`#define AppVersion "0.10.0"`, `x64compatible`, `PrivilegesRequired=lowest` with dialog override, `lzma2/max`, 21 stock official Inno Setup 6 languages, Start Menu + optional Desktop shortcut, `LICENSE`/`README.md`/`USER_GUIDE.md`, `CloseApplications=yes`).
  - Added PowerShell build script reading version from `Cargo.toml`, building `cargo build --release --locked`, creating `dist\Nuflow-0.10.0-windows-x64-portable.zip`, running `ISCC.exe` to produce `dist\Nuflow-0.10.0-windows-x64-setup.exe`, and generating lowercase `.sha256` + `SHA256SUMS-windows.txt`.
- **Expanded standalone integration tests (`tests/*_tests.rs`, 91 → 103 tests):**
  - `tests/types_tests.rs` (5 → 7): added `resolve_settings_path` macOS/Windows/Linux fallback tests and CRLF/`remove_unused_css` default `false` persistence checks.
  - `tests/i18n_tests.rs` (5 → 7): added Windows UTF-16 locale / multi-sz parsing and candidate priority/fallback tests.
  - `tests/app_tests.rs` (14 → 17): extended asset hygiene/version sync checks (`nuflow.iss`, `build.rs`, `build-windows.ps1`, multi-res `assets/icon.ico`, `Cargo.lock` & `package-lock.json` root versions) and added `display_file_name`, compact log edge-case, and zero-byte summary tests.
  - `tests/pipeline_tests.rs` (15 → 17): added Windows backslash traversal / drive-letter rejection and CRLF OPF/XHTML/CSS + Windows junk end-to-end tests.
  - `tests/resources_tests.rs` (17 → 18): added Windows backslash `is_os_artifact` and false-positive checks.
  - `tests/css_cleanup_tests.rs` (10 → 11): added CRLF stylesheet & media-query unused CSS cleanup test.
  - `tests/html_cleanup_tests.rs` (13 → 14): added CRLF `strip_img_alt` & `transform_html` test.

### Changed
- **Multi-platform CI & 4-job release workflows (`.github/workflows/ci.yml`, `.github/workflows/release.yml`, `scripts/check-version-sync.sh`):**
  - Added `rust-windows` (`windows-latest`) job to `ci.yml` (`cargo check/test/clippy --locked`, PowerShell AST parse check on `scripts/build-windows.ps1`, and Windows packaging file presence checks) alongside `rust-macos` and `preview-web`.
  - Upgraded `release.yml` to a 4-job pipeline (`validate` → `build-macos` + `build-windows` → `publish-release`) using `actions/upload-artifact@v7`, `actions/download-artifact@v8`, and least-privilege `contents: write` on `publish-release`; attaches all 3 ad-hoc signed macOS DMGs, Windows Setup `.exe`, Windows portable `.zip`, unified `SHA256SUMS.txt`, and per-file `.sha256` checksums with Gatekeeper & SmartScreen notes.
  - Extended `scripts/check-version-sync.sh` to enforce `installer/windows/nuflow.iss` `#define AppVersion` and verify presence of `build.rs`, `assets/icon.ico`, and `scripts/build-windows.ps1`.
- **Version bump to `0.10.0` (`Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `scripts/build-universal.sh`, `installer/windows/nuflow.iss`, `assets/dmg_background.png`, docs & `.preview/`):** bumped version from `0.9.17` to `0.10.0` (`CFBundleVersion` `27`), updated `Cargo.toml` description to include Windows, regenerated `assets/dmg_background.png` (`E-Ink Edition for macOS · v0.10.0`), updated all 4 `.md` docs, and updated `.preview/` (`nuflow-epub-optimizer-v0.10.0-src.zip`, including `build.rs`, `scripts/build-windows.ps1`, `installer/windows/nuflow.iss`, and `assets/icon.ico`).

### Fixed
- **CI green on macOS + Windows (PR #17):** switched the eframe renderer from the default `wgpu` to `glow` (OpenGL) because `wgpu-hal` fails to compile on Windows with two `windows` crate versions (0.58/0.62) in `Cargo.lock`; fixed `parse_utf16_multi_sz` appending a trailing NUL string to the Windows locale list; POSIX-absolute `XDG_CONFIG_HOME` paths are now treated as absolute on any host; `cargo fmt` applied across the 0.10.0 code; stale test expectations updated after log-label renames.

---

## [0.9.17] - 2026-12-19

### Changed
- **Version bump to `0.9.17` (`Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `scripts/build-universal.sh`, docs, `.preview/` & `assets/dmg_background.png`):** bumped release version from `0.9.16` to `0.9.17` (`CFBundleVersion` `26`), updated DMG packaging targets (`Nuflow-0.9.17-{universal,apple-silicon,intel}.dmg`), `README.md`, `USER_GUIDE.md`, `SKILL.md`, and the `.preview/` UI & source archive (`nuflow-epub-optimizer-v0.9.17-src.zip`), regenerated the `660×440` Bitter Pro E-Ink DMG banner to display `E-Ink Edition for macOS · v0.9.17`, and extended `scripts/check-version-sync.sh` to verify `Cargo.lock` and `package-lock.json` root version parity.

---

## [0.9.16] - 2026-12-19

### Changed
- **Version bump to `0.9.16` (`Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `scripts/build-universal.sh`, docs, `.preview/` & `assets/dmg_background.png`):** bumped release version from `0.9.15` to `0.9.16` (`CFBundleVersion` `25`), synchronized DMG packaging targets (`Nuflow-0.9.16-{universal,apple-silicon,intel}.dmg`), `README.md`, `USER_GUIDE.md`, `SKILL.md`, the `.preview/` UI and source archive (`nuflow-epub-optimizer-v0.9.16-src.zip`), and regenerated the `660×440` Bitter Pro E-Ink DMG banner to display `E-Ink Edition for macOS · v0.9.16`.
- **Repository & CI hardening:** fixed the README clone URL (`RustedNewfie/Nuflow`), committed `Cargo.lock` and `package-lock.json` for reproducible builds, added `rust-version = "1.92"` (required by `muda 0.22`), `repository`, and `[profile.release]` (`lto = true`, `codegen-units = 1`, `strip = true`) to `Cargo.toml`, added Dependabot (Cargo, npm, GitHub Actions), CI concurrency with Cargo caching and `--locked` builds (and aligned `ci.yml` indentation), refreshed stale `metadata.json`, and fixed pre-existing `cargo fmt` and Clippy findings (unused import, `field_reassign_with_default`) so the full macOS + preview CI passes.
- **CSS cleanup modularization (`src/css_cleanup.rs` → `src/css_cleanup/{fonts,layout,unused,shared}.rs`):** split the 1412-line module into embedded-font removal, unsupported-layout stripping, unused-CSS cleanup, and shared helpers behind a facade re-exporting the same public API, with no behavior changes.

- **Dependency updates (Dependabot, all merged with green CI):** eframe/egui `0.29.1` → `0.38.1` (GUI migrated to the 0.38 API: `CornerRadius`, `App::ui`, `Arc<FontData>`), zip `2.6.1` → `9.9.0` (`ZipFile::name()` now returns `Result`), quick-xml `0.37.5` → `0.41.0` (removes the O(N²) attribute iteration in `BytesStart::attributes()`; `unescape_value()` replaced with `normalized_value()`), muda `0.15.3` → `0.22.2` (menu handler now `Option<Arc<dyn Fn>>`; requires Rust 1.92), rfd `0.15.4` → `0.18.0`, vite `6.4.6` → `8.4.4` with @vitejs/plugin-react `4.7.0` → `6.3.1`, typescript `5.9.3` → `7.0.2`, lucide-react `0.475.0` → `1.93.0`, and GitHub Actions `actions/checkout` / `actions/setup-node` v4 → v7.

### Added
- **On-demand macOS GitHub Release workflow (`.github/workflows/release.yml`):** triggered manually via **Actions → Release (macOS DMGs) → Run workflow** (with optional `draft` and `prerelease` booleans) or on pushing a matching `v<version>` tag; verifies `check-version-sync.sh`, tag/release non-collision, `cargo fmt --check`, `cargo check --locked --all-targets`, `cargo test --locked`, and `cargo clippy --locked --all-targets -- -D warnings`, builds all three ad-hoc signed installers (`Nuflow-<version>-{universal,apple-silicon,intel}.dmg`) via `scripts/build-universal.sh`, generates & verifies `SHA256SUMS.txt` plus per-DMG `*.dmg.sha256` checksums, and creates the GitHub Release with extracted `CHANGELOG.md` notes and Gatekeeper install instructions.

## [0.9.15] - 2026-12-19

### Changed
- **Safe incremental modularization (`src/app/`, `src/pipeline/`, public API preserved):**
  - Split `src/app.rs` into `src/app/{mod,console,theme,flags,dialogs,worker}.rs`, unifying Preview and Convert loops inside `spawn_batch_worker` with consistent metadata byte accumulation and reusing theme-aware `log_line_color` in Settings status/validation messages.
  - Split `src/pipeline.rs` into `src/pipeline/{mod,validator}.rs`, keeping `process` and `validate` re-exported at the same public module path.
- **Removed redundant console Copy button (`src/app/mod.rs`, `src/i18n/extra.rs`, `tests/`, `.preview/`):** removed the **Copy** / **Copied** button, `log_copied_at` timer, and now-unused `copy_log_label` / `copied_log_label` helpers while keeping the console output selectable and copyable via mouse drag-selection, context menu, and keyboard shortcuts (`Cmd+A` / `Cmd+C`).
- **Complete 44-language localization parity (`src/i18n/extra.rs`, `src/i18n/mod.rs`, `src/types.rs`):**
  - Added exhaustive 44-language helpers in `src/i18n/extra.rs` for `theme_light_label`, `theme_dark_label`, `appearance_heading`, `appearance_desc`, `section_standard_optimizations`, `section_experimental_features`, `label_max_size`, `label_quality_short`, `label_icons_credit`, `chk_remove_unused_css`, `tooltip_remove_unused_css`, `log_os_artifacts_removed`, `log_unused_css_rules_removed`, `log_unused_stylesheets_removed`, and `format_batch_summary` (including localized net-growth wording when an output EPUB grows larger than its source).
  - Delegated `AppTheme::label` to `lang.theme_light_label()` / `lang.theme_dark_label()`.
- **Dead code & stale asset cleanup (`assets/`, `src/i18n/`, `src/resources.rs`):**
  - Deleted obsolete `assets/ARCTICONS-LICENSE.txt` left over from before v0.9.13 switched to Lucide Icons.
  - Removed unused `Language::flag_emoji` and 4 unused `Translations` fields (`log_saved_pct`, `log_image_report`, `log_no_text_issues`, `log_validated`), slimming all 44 `src/i18n/<lang>.rs` files from 106 to 102 fields.
  - Replaced both `.unwrap()` calls in `src/resources.rs` with safe `let Some(...) = ... else { ... }` guards.
- **Single default app icon (`assets/icon.png`, `src/types.rs`, `src/app/`, `tests/`, docs & `.preview/`):** removed the two additional app icon variants (`assets/icon_woodcut_halftone.png`, `assets/icon_minimal_silhouette.png`) and the duplicate `assets/icon_lineart_squircle.png`, keeping only the default 512×512 `assets/icon.png`; removed `AppIconChoice`, `AppPrefs::app_icon`, extra icon textures, and the **App Icon Style** picker from **Settings** (legacy `app_icon=` entries in existing `settings.cfg` files are safely ignored).
- **Updated E-Ink `.dmg` installer background theme (`assets/dmg_background.png`):** regenerated the `660×440` Bitter Pro header banner in `assets/dmg_background.png` to display `E-Ink Edition for macOS · v0.9.15`.
- **Dynamic DMG version & version bump to `0.9.15` (`Cargo.toml`, `package.json`, `scripts/build-universal.sh`, docs & `.preview/`):** updated `scripts/build-universal.sh` to read `version` dynamically from `Cargo.toml`, bumped release version from `0.9.14` to `0.9.15` (`CFBundleVersion` `24`), and synchronized DMG packaging targets (`Nuflow-0.9.15-{universal,apple-silicon,intel}.dmg`), `README.md`, `USER_GUIDE.md`, `SKILL.md`, and the `.preview/` UI and source archive (`nuflow-epub-optimizer-v0.9.15-src.zip`).

### Added
- **EPUB cleanup improvements borrowed from `epubkit` (`src/resources.rs`, `src/css_cleanup.rs`, `src/pipeline/mod.rs`, `src/types.rs`, `src/app/`, `src/i18n/extra.rs`, `.preview/`):**
  - **Automatic OS junk scrubbing (always ON):** added `resources::is_os_artifact` and `resources::remove_os_artifacts` to automatically strip `__MACOSX/` directories & children, `.DS_Store`, AppleDouble `._*` files (`len > 2`), `Thumbs.db`, and `desktop.ini` (case-insensitive) plus any stray OPF manifest items pointing to them immediately after reading the archive (before image decoding so corrupt AppleDouble files like `._cover.png` are never parsed).
  - **Opt-in unused CSS cleanup (Experimental Features, OFF by default):** added `css_cleanup::UnusedCssStats` and `css_cleanup::remove_unused_css` plus the localized **Remove unused CSS rules & stylesheets** checkbox and tooltip in the right-hand **EXPERIMENTAL FEATURES** card (keeping the 2-column layout). Pass 1 removes unreferenced `.css` files (following `<link rel="...stylesheet...">`, `<?xml-stylesheet?>`, and `@import` chains via BFS; cleaning OPF manifest items) and Pass 2 prunes unused `.class`/`#id` rules across `.css` and inline HTML/SVG `<style>` blocks using UTF-8-safe scanning while preserving `@font-face`, `@page`, `@keyframes`, `*`, `html`, `body`, `:root`, bare element rules, `[class]`/`[id]`, escapes, and `:not()`/`:is()`/`:where()`/`:has()`. Fails closed immediately if any `.js` file or `<script>` tag exists (and skips file deletion if unresolvable stylesheet links exist).
  - **Localized compact log metrics:** added `Stats::{os_artifacts_removed, unused_css_rules_removed, unused_stylesheets_removed}` and `format_compact_log_lines_localized` (keeping backward-compatible `format_compact_log_lines`) to report non-zero counts in all 44 languages.
- **GitHub Actions CI & version-sync verification (`.github/workflows/ci.yml`, `scripts/check-version-sync.sh`):** added macOS CI checks (`cargo fmt --check`, `cargo check --all-targets`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `bash -n`, and `./scripts/check-version-sync.sh`) plus an Ubuntu web preview job (`npm ci && npm run lint && npm run build`).
- **Expanded standalone integration tests (`tests/*_tests.rs`, 78 → 91 tests):**
  - `tests/app_tests.rs` (11 → 14): fixed stale 4-argument `apply_and_save_settings` calls, and added tests for net-growth / localized batch summaries (`format_summary_log_line_localized`), non-zero OS junk & unused CSS compact console output, stale-asset hygiene, and `Cargo.toml` ↔ `package.json` version sync.
  - `tests/i18n_tests.rs` (4 → 5): updated for 102 `Translations` fields (without `flag_emoji`) and added exhaustive 44-language assertions for all `src/i18n/extra.rs` helpers (including the 5 new OS junk / unused CSS strings), `AppTheme::label`, and savings vs. net-growth batch summaries.
  - `tests/css_cleanup_tests.rs` (6 → 10): added coverage for nested single/double-quoted inline `style` font removal, generic font-family preservation, `META-INF/encryption.xml` relative path fallback, unreferenced stylesheet pruning (`@import` chaining & `<?xml-stylesheet?>`), UTF-8/protected unused CSS rule pruning, quoted braces/escaped quotes, and `<script>`/`.js`/unresolvable-link fail-closed guards.
  - `tests/resources_tests.rs` (15 → 17): added unit tests for `is_os_artifact` (macOS/Windows case-insensitive matching) and `remove_os_artifacts` (archive entry + OPF manifest cleanup).
  - `tests/pipeline_tests.rs` (12 → 15): added tests for corrupt ZIP rejection, missing OPF rejection, non-destructive existing-output refusal, animated GIF first-frame preservation (verified 2×2 2-frame GIF89a fixture), and end-to-end auto OS junk scrubbing (including corrupt `._cover.png`) + opt-in `remove_unused_css: true`.

---

## [0.9.14] - 2026-12-18

### Changed
- **Compact, filename-only, selectable & copyable console output (`src/app.rs`, `src/i18n/mod.rs`, `tests/app_tests.rs`, `.preview/`):**
  - Replaced non-selectable per-line `ui.label`/`ui.colored_label` log widgets with a read-only selectable `egui::TextEdit::multiline` backed by `build_log_layout_job` (preserving Light/Dark Success green, Error red, and Info text colors with `Cmd+A` / `Cmd+C` / drag-selection support) plus a localized one-click **Copy** / **Copied** (`ctx.copy_text`) button on the console card.
  - Fixed `egui 0.29` `TextEdit::layouter` closure signature from `&dyn egui::TextBuffer` to `&str` (`|ui: &egui::Ui, _text: &str, wrap_width: f32|`) to eliminate compilation error `E0631`.
  - Added final batch conversion efficiency summary log line (`<success> out of <total> successfully converted - Saved <saved MB> (<% saved>)`) with bold `BitterBold` highlighting on both Preview and Convert via `format_summary_log_line`.
  - Updated worker log formatting (`format_compact_log_lines`, `display_file_name`) to print only the EPUB filename instead of the full directory path, show `orig→new MB (% saved)` in bold (`BitterBold` via `LogLine::bold_range`) for both Preview and Convert, omit all zero-count metrics, and emit the detail line only when `Stats::details` is non-empty.
- **Red About panel heart (`src/app.rs`, `tests/app_tests.rs`, `.preview/`):** added `made_with_layout_job` (`ABOUT_HEART_COLOR` `#DC2626`) to render the heart glyph in `tr.label_made_with` in crisp crimson red instead of monochrome black/white across all 44 languages, verified across all 44 languages in `tests/app_tests.rs` and updated in `.preview/src/components/AboutModal.tsx`.
- **Clean warning-free DMG packaging with modern `diskutil eject` (`scripts/build-universal.sh`):** added an `hdiutil_clean` execution wrapper that filters macOS 15+/27+ `is deprecated` stderr advisory notices while preserving actual failures, combined with modern `diskutil eject` / `diskutil unmountDisk` volume ejection, eliminating deprecation warnings and avoiding DiskImages `error code 156` (`ENOTSUP`) caused by unsupported `diskutil image create from --format UDRW` when staging HFS+ AppleScript Finder layouts.
- **Updated E-Ink `.dmg` installer background theme (`assets/dmg_background.png`):** regenerated the `660×440` Bitter Pro header banner in `assets/dmg_background.png` to display `E-Ink Edition for macOS · v0.9.14` instead of the stale `v0.9.12` label.
- **Version bump to `0.9.14` (`Cargo.toml`, `package.json`, `scripts/build-universal.sh`, docs & `.preview/`):** bumped release version from `0.9.13` to `0.9.14` (`CFBundleVersion` `23`) after confirming clean macOS `v0.9.13` release compilation and packaging (`Nuflow-0.9.13-universal.dmg`, `Nuflow-0.9.13-apple-silicon.dmg`, `Nuflow-0.9.13-intel.dmg`); updated DMG packaging targets (`Nuflow-0.9.14-{universal,apple-silicon,intel}.dmg`), `README.md`, `USER_GUIDE.md`, `SKILL.md`, and the `.preview/` UI and source archive (`nuflow-epub-optimizer-v0.9.14-src.zip`).

### Added
- **Expanded standalone integration test suite (`tests/*_tests.rs`, 51 → 78 tests):** closed remaining edge-case coverage gaps across 8 standalone suites without altering runtime logic beyond the console log UX update:
  - `tests/types_tests.rs` (2 → 5): added `OutputFormat` metadata & path matching checks, `AppTheme`/`AppIconChoice` alias keys & localized labels, `Stats::report()`/`Settings::default()` invariants, and partial/commented `settings.cfg` fallback.
  - `tests/imaging_tests.rs` (4 → 7): added `is_convertible_image` extension checks, case-only filename normalization, `limits: None` + `grayscale: true` + non-image skipping, lossy WebP, clamped JPEG quality, and corrupt image error handling.
  - `tests/html_cleanup_tests.rs` (9 → 13): added `is_html_file`, CDATA/`<style>`/`<image>` skipping, unquoted/boolean/`alt`-only stripping, all 6 unclosed entities (`&amp`/`&lt`/`&gt`/`&quot`/`&apos`/`&nbsp`) + tag-attribute protection, `<script>`/`<style>` preservation without prefix false positives, and full category sweeps across all 5 invisible chars, 7 ligatures, tabs, and `U+00A0`.
  - `tests/css_cleanup_tests.rs` (3 → 6): added `is_font_file`/`is_css_file` checks, no-font no-op behavior, partial `META-INF/encryption.xml` retention for non-font entries, SVG `<style>` font cleanup, nested `@media` + `sticky`/`absolute` vs `position: relative` retention, and quoted brace preservation (`content: "{flex}"`).
  - `tests/resources_tests.rs` (11 → 15): added `resolve()` container boundary rejections (external schemes, traversal escaping root across 0, 1, and 2-level base paths, malformed `%`, and empty path segments), archive-root relative path resolution (`../../file.png` from 2-level directories), empty segments guard in `src/resources.rs`, query + `#fragment` preservation on rewrite, `.js`/unresolved-cover fail-closed safety guards, `nav` & `cover`-name protection, and multi-rendition OPF / `<spine toc>` ID / `img_added_*` collision avoidance.
  - `tests/pipeline_tests.rs` (9 → 12): added `process()` with `limits: None` + experimental repair/clean stats, UTF-8 BOM + SVG/SMIL/inline-`<script>` validation, and rejection of `< 3`-entry ZIPs, wrong XML root elements, mismatched image MIME types, and unsafe ZIP traversal paths.
  - `tests/i18n_tests.rs` (2 → 4): added 44-language uniqueness & heart-glyph checks and locale alias/whitespace/`AppleLanguages` edge cases.
  - `tests/app_tests.rs` (6 → 11): added `open_settings()` unsaved-edit discard & `lang_override: None` auto-language reset, uppercase `.EPUB` + missing-path queue order handling, `made_with_layout_job` section-color & `load_app_icon_data` invariants, compact filename-only console log, and conversion efficiency summary line verification.

---

## [0.9.13] - 2026-12-17

### Changed
- **Lucide icon pack integration (`assets/icons/*.png`, `assets/LUCIDE-LICENSE.txt`, `src/app.rs`):** replaced the Arcticons line set with 17 pixel-crisp 64×64 monochrome Lucide icons (`Settings`, `Info`, `FileText`, `Plus`, `Trash2`, `Image`, `Scaling`, `Type`, `LayoutGrid`, `Sparkles`, `FolderOpen`, `Eye`, `Zap`, `Languages`, `BookOpen`, `Sliders`, `Sparkles`) rendered with `rsvg-convert` from Lucide SVG definitions, bundled with ISC licensing and attribution in the About dialog.
- **Bitter Pro typography hierarchy (`assets/BitterPro-Bold.ttf`, `assets/BitterPro-Regular.ttf`, `src/app.rs`):** bundled `BitterPro-Bold.ttf` alongside `BitterPro-Regular.ttf`, establishing a clear E-Ink typography hierarchy where window headings, card headers (`STANDARD OPTIMIZATIONS`, `EXPERIMENTAL FEATURES`), queue count, and primary CTA buttons use bold Bitter, body labels use regular Bitter, and queue filenames, formats (`WebP`, `JPEG`, `PNG`), and dimensions use monospace with DejaVuSans Unicode fallback.
- **Mockup screenshot-matched E-Ink layout & colors (`src/app.rs`):**
  - High-contrast pure `#000000` ink and `#FFFFFF` paper with zero rounding and crisp 1px borders.
  - Solid inverted primary action buttons (**Add EPUB files…** and **Convert, validate & save**) with white text & white Lucide icons.
  - Secondary outline buttons (**Settings**, **About**, **Clear all**, **Preview (dry run)**, and output folder) with `#E8E8E8` hover fill and 1px ink border.
  - Format selector with solid black inverted toggle button for the active format.
  - Compact single-line dimensions and quality controls (`Max size: [800] × [1280] px · Quality: 80`).
  - Scrollable queue rows with `FileText` icon, monospace numbered book name, and square framed `[ × ]` remove buttons.
  - Two-column card layout with `Sliders` icon on the left (`STANDARD OPTIMIZATIONS`) and `Sparkles` icon on the right (`EXPERIMENTAL FEATURES`).

### Fixed
- **`egui 0.29` compilation & `clippy` warning fixes (`src/app.rs`):** replaced invalid `Slider::integer_rounding()` with `.step_by(1.0).max_decimals(0)`, added explicit `_f32` suffixes (`1.0_f32`) to all `egui::Stroke::new(...)` calls in `format_toggle_button` and queue remove buttons to eliminate `float_literal_f32_fallback` warnings, removed unused icon struct fields/helper (`icon_button`), fixed `E0382` borrow-after-move on `dim_result` via `.as_ref().ok().copied()`, and kept the busy spinner outside `add_enabled_ui(!self.busy, ...)`.
- **Expanded tests & synced `.md`/`.preview` (`tests/app_tests.rs`, `.preview/`):** verified `BitterPro-Regular.ttf`, `BitterPro-Bold.ttf`, `LUCIDE-LICENSE.txt` (ISC), and all 17 Lucide icons in `app_tests.rs`; bumped version to `0.9.13` (`CFBundleVersion` `22` in `scripts/build-universal.sh`) and updated `Cargo.toml`, `package.json`, `README.md`, `USER_GUIDE.md`, `SKILL.md`, and `.preview/` (`nuflow-epub-optimizer-v0.9.13-src.zip`).

---

## [0.9.12] - 2026-12-17

### Changed
- **E-Ink Bitter slab-serif typography (`assets/BitterPro-Regular.ttf`, `src/app.rs`, `assets/FONT-LICENSE.txt`, `assets/dmg_background.png`):** replaced `DejaVuSerif.ttf` with bundled static `BitterPro-Regular.ttf` (`SIL Open Font License 1.1`, 231 KB, weight 400, Extended Latin + Cyrillic) as the primary `FontFamily::Proportional` E-Ink UI font while retaining `assets/DejaVuSans.ttf` as the silent glyph fallback and monospace font across all 44 languages; regenerated the `660×440` E-Ink `.dmg` installer background (`assets/dmg_background.png`) using Bitter Pro typography.
- **Redesigned drop-zone & queue card (`src/app.rs`):** framed the top instructions, **Add EPUB files…**, **Clear all**, and right-aligned queue counter inside a unified E-Ink card with active drag-over border/tint feedback and numbered, truncatable book rows (`1. <book>.epub`) with full-path hover tooltips.
- **Image options promoted to Left Column (`src/app.rs`):** moved **Remove duplicate images**, **Remove unreferenced images**, and **Convert images to 4-level E-Ink grayscale** out of the right-hand **Experimental Features** column into the left **Image & Standard Optimizations** column (remaining unchecked by default) to balance both columns cleanly.

### Fixed
- **Missing scrollbar / hidden books beyond 4 queued EPUBs (`src/app.rs`):** enabled solid non-floating scrollbars globally (`style.spacing.scroll.floating = false`, `bar_width = 10.0`), raised the queue scroll area height to `108 px` with `ScrollBarVisibility::AlwaysVisible` whenever more than 4 books are queued, and anchored per-row `×` remove buttons cleanly inside `right_to_left` layout bounds so queued books `5+` are always scrollable and reachable; increased initial viewport height to `960 × 800`.
- **Faint double-dimmed disabled button icons (`src/app.rs`):** removed the redundant `gamma_multiply(0.45)` inside `icon_tint` so `ui.add_enabled(false, ...)` dims icons evenly alongside disabled button labels (**Clear all**, **Preview**, etc.).
- **Expanded tests & synced `.md`/`.preview` (`tests/app_tests.rs`, `.preview/`):** verified `BitterPro-Regular.ttf`, `FONT-LICENSE.txt` (`SIL Open Font License`), and queuing `> 4` EPUBs cleanly in `app_tests.rs`; bumped version to `0.9.12` (`CFBundleVersion` `21` in `scripts/build-universal.sh`) and updated `Cargo.toml`, `package.json`, `README.md`, `USER_GUIDE.md`, `SKILL.md`, and `.preview/` (`nuflow-epub-optimizer-v0.9.12-src.zip`).

---

## [0.9.11] - 2026-12-17

### Fixed
- **Invisible hover text & missing bold `heading_experimental` heading (`src/app.rs`):** kept `widgets.hovered.fg_stroke` and `widgets.active.fg_stroke` set to high-contrast `ink` (`#000000` Light / `#FFFFFF` Dark) with subtle monochrome hover fill (`#E8E8E8` / `#262626`) and `2px` `ink` hover stroke in `eink_visuals`, resolving both invisible white-on-white widget labels on hover and the invisible `ui.strong(tr.heading_experimental)` heading above the right column.
- **Invisible quality slider rail track (`src/app.rs`):** set `widgets.inactive.bg_fill` to high-contrast E-Ink track gray (`#D8D8D8` Light / `#484848` Dark) while keeping `inactive.weak_bg_fill` on `bg`, restoring a clearly visible horizontal slider bar beside the quality input.
- **Nearly invisible disabled primary CTA button (`src/app.rs`):** removed the redundant `.gamma_multiply(0.45)` in `primary_icon_button` so `ui.add_enabled(false, ...)` dims **Convert, validate & save** cleanly once to match **Preview**.
- **Misaligned right-column options, clipped text & stretched `Use default` button (`src/app.rs`):** added a matching Arcticons icon (`book`) to **Repair unclosed HTML entities**, aligned all checkboxes and inputs in both columns on a consistent `15px` icon gutter, wrapped **Use default** in `ui.horizontal` so `ui.columns(2, ...)` no longer stretches it across the entire card, enabled `egui::TextWrapMode::Wrap` inside option rows, matched card heights (`355.0`), and widened the initial window to `960 × 760`.

### Changed
- **Expanded contrast regression tests (`tests/app_tests.rs`):** added Light and Dark assertions verifying `widgets.hovered.fg_stroke.color != panel_fill`, `widgets.active.fg_stroke.color != panel_fill`, and `widgets.inactive.bg_fill != panel_fill`.
- Bumped version to `0.9.11` (`CFBundleVersion` `20` in `scripts/build-universal.sh`) and synchronized `Cargo.toml`, `package.json`, `README.md`, `USER_GUIDE.md`, `SKILL.md`, and `.preview/` (`nuflow-epub-optimizer-v0.9.11-src.zip`).

---

## [0.9.10] - 2026-12-17

### Fixed
- **Active & selected control contrast in E-Ink themes (`src/app.rs`):** fixed black-on-black selected `selectable_label` buttons in Settings and main format selectors by setting `visuals.override_text_color = None`, configuring `weak_bg_fill` across all five `WidgetVisuals` states (`noninteractive`, `inactive`, `hovered`, `active`, `open`), zeroing widget expansion and window/popup shadows, converting `primary_icon_button`'s `RichText` to `WidgetText` via `.into()` for `egui::Button::opt_image_and_text`, and framing Settings icon thumbnails with `ImageButton::new(img).frame(false)` inside crisp bordered cards so no gray border artifacts appear.

### Changed
- **Authentic E-Ink desktop mockup layout (`src/app.rs`):** aligned the Rust GUI with the E-Ink mockup using a `2-column` `eink_card_frame` layout (Standard Optimizations on the left, Experimental Features on the right), solid inverted primary CTA buttons (`primary_icon_button` for **Add EPUB files…**, **Convert, validate & save**, and **Save as default**), an active framed app icon in the header, uniform 3-column icon cards in Settings, and an `880 × 760` initial viewport.
- **E-Ink serif UI typography (`assets/DejaVuSerif.ttf`, `src/app.rs`, `assets/FONT-LICENSE.txt`):** bundled `assets/DejaVuSerif.ttf` (372 KB) as the primary `FontFamily::Proportional` E-Ink font, retaining `assets/DejaVuSans.ttf` as fallback and monospace glyph coverage across all 44 languages.
- **Default App Icon switched to Option 1 (`src/types.rs`, `assets/icon.png`):** set `AppIconChoice::LineArtSquircle` (**Option 1: Modern Line-Art Squircle**) as `#[default]` and copied `assets/icon_lineart_squircle.png` to `assets/icon.png` for `Nuflow.app` packaging.
- **Tests & packaging (`tests/app_tests.rs`, `tests/types_tests.rs`, `scripts/build-universal.sh`, `assets/dmg_background.png`):** added a crisp monochrome `660×440` E-Ink `.dmg` Finder background (`assets/dmg_background.png`), updated `scripts/build-universal.sh` to generate native macOS `.icns` app/volume icons via `sips`/`iconutil`, position `Nuflow.app` and `Applications` inside bordered E-Ink drop zones (`osascript`), apply `.VolumeIcon.icns`, and updated integration tests to assert `DejaVuSerif.ttf`, `dmg_background.png`, Option 1 default icon parity, and `eink_visuals` Light/Dark active-contrast invariants.
- Bumped version to `0.9.10` (`CFBundleVersion` `19` in `scripts/build-universal.sh`) and synchronized `README.md`, `USER_GUIDE.md`, `SKILL.md`, and `.preview/` (`nuflow-epub-optimizer-v0.9.10-src.zip`).

---

## [0.9.9] - 2026-12-17

### Added
- **Selectable 3-style E-Ink App Icon (`types::AppIconChoice`, `src/app.rs`, `assets/`):** bundled all three custom 512×512 monochrome Newfoundland dog compressing books icons (`assets/icon_lineart_squircle.png`, `assets/icon_woodcut_halftone.png`, and `assets/icon_minimal_silhouette.png`) and added an **App Icon Style** picker in **Settings** with clickable 52×52 visual previews, live window/About icon switching (`ViewportCommand::Icon`), and `settings.cfg` persistence (`app_icon=...`).
- **Default Option 2 Woodcut icon (`assets/icon.png`):** set **Option 2 (`WoodcutHalftone`)** as the `AppIconChoice` default and updated `assets/icon.png` to `icon_woodcut_halftone.png` for `Nuflow.app` packaging.

- **132-book 44-language open-source EPUB test corpus (`tests/corpus/`, `tests/corpus_tests.rs`, `scripts/generate-corpus.py`):** added 3 Public Domain / CC0 EPUB test fixtures per supported language (132 books total) with `CORPUS.md`, `LICENSE-CORPUS.md`, and 5 end-to-end corpus integration tests (**51 tests total**).

### Changed
- **Clean Rust repository layout at project root:** moved `Cargo.toml`, `src/`, `tests/`, `assets/`, `scripts/`, `LICENSE`, and documentation `.md` files directly to the repository root, keeping the optional AI Studio web preview isolated in `.preview/`.
- **Expanded app & preference tests (`tests/app_tests.rs`, `tests/types_tests.rs`):** verified all 3 bundled 512×512 app icon styles, Option 2 default parity with `assets/icon.png`, and `AppIconChoice` save/load fallback behavior.
- Bumped version to `0.9.9` (`CFBundleVersion` `18` in `scripts/build-universal.sh`) and updated `README.md`, `USER_GUIDE.md`, and `SKILL.md`.

### Fixed
- **Corpus EPUB embedded font completeness (`scripts/generate-corpus.py`, `tests/corpus/`, `tests/corpus_tests.rs`):** generated and bundled a minimal valid CC0 TrueType font (`OEBPS/fonts/dummy.ttf` + OPF manifest `<item id="font-dummy" .../>`) matching `@font-face` in `OEBPS/styles/style.css` across all 132 corpus EPUBs, and verified `stats.fonts_removed == 1` during 44-language `pipeline::process()` + `pipeline::validate()` corpus tests.
- **Clippy & `rustfmt` compliance (`src/app.rs`, `src/types.rs`, `tests/corpus_tests.rs`):** explicitly typed `egui::Stroke::new(1.0_f32, ...)` in `eink_visuals` (`float_literal_f32_fallback`), renamed `AppTheme::from_str` and `AppIconChoice::from_str` to `from_key` (`clippy::should_implement_trait`), and applied exact `cargo fmt` formatting across all modules and integration tests.

---

## [0.9.8] - 2026-12-16

### Added
- **E-Ink reader GUI redesign & dual themes (`app.rs` & `types.rs`):** designed an authentic high-contrast E-Ink desktop aesthetic with crisp 1px borders, zero rounding, and two selectable themes:
  - **Paper (Light)** *(default)*: pure `#FFFFFF` background, solid black (`#000000`) typography, borders, and buttons.
  - **Inverted (Dark)**: pure `#000000` background, pure white (`#FFFFFF`) typography, borders, and buttons.
  Includes instant live theme preview upon clicking, localized theme names (`AppTheme::label`), dynamic high-contrast worker log colors, and persistent storage in `settings.cfg` (`theme=light` / `theme=dark`).
- **E-Ink Newfoundland dog app icon (`assets/icon.png` & `build-universal.sh`):** created a custom 512×512 monochrome icon depicting a Newfoundland dog compressing a stack of books, embedded in binary tests and packaged into macOS `Nuflow.app/Contents/Resources/icon.png` with `CFBundleIconFile` configured in `Info.plist`.
- **Arcticons E-Ink monochrome GUI icons (`assets/icons/` & `app.rs`):** bundled 15 crisp 64×64 white-on-transparent PNG icons from **Arcticons** (`CC BY-SA 4.0`, attribution in `assets/ARCTICONS-LICENSE.txt` and About dialog) with theme-adaptive Light/Dark tinting across header, toolbar buttons, queued book items, format/resize/font/layout/cleanup rows, and Settings headings.
- **25 localized hover tooltips across all controls (`i18n` & `app.rs`):** added `tooltip_*` fields to `Translations` and wired `.on_hover_text` / `.on_disabled_hover_text` across queue actions, output formats (`WebP`, `JPEG`, `PNG`), Lossless WebP, quality slider, resize toggles/bounds, **Use default**, embedded font removal, every experimental cleanup toggle, output folder selection, **Preview**, **Convert**, and Settings language/persistence buttons.

### Changed
- **Self-explanatory UI, dialogs, and log wording across all 44 languages:** refined field labels, helper notes, Settings/About descriptions, and preview/conversion log wording across all 44 `src/i18n/<lang>.rs` modules for clarity without reading external docs.
- **Expanded i18n & asset tests (`tests/i18n_tests.rs`, `tests/app_tests.rs`, `tests/types_tests.rs`):** verified all 106 `Translations` fields across all 44 languages, verified all 15 bundled Arcticons PNG icons + `CC BY-SA 4.0` license, added 512×512 E-Ink app icon verification, and verified `AppTheme` persistence round-trip (**46 tests total**).
- **3-variant macOS `.dmg` packaging (`scripts/build-universal.sh`):** updated the build script to produce three compressed `.dmg` disk images in `dist/` (`Nuflow-0.9.8-universal.dmg`, `Nuflow-0.9.8-apple-silicon.dmg`, and `Nuflow-0.9.8-intel.dmg`), each bundling signed `Nuflow.app` (`CFBundleName` / `CFBundleDisplayName` = `Nuflow`) with app icon and an `Applications` shortcut.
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
