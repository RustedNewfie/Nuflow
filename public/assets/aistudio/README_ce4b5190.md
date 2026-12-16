# EPUB WebP Optimizer

A macOS desktop GUI written in Rust with `eframe/egui`. Batch-convert EPUB images to WebP, resize oversized illustrations, preview resulting sizes, and save optimized copies without modifying originals.

> **v0.7.0 development release:** source changes and unit tests are included, but this environment has no Rust toolchain and could not run `cargo test`, `cargo check`, or a macOS GUI build. Do not publish as a verified production release until those checks pass.

## Features

- Batch file selection and drag-and-drop; Unicode filenames when encoded correctly in the ZIP.
- WebP lossy quality **80 by default**; optional lossless encoding.
- Proportional resize, defaults: **800 px max width** and **1280 px max height**. Smaller images are not resized.
- Destination folder chooser; output named `<book>_webp.epub`; never overwrite an existing file.
- Dry-run preview using the real conversion pipeline, reporting actual output size, percent saved, image counts, and experimental text-cleanup findings.
- Repackage with ZIP DEFLATE level 9, with first uncompressed `mimetype` entry.
- Basic structural validation of ZIP, container, OPF manifest, and WebP MIME types before saving.

### Experimental features (all disabled by default)

| Option | What it does |
|---|---|
| Repair messy HTML and normalize legacy OCR markup | Repairs selected malformed entities in text nodes. Not a complete HTML/OCR repair tool. |
| Remove invisible characters, noisy spacing and legacy ligatures | Independently select zero-width/BOM, soft hyphen, ligatures, repeated spaces/tabs, and NBSP. |
| Remove duplicate images | Compares resulting WebP bytes and redirects references using normalized EPUB-relative paths, then removes redundant files and exact OPF manifest items. |
| Remove unused images | Builds a conservative reference set from OPF resources and text documents; deletes only unreferenced WebP entries where paths are resolvable and no known ambiguity is detected. |
| Convert images to 4-level E-Ink grayscale | Quantizes to 0/85/170/255 gray levels before WebP encoding. Use **lossless WebP** to retain exactly four levels. |

**Removed in v0.7:** `Remove image metadata`. The image decoder and WebP re-encoder already discard typical EXIF/XMP metadata; the checkbox did not independently control this behavior.

## Improved image references in v0.7

New `src/resources.rs` replaces basename-based string substitution with path-aware rewriting:

1. Resolve resource URLs relative to their source document (`OPS/text/ch.xhtml` + `../images/a.jpg` -> `OPS/images/a.jpg`).
2. Decode percent-encoded UTF-8 filenames for lookup and re-encode rewritten URLs.
3. Preserve URL fragments and query suffixes.
4. Rewrite recognized `href`, `src`, `poster`, `xlink:href`, `data`, `srcset`, and quoted CSS `url()` references.
5. Remove OPF `<item>` elements by resolving their exact `href` against the OPF location, rather than matching basenames.
6. Protect EPUB3 `cover-image` resources, cover-named files, and resources with unresolved/ambiguous references where detectable.

**Safety limitations:** This is a stronger, *conservative* reference analysis, not a complete EPUB resource dependency graph. Unquoted CSS URLs, inline SVG styles, unusual URI encodings, remote references, EPUB2 cover metadata, scripts and malformed documents can still require manual review. Some uncertain cases cause removal to be skipped. A full XML/CSS parser and EPUBCheck integration are future work.

## Requirements and build

- macOS (Apple Silicon or Intel)
- Xcode Command Line Tools: `xcode-select --install`
- Stable Rust: https://rustup.rs

```sh
cd epub_webp_macos
cargo run --release
```

Optional application bundle:

```sh
cargo install cargo-bundle
cargo bundle --release
```

App signing and notarization are not configured.

## Usage

1. Drop or select EPUBs.
2. Choose lossy WebP quality or lossless encoding.
3. Set resize limits if needed.
4. Enable experimental options individually, if desired.
5. Select the output directory.
6. Click **Preview size savings and issues**. Preview can take as long as conversion.
7. Review the report and click **Convert and validate**.
8. Inspect covers, navigation, typography and images in your target EPUB reader.

