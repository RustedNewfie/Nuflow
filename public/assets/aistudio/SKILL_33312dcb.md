---
name: epub-webp-maintainer
description: maintain and extend the rust macos epub webp optimizer project; use for its gui, epub reference graph, image deduplication, unused resource detection, tests, validation, and documentation.
---
# EPUB WebP Optimizer maintenance

## Read first
Read `README.md`, `Cargo.toml`, `src/main.rs`, and `src/resources.rs` before making changes. The user speaks Polish; UI and repository documentation are in English. Always deliver complete source archive plus updated skill when requested.

## Product invariants
- Never modify original EPUBs or overwrite existing outputs.
- Preserve EPUB ZIP `mimetype` as first uncompressed member; DEFLATE level 9 for other entries.
- Default WebP lossy quality 80, optional lossless.
- Default max width 800px and max height 1280px, resize only when needed, keep aspect ratio.
- Preview must execute real conversion in temporary storage and report actual output size and issue counts.
- Experimental features default OFF and have no numeric prefixes in labels.
- Preserve Unicode filenames, cover metadata, navigation and relative references.
- Validate structural output before publishing; clearly distinguish from EPUBCheck.

## Current code architecture
- `src/main.rs`: `egui` GUI, worker thread, ZIP processing, image encoding, optional grayscale, OCR/text cleanup, OPF MIME rewriting, basic validator.
- `src/resources.rs`: percent-encoded UTF-8 URI resolution, relative URI rewriting, recognized XML/HTML/CSS references, duplicate WebP detection, conservative unused-image analysis, exact-path OPF manifest removal, and UTs.
- Experimental image metadata checkbox was removed in v0.7: WebP re-encoding already strips typical image metadata.

## Known gaps: prioritize correctness
- Resource parser uses regex for recognized quoted attributes and CSS `url()`; it is not a complete XML/CSS/EPUB dependency parser.
- Unquoted CSS URLs, inline style semantics, malformed XML, legacy EPUB2 cover metadata, script-generated paths, and external URI handling need stronger parsing.
- Fail closed on uncertain references: preserve images rather than risk losing book content.
- Cover-image properties and cover-named files are protected; extend to EPUB2 ID-based cover references and `guide` references.
- Deduplication compares bytes of post-conversion WebP; not visually identical images.
- Test original-to-WebP path rewrites before duplicate elimination, including percent-encoded names and duplicate basenames.

## UT and release workflow
1. Add focused tests for every regression; use synthetic non-DRM EPUB fixtures.
2. Run `cargo fmt`, `cargo check`, `cargo test`, `cargo clippy --all-targets -- -D warnings` with a real Rust toolchain. Never report success unless executed.
3. Run EPUBCheck and inspect representative output in Apple Books or Calibre.
4. Update README limitations and test status, then package the complete project.
5. Preserve this `SKILL.md` and synchronize its contents with any standalone Copilot skill package.

## Existing unit test coverage
`resources.rs`: Unicode percent-encoded paths; fragments and relative paths; duplicate basenames; CSS URL rewriting; duplicate resource/manifest cleanup; unused image and cover preservation. These tests are **authored but not executed** in the current environment (no `cargo` installed).

## Next work
Replace regex parsing with proper XHTML/XML/CSS parsing, build full dependency graph, protect all EPUB2/3 cover and navigation references, add EPUBCheck-based integration tests, macOS CI, and signed `.app` release pipeline.

## v0.8.1 user-reported regression fixes
- User confirmed v0.8 Universal build and 6/6 UT pass on macOS. Functional tests found Polish glyphs rendered as squares and Sigil warned about missing/duplicate OPF image manifest items.
- Bundled `assets/DejaVuSans.ttf` is registered with egui at startup for Polish Latin Extended glyphs. Keep its license in `assets/FONT-LICENSE.txt`.
- `resources::reconcile_manifest()` runs after image conversion, deduplication and OPF rewriting; it adds missing WebP manifest items, removes duplicate hrefs and fixes WebP MIME types. Add real Sigil/EPUBCheck fixtures to test this.
- Text cleanup child checkboxes are indented under the parent and disabled when off.
- Folder drag-and-drop adds immediate `.epub` children only, non-recursively; file selection and duplicate handling remain.
- Universal build scripts integrated, output `.app` only. Do not package ZIP or DMG from build script.
- New regression UT added; compile/test status of v0.8.1 is **unverified**. Verify on macOS, especially multi-OPF, legacy cover, and Polish filenames.
