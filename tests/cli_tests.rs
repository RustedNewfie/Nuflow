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

#[test]
fn cli_wants_cli_aliases_and_exit_codes() {
    for cmd in [
        "optimize",
        "--help",
        "-h",
        "help",
        "--version",
        "-V",
        "version",
    ] {
        assert!(
            cli::wants_cli(&[cmd.into()]),
            "expected wants_cli for {cmd}"
        );
    }
    assert!(!cli::wants_cli(&["--unknown".into()]));
    assert!(!cli::wants_cli(&["-o".into()]));
    assert!(!cli::wants_cli(&["book.epub".into()]));
    assert!(!cli::wants_cli(&[]));

    for ok_cmd in ["--help", "-h", "help", "--version", "-V", "version"] {
        assert_eq!(cli::run(&[ok_cmd.into()]), 0, "{ok_cmd}");
    }
    assert_eq!(cli::run(&[]), 2);
    assert_eq!(cli::run(&["unknown".into()]), 2);
    assert_eq!(cli::run(&["optimize".into()]), 2);
}

#[test]
fn cli_parse_optimize_short_flags_aliases_separator_and_errors() {
    let opts = cli::parse_optimize(&[
        "-o".into(),
        "out-dir".into(),
        "--format".into(),
        "jpg".into(),
        "--quality".into(),
        "65".into(),
        "--".into(),
        "-leading-dash.epub".into(),
    ])
    .unwrap();
    assert_eq!(opts.output_dir, std::path::PathBuf::from("out-dir"));
    assert_eq!(opts.settings.format, OutputFormat::Jpeg);
    assert!((opts.settings.quality - 65.0).abs() < f32::EPSILON);
    assert_eq!(
        opts.files,
        vec![std::path::PathBuf::from("-leading-dash.epub")]
    );

    let png_opts = cli::parse_optimize(&[
        "--output".into(),
        "o".into(),
        "--format".into(),
        "PNG".into(),
        "a.epub".into(),
    ])
    .unwrap();
    assert_eq!(png_opts.settings.format, OutputFormat::Png);

    let err_cases: &[&[&str]] = &[
        &["--output"],
        &["--output", "o"],
        &["--output", "o", "--format"],
        &["--output", "o", "--format", "avif", "a.epub"],
        &["--output", "o", "--quality"],
        &["--output", "o", "--quality", "not-a-number", "a.epub"],
        &["--output", "o", "--quality", "0", "a.epub"],
        &["--output", "o", "--quality", "101", "a.epub"],
        &["--output", "o", "--quality", "NaN", "a.epub"],
    ];
    for case in err_cases {
        let args: Vec<String> = case.iter().map(|s| (*s).to_string()).collect();
        assert!(
            cli::parse_optimize(&args).is_err(),
            "expected error for {case:?}"
        );
    }
}

#[test]
fn cli_optimize_no_suffix_lossless_webp_and_partial_failure() {
    let tmp = tempfile::tempdir().unwrap();
    let book = tmp.path().join("book.epub");
    let missing = tmp.path().join("does-not-exist.epub");
    write_custom_epub(
        &book,
        &[
            ("OEBPS/package.opf", OPF_PNG),
            ("OEBPS/ch1.xhtml", CH1),
            ("OEBPS/img/a.png", &tiny_png(120, 40, 200, 255)),
        ],
    );
    let out_dir = tmp.path().join("out");
    std::fs::create_dir(&out_dir).unwrap();

    // Mixed batch: 1 valid + 1 missing -> exit code 1, valid book still saved without suffix.
    let code = cli::run(&[
        "optimize".into(),
        "-o".into(),
        out_dir.display().to_string(),
        "--format".into(),
        "webp".into(),
        "--lossless".into(),
        "--no-suffix".into(),
        book.display().to_string(),
        missing.display().to_string(),
    ]);
    assert_eq!(code, 1);
    let out_book = out_dir.join("book.epub");
    assert!(out_book.is_file());
    assert!(!out_dir.join("book_webp.epub").exists());

    let mut archive = zip::ZipArchive::new(std::fs::File::open(&out_book).unwrap()).unwrap();
    assert!(archive.by_name("OEBPS/img/a.webp").is_ok());
}

#[test]
fn aud25_cli_flags_inline_values_and_missing_output_dir() {
    let opts = cli::parse_optimize(&[
        "-o=out-eq".into(),
        "--format=webp".into(),
        "--quality=75".into(),
        "--max-width=800".into(),
        "--max-height=1000".into(),
        "--grayscale".into(),
        "--duplicates".into(),
        "--unused".into(),
        "--keep-fonts".into(),
        "--drop-layout".into(),
        "--remove-unused-css".into(),
        "--repair".into(),
        "--clean".into(),
        "--strip-alt".into(),
        "--no-suffix".into(),
        "book.epub".into(),
    ])
    .unwrap();
    assert_eq!(opts.output_dir, std::path::PathBuf::from("out-eq"));
    assert_eq!(opts.settings.format, OutputFormat::Webp);
    assert!((opts.settings.quality - 75.0).abs() < f32::EPSILON);
    assert_eq!(opts.settings.limits, Some((800, 1000)));
    assert!(opts.settings.grayscale);
    assert!(opts.settings.duplicates);
    assert!(opts.settings.unused);
    assert!(!opts.settings.remove_fonts);
    assert!(opts.settings.drop_layout);
    assert!(opts.settings.remove_unused_css);
    assert!(opts.settings.repair);
    assert!(opts.settings.clean);
    assert!(opts.settings.strip_alt);
    assert!(!opts.settings.append_format_suffix);

    for bad_inline in ["--lossless=true", "--grayscale=1", "--repair=yes"] {
        let err =
            cli::parse_optimize(&["--output=out".into(), bad_inline.into(), "book.epub".into()])
                .unwrap_err();
        assert!(err.contains("does not take a value"), "{bad_inline}: {err}");
    }

    let tmp = tempfile::tempdir().unwrap();
    let book = tmp.path().join("book.epub");
    write_custom_epub(
        &book,
        &[
            ("OEBPS/package.opf", OPF_PNG),
            ("OEBPS/ch1.xhtml", CH1),
            ("OEBPS/img/a.png", &tiny_png(20, 40, 60, 255)),
        ],
    );
    let missing_dir = tmp.path().join("does-not-exist");
    assert_eq!(
        cli::run(&[
            "optimize".into(),
            format!("--output={}", missing_dir.display()),
            book.display().to_string(),
        ]),
        1
    );
}

#[test]
fn rev07_rev12_usage_defaults_empty_and_flag_output_rejected() {
    use nuflow_epub_optimizer::types::{DEFAULT_MAX_HEIGHT, DEFAULT_MAX_WIDTH};

    assert!(
        cli::USAGE.contains(&format!("default {DEFAULT_MAX_WIDTH}")),
        "{}",
        cli::USAGE
    );
    assert!(
        cli::USAGE.contains(&format!("default {DEFAULT_MAX_HEIGHT}")),
        "{}",
        cli::USAGE
    );

    assert_eq!(
        cli::run(&["optimize".into(), "--output=".into(), "book.epub".into()]),
        2
    );
    assert!(cli::parse_optimize(&[
        "--output".into(),
        "--lossless".into(),
        "book.epub".into()
    ])
    .is_err());
    assert!(cli::parse_optimize(&["-o".into(), "".into(), "book.epub".into()]).is_err());
}

