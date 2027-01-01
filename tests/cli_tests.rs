//! Headless CLI tests (NF2-01): argument parsing, usage/version flags, and
//! end-to-end `optimize` invocation without the GUI feature.
mod common;

use common::{tiny_png, write_custom_epub};
use nuflow_epub_optimizer::{cli, types::OutputFormat};

const OPF_PNG: &[u8] = br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#;
const CH1: &[u8] =
    br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.png"/></body></html>"#;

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
    write_custom_epub(
        &book,
        &[
            ("OEBPS/package.opf", OPF_PNG),
            ("OEBPS/ch1.xhtml", CH1),
            ("OEBPS/img/a.png", &tiny_png(200, 10, 10, 255)),
        ],
    );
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
