//! NF2 audit wave 1 (P1): NF2-01 CLI/gui feature, NF2-02 aggregate budgets,
//! NF2-03 binary-entry validation, NF2-04 fuzz seeds, NF2-16 XML depth cap.
mod common;

use common::{tiny_png, write_custom_epub};
use nuflow_epub_optimizer::{
    cli,
    errors::{error_code, ErrorCode},
    pipeline::validate,
    types::OutputFormat,
};
use std::io::Write;
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

const OPF_PNG: &[u8] = br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#;
const CH1: &[u8] =
    br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.png"/></body></html>"#;

fn write_book(path: &std::path::Path, img: &[u8]) {
    write_custom_epub(
        path,
        &[
            ("OEBPS/package.opf", OPF_PNG),
            ("OEBPS/ch1.xhtml", CH1),
            ("OEBPS/img/a.png", img),
        ],
    );
}

#[test]
fn nf2_03_validate_rejects_crc_corrupt_binary_entry() {
    let tmp = tempfile::tempdir().unwrap();
    let book = tmp.path().join("crc.epub");
    // Stored (uncompressed) image entry so a byte flip hits payload, not the
    // deflate stream: only the CRC-32 check can catch it (NF2-03).
    let img = tiny_png(9, 9, 9, 255);
    {
        let file = std::fs::File::create(&book).unwrap();
        let mut zip = ZipWriter::new(file);
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zip.start_file("mimetype", stored).unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        zip.start_file("META-INF/container.xml", stored).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        zip.start_file("OEBPS/package.opf", stored).unwrap();
        zip.write_all(OPF_PNG).unwrap();
        zip.start_file("OEBPS/ch1.xhtml", stored).unwrap();
        zip.write_all(CH1).unwrap();
        zip.start_file("OEBPS/img/a.png", stored).unwrap();
        zip.write_all(&img).unwrap();
        zip.finish().unwrap();
    }
    assert!(validate(&book, OutputFormat::Png).is_ok());
    // Flip a byte inside the stored PNG payload (IDAT area, past signature).
    let mut bytes = std::fs::read(&book).unwrap();
    let png_sig = [0x89u8, b'P', b'N', b'G'];
    let pos = bytes
        .windows(4)
        .rposition(|w| w == png_sig)
        .expect("png payload present");
    bytes[pos + 40] ^= 0xFF;
    std::fs::write(&book, &bytes).unwrap();
    let err = validate(&book, OutputFormat::Png).unwrap_err();
    assert!(
        format!("{err:#}").contains("CRC-32") || format!("{err:#}").contains("checksum"),
        "expected CRC failure, got {err:#}"
    );
    // NF2-09: typed code at the validate() boundary.
    assert_eq!(error_code(&err), Some(ErrorCode::ValidationFailed));
}

#[test]
fn nf2_03_validate_rejects_truncated_preserved_image() {
    let tmp = tempfile::tempdir().unwrap();
    // PNG signature + IHDR-ish bytes but no IEND: corrupt beyond the header.
    let mut img = tiny_png(1, 2, 3, 255);
    img.truncate(img.len() - 12);
    let book = tmp.path().join("trunc.epub");
    write_book(&book, &img);
    let err = validate(&book, OutputFormat::Png).unwrap_err();
    assert!(
        format!("{err:#}").contains("IEND"),
        "expected IEND failure, got {err:#}"
    );
}

#[test]
fn nf2_16_validate_rejects_excessive_xml_nesting() {
    let tmp = tempfile::tempdir().unwrap();
    let mut doc = String::from("<html xmlns=\"http://www.w3.org/1999/xhtml\"><body>");
    for _ in 0..600 {
        doc.push_str("<div>");
    }
    for _ in 0..600 {
        doc.push_str("</div>");
    }
    doc.push_str("</body></html>");
    let book = tmp.path().join("deep.epub");
    write_custom_epub(
        &book,
        &[
            ("OEBPS/package.opf", OPF_PNG),
            ("OEBPS/ch1.xhtml", doc.as_bytes()),
            ("OEBPS/img/a.png", &tiny_png(1, 1, 1, 255)),
        ],
    );
    let err = validate(&book, OutputFormat::Png).unwrap_err();
    assert!(
        format!("{err:#}").contains("nesting"),
        "expected depth failure, got {err:#}"
    );
}

#[test]
fn nf2_01_cli_parse_and_usage() {
    assert!(cli::wants_cli(&["optimize".into()]));
    assert!(cli::wants_cli(&["--help".into()]));
    assert!(!cli::wants_cli(&["book.epub".into()]));
    assert!(!cli::wants_cli(&[]));

    let opts = cli::parse_optimize(&[
        "--output".into(),
        "out".into(),
        "--format".into(),
        "webp".into(),
        "--quality".into(),
        "70".into(),
        "--lossless".into(),
        "--no-suffix".into(),
        "a.epub".into(),
        "b.epub".into(),
    ])
    .unwrap();
    assert_eq!(opts.output_dir, std::path::PathBuf::from("out"));
    assert_eq!(opts.settings.format, OutputFormat::Webp);
    assert!(opts.settings.lossless);
    assert!(!opts.settings.append_format_suffix);
    assert_eq!(opts.files.len(), 2);

    // Missing --output, unknown option, lossless JPEG: usage errors.
    assert!(cli::parse_optimize(&["a.epub".into()]).is_err());
    assert!(cli::parse_optimize(&[
        "--output".into(),
        "o".into(),
        "--bogus".into(),
        "a.epub".into()
    ])
    .is_err());
    assert!(cli::parse_optimize(&[
        "--output".into(),
        "o".into(),
        "--format".into(),
        "jpeg".into(),
        "--lossless".into(),
        "a.epub".into()
    ])
    .is_err());
    assert_eq!(cli::run(&["--help".into()]), 0);
    assert_eq!(cli::run(&["--version".into()]), 0);
}

#[test]
fn nf2_01_cli_optimize_end_to_end() {
    let tmp = tempfile::tempdir().unwrap();
    let book = tmp.path().join("book.epub");
    write_book(&book, &tiny_png(200, 10, 10, 255));
    let out_dir = tmp.path().join("out");
    std::fs::create_dir(&out_dir).unwrap();
    let code = cli::run(&[
        "optimize".into(),
        "--output".into(),
        out_dir.display().to_string(),
        "--format".into(),
        "png".into(),
        book.display().to_string(),
    ]);
    assert_eq!(code, 0);
    assert!(out_dir.join("book_png.epub").is_file());
    // Second run: output exists -> failure exit code, no overwrite.
    let code = cli::run(&[
        "optimize".into(),
        "--output".into(),
        out_dir.display().to_string(),
        "--format".into(),
        "png".into(),
        book.display().to_string(),
    ]);
    assert_eq!(code, 1);
}

#[test]
fn nf2_04_fuzz_seed_corpus_checked_in() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/corpus");
    for target in [
        "zip_entries",
        "opf_validate",
        "html_cleanup",
        "css_cleanup",
        "imaging_detect",
    ] {
        let dir = root.join(target);
        let seeds = std::fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("missing seed dir {}: {e}", dir.display()))
            .count();
        assert!(seeds >= 1, "no seeds for {target}");
    }
}