## Unit tests (UT)

The `src/resources.rs` module contains **five unit tests** for:

- UTF-8 percent-decoding and Polish filename resolution.
- Relative paths with fragment identifiers.
- Same filename in different directories (no cross-directory substitution).
- Quoted CSS `url()` path rewriting.
- Deduplication with exact OPF manifest cleanup, plus unused image preservation of covers and referenced images.

Run:

```sh
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
```

**Current status: tests authored, not executed.** The execution environment lacked `cargo` and `rustc`. Test results must not be assumed green. Add integration fixtures and EPUBCheck before distribution.

### Recommended integration tests

- EPUB2 cover metadata and EPUB3 `cover-image`.
- CSS/SVG and `srcset` references, including unquoted CSS URLs.
- Relative paths with `../`, URL-encoded Polish names, fragments and query parameters.
- Duplicate basenames in different directories.
- Nested OPF paths and resources referenced by multiple chapters.
- XHTML parsing, malformed markup, and unrecognized references.
- Output EPUBCheck validation and opening in Apple Books / Calibre.

## Safety and known limitations

- Original files are never modified. Existing destination names are not overwritten.
- Animated GIFs lose animation (first frame only).
- Re-encoding strips image metadata automatically.
- Lossy WebP may not preserve four discrete gray levels.
- Some EPUB readers lack WebP support.
- DRM-protected EPUBs are unsupported.
- Structural validation is **not** official EPUBCheck conformance validation.
- Experimental removal should be verified on real books, especially those using CSS, SVG, legacy cover metadata, or unusual navigation.

## Repository structure

```text
epub_webp_macos/
├── Cargo.toml
├── README.md
├── SKILL.md
└── src/
    ├── main.rs         # GUI, image conversion, text cleanup, ZIP and validator
    └── resources.rs    # Path-aware resource analysis and unit tests
```

## Contributing and release checklist

1. Add minimal non-DRM regression fixtures and tests.
2. Run `cargo fmt`, `cargo test`, `cargo clippy` on macOS.
3. Run EPUBCheck on output and inspect with Apple Books and Calibre.
4. Verify original and optimized books are distinct and originals unchanged.
5. Add GitHub Actions CI, app signing/notarization, and a license before public distribution.

## License

Not yet licensed. Choose and add an explicit `LICENSE` file before publication as an open-source project.

## v0.8.1: functional-test fixes

- **GUI Polish characters:** bundle DejaVu Sans as an egui font with Latin Extended coverage. The bundled font resolves missing-glyph squares for Polish characters when the original filename is correctly encoded. DejaVu Sans is subject to its bundled license; see `assets/FONT-LICENSE.txt`.
- **Sigil OPF manifest:** reconcile WebP files and OPF items after conversion: update `media-type`, remove repeated image `href` entries, and insert missing WebP resources with unique generated IDs. This addresses reported missing/duplicate manifest warnings; full EPUBCheck validation remains recommended. Books with multiple OPF renditions or unusual XML namespaces still require testing.
- **Cleanup UI:** dependent text-cleanup categories are indented beneath their master checkbox and disabled when the parent is unchecked.
- **Folder drag-and-drop:** dropping a directory adds `.epub` files from that directory, **non-recursively**, sorted by filename, without duplicate additions. Subdirectories are not scanned.
- **Universal macOS:** integrated `scripts/build-universal.sh` and GitHub Actions workflow. Output is `dist/EPUB WebP Optimizer.app`, not a ZIP/DMG.
- **Unit tests:** added OPF reconciliation regression test to the existing 6 tests. The user previously confirmed 6/6 passing on v0.8; the new test and changes have **not yet been compiled or tested on macOS**.

Run `cargo test`, then convert a representative EPUB and inspect the output in Sigil. Run EPUBCheck where available. Verify `lipo -archs` shows `arm64 x86_64`.
