mod common;

use common::{build_synthetic_epub, tiny_png, write_custom_epub};
use image::{ExtendedColorType, ImageEncoder};
use nuflow_epub_optimizer::{
    pipeline::{process, validate},
    types::{OutputFormat, Settings},
};
use std::{
    fs::File,
    io::{Read, Write},
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

#[test]
fn end_to_end_epub_conversion_all_formats_alt_cleanup_and_unicode() {
    let tmp = tempfile::tempdir().unwrap();
    let src_epub = tmp.path().join("Książka_ąćęłńóśźż.epub");
    build_synthetic_epub(&src_epub);

    for format in [OutputFormat::Webp, OutputFormat::Jpeg, OutputFormat::Png] {
        let out_dir = tmp.path().join(format.output_suffix());
        std::fs::create_dir_all(&out_dir).unwrap();
        let settings = Settings {
            format,
            duplicates: true,
            unused: true,
            ..Default::default()
        };

        let (out_epub, stats) = process(&src_epub, settings, &out_dir).unwrap();
        assert!(out_epub.exists());
        assert_eq!(stats.images, 3);
        assert_eq!(stats.alt_stripped, 3);
        assert_eq!(stats.unused, 1);

        // Second run must refuse to overwrite existing output
        assert!(process(&src_epub, settings, &out_dir).is_err());

        let mut out_zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
        {
            let first = out_zip.by_index(0).unwrap();
            assert_eq!(first.name().unwrap(), "mimetype");
            assert_eq!(first.compression(), CompressionMethod::Stored);
        }

        let ext = format.extension();
        let cover_entry = format!("OEBPS/Obrazy żółć/okładka_ąćęłńóśźż.{ext}");
        assert!(out_zip.by_name(&cover_entry).is_ok());

        let unused_entry = format!("OEBPS/Obrazy żółć/nieużywany_ć.{ext}");
        assert!(out_zip.by_name(&unused_entry).is_err());

        let mut xhtml = String::new();
        out_zip
            .by_name("OEBPS/Rozdziały/rozdział_ąć.xhtml")
            .unwrap()
            .read_to_string(&mut xhtml)
            .unwrap();
        assert!(!xhtml.contains("alt="));
        assert!(xhtml.contains(r#"style="width:100%""#));
        assert!(xhtml.contains(r#"class="cover""#));
        assert!(xhtml.contains(r#"id="c1""#));
        assert!(xhtml.contains(r#"class="no-alt""#));
        assert!(!xhtml.contains("nieu%C5%BCywany"));
        assert!(!xhtml.contains("nieużywany"));

        let mut opf = String::new();
        out_zip
            .by_name("OEBPS/package.opf")
            .unwrap()
            .read_to_string(&mut opf)
            .unwrap();
        assert_eq!(opf.matches("ok%C5%82adka").count(), 1);
        assert!(opf.contains("ilustracja_%C5%BAd%C5%BAb%C5%82o"));
        assert!(!opf.contains("nieu%C5%BCywany"));
        assert!(opf.contains(&format!("media-type=\"{}\"", format.mime_type())));
        assert!(!opf.contains("media-type=\"image/png\"") || format == OutputFormat::Png);
    }
}

#[test]
fn duplicate_image_cleanup_leaves_no_dangling_references() {
    let tmp = tempfile::tempdir().unwrap();
    let src_epub = tmp.path().join("duplikaty.epub");
    {
        let file = File::create(&src_epub).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        zip.start_file("OEBPS/package.opf", opts).unwrap();
        zip.write_all(br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="a" href="img/a.png" media-type="image/png"/><item id="b" href="img/b.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#).unwrap();
        zip.start_file("OEBPS/ch.xhtml", opts).unwrap();
        zip.write_all(br#"<html><body><img src="img/b.png" alt="b.png"/></body></html>"#)
            .unwrap();
        zip.start_file("OEBPS/img/a.png", opts).unwrap();
        zip.write_all(&tiny_png(42, 84, 126, 255)).unwrap();
        zip.start_file("OEBPS/img/b.png", opts).unwrap();
        zip.write_all(&tiny_png(42, 84, 126, 255)).unwrap();
        zip.finish().unwrap();
    }

    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let settings = Settings {
        format: OutputFormat::Webp,
        lossless: true,
        duplicates: true,
        unused: true,
        ..Default::default()
    };
    let (out_epub, stats) = process(&src_epub, settings, &out_dir).unwrap();
    assert_eq!(stats.duplicates, 1);
    assert_eq!(stats.alt_stripped, 1);

    let mut out_zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    assert!(out_zip.by_name("OEBPS/img/a.webp").is_ok());
    assert!(out_zip.by_name("OEBPS/img/b.webp").is_err());

    let mut ch = String::new();
    out_zip
        .by_name("OEBPS/ch.xhtml")
        .unwrap()
        .read_to_string(&mut ch)
        .unwrap();
    assert!(ch.contains(r#"src="img/a.webp""#));
    assert!(!ch.contains("img/b.webp"));
    assert!(!ch.contains("alt="));

    let mut opf = String::new();
    out_zip
        .by_name("OEBPS/package.opf")
        .unwrap()
        .read_to_string(&mut opf)
        .unwrap();
    assert!(opf.contains("img/a.webp"));
    assert!(!opf.contains("img/b.webp"));
}

#[test]
fn embedded_font_removal_and_reflow_layout_cleanup_end_to_end() {
    let tmp = tempfile::tempdir().unwrap();
    let src_epub = tmp.path().join("layout_fonts.epub");
    {
        let file = File::create(&src_epub).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        zip.start_file("META-INF/encryption.xml", opts).unwrap();
        zip.write_all(br#"<encryption><EncryptedData><CipherData><CipherReference URI="../OEBPS/Fonts/Book.ttf"/></CipherData></EncryptedData></encryption>"#).unwrap();
        zip.start_file("OEBPS/package.opf", opts).unwrap();
        zip.write_all(br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><meta property="rendition:layout">pre-paginated</meta></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="css" href="book.css" media-type="text/css"/><item id="f1" href="Fonts/Book.ttf" media-type="font/ttf"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#).unwrap();
        zip.start_file("OEBPS/book.css", opts).unwrap();
        zip.write_all(
            br#"@font-face { font-family: "BookFont"; src: url('Fonts/Book.ttf'); }
body { font-family: "BookFont", serif; line-height: 1.6; }
.nav-bar { position: fixed; top: 0; display: flex; gap: 12px; color: #222; }"#,
        )
        .unwrap();
        zip.start_file("OEBPS/ch.xhtml", opts).unwrap();
        zip.write_all(
            r#"<html><body><img src="img/a.png" alt="a.png"/><p>Treść książki</p></body></html>"#
                .as_bytes(),
        )
        .unwrap();
        zip.start_file("OEBPS/Fonts/Book.ttf", opts).unwrap();
        zip.write_all(b"FAKE_TTF_BYTES").unwrap();
        zip.start_file("OEBPS/img/a.png", opts).unwrap();
        zip.write_all(&tiny_png(100, 140, 180, 255)).unwrap();
        zip.finish().unwrap();
    }

    // Case 1: remove_fonts = true (default), drop_layout = true
    let out_dir = tmp.path().join("clean");
    std::fs::create_dir_all(&out_dir).unwrap();
    let settings = Settings {
        drop_layout: true,
        ..Default::default()
    };
    let (out_epub, stats) = process(&src_epub, settings, &out_dir).unwrap();
    assert_eq!(stats.fonts_removed, 1);
    assert!(stats.layout_rules_removed >= 4);

    let mut out_zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    assert!(out_zip.by_name("OEBPS/Fonts/Book.ttf").is_err());
    assert!(out_zip.by_name("META-INF/encryption.xml").is_err());

    let mut css = String::new();
    out_zip
        .by_name("OEBPS/book.css")
        .unwrap()
        .read_to_string(&mut css)
        .unwrap();
    assert!(!css.contains("@font-face"));
    assert!(!css.contains("BookFont"));
    assert!(!css.contains("position: fixed"));
    assert!(!css.contains("display: flex"));
    assert!(css.contains("font-family: serif;"));
    assert!(css.contains("color: #222;"));

    let mut opf = String::new();
    out_zip
        .by_name("OEBPS/package.opf")
        .unwrap()
        .read_to_string(&mut opf)
        .unwrap();
    assert!(!opf.contains("Book.ttf"));
    assert!(opf.contains(">reflowable</meta>"));

    // Case 2: remove_fonts can be turned off per book
    let keep_dir = tmp.path().join("keep");
    std::fs::create_dir_all(&keep_dir).unwrap();
    let keep_settings = Settings {
        remove_fonts: false,
        drop_layout: false,
        ..Default::default()
    };
    let (kept_epub, kept_stats) = process(&src_epub, keep_settings, &keep_dir).unwrap();
    assert_eq!(kept_stats.fonts_removed, 0);
    let mut kept_zip = ZipArchive::new(File::open(&kept_epub).unwrap()).unwrap();
    assert!(kept_zip.by_name("OEBPS/Fonts/Book.ttf").is_ok());
}

#[test]
fn pipeline_rewrites_unquoted_css_url_srcset_and_svg_xlink_and_validates() {
    let tmp = tempfile::tempdir().unwrap();
    let src_epub = tmp.path().join("unquoted_css_svg.epub");
    let img_a = tiny_png(10, 150, 90, 255);
    let img_b = tiny_png(200, 100, 20, 255);
    write_custom_epub(
        &src_epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="css" href="styles/main.css" media-type="text/css"/><item id="svg" href="art/diagram.svg" media-type="image/svg+xml"/><item id="p1" href="img/bg.png" media-type="image/png"/><item id="p2" href="img/fig.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/styles/main.css",
                br#".hero { background: url(../img/bg.png); }"#,
            ),
            (
                "OEBPS/art/diagram.svg",
                br#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><image xlink:href="../img/fig.png"/></svg>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="styles/main.css"/></head><body><img srcset="img/fig.png 1x, img/fig.png 2x"/><object data="art/diagram.svg"/></body></html>"#,
            ),
            ("OEBPS/img/bg.png", &img_a),
            ("OEBPS/img/fig.png", &img_b),
        ],
    );

    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let settings = Settings {
        format: OutputFormat::Webp,
        unused: true,
        ..Default::default()
    };
    let (out_epub, stats) = process(&src_epub, settings, &out_dir).unwrap();
    assert_eq!(stats.images, 2);
    assert_eq!(stats.unused, 0);

    let mut out_zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    let mut css = String::new();
    out_zip
        .by_name("OEBPS/styles/main.css")
        .unwrap()
        .read_to_string(&mut css)
        .unwrap();
    assert!(css.contains("url(../img/bg.webp)"));

    let mut svg = String::new();
    out_zip
        .by_name("OEBPS/art/diagram.svg")
        .unwrap()
        .read_to_string(&mut svg)
        .unwrap();
    assert!(svg.contains("../img/fig.webp"));
}

#[test]
fn pipeline_preserves_epub2_cover_id_when_duplicate_image_items_exist() {
    let tmp = tempfile::tempdir().unwrap();
    let src_epub = tmp.path().join("dup_cover_id.epub");
    let cover = tiny_png(180, 30, 30, 255);
    write_custom_epub(
        &src_epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><meta name="cover" content="cov_2"/></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="cov_1" href="img/cover.png" media-type="image/png"/><item id="cov_2" href="img/cover.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>Ok</p></body></html>"#,
            ),
            ("OEBPS/img/cover.png", &cover),
        ],
    );

    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let (out_epub, _) = process(&src_epub, Settings::default(), &out_dir).unwrap();
    let mut out_zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    let mut opf = String::new();
    out_zip
        .by_name("OEBPS/package.opf")
        .unwrap()
        .read_to_string(&mut opf)
        .unwrap();
    assert!(opf.contains("id=\"cov_2\""));
    assert!(!opf.contains("id=\"cov_1\""));
}

#[test]
fn process_experimental_repair_clean_and_no_resize_limits() {
    let tmp = tempfile::tempdir().unwrap();
    let src_epub = tmp.path().join("experimental_no_resize.epub");

    let wide_img = image::RgbaImage::from_pixel(1200, 600, image::Rgba([80, 160, 220, 255]));
    let mut wide_png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut wide_png)
        .write_image(wide_img.as_raw(), 1200, 600, ExtendedColorType::Rgba8)
        .unwrap();

    write_custom_epub(
        &src_epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/wide.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                "<html xmlns=\"http://www.w3.org/1999/xhtml\"><body><p>ﬁx&nbsp  a\u{200B}b\u{00AD}c\u{00A0}d</p><img src=\"img/wide.png\" alt=\"wide.png\"/></body></html>".as_bytes(),
            ),
            ("OEBPS/img/wide.png", &wide_png),
        ],
    );

    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let settings = Settings {
        format: OutputFormat::Png,
        limits: None,
        repair: true,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let (out_epub, stats) = process(&src_epub, settings, &out_dir).unwrap();
    assert_eq!(stats.images, 1);
    assert_eq!(stats.resized, 0);
    assert_eq!(stats.alt_stripped, 1);
    assert_eq!(stats.repair_issues, 1);
    assert_eq!(stats.clean_issues, 5);
    assert!(!stats.details.is_empty());

    let mut zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    let mut img_bytes = Vec::new();
    zip.by_name("OEBPS/img/wide.png")
        .unwrap()
        .read_to_end(&mut img_bytes)
        .unwrap();
    let decoded = image::load_from_memory(&img_bytes).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (1200, 600));

    let mut ch = String::new();
    zip.by_name("OEBPS/ch1.xhtml")
        .unwrap()
        .read_to_string(&mut ch)
        .unwrap();
    assert!(ch.contains("<p>fix&nbsp; abc d</p>"));
    assert!(!ch.contains("alt="));
}

#[test]
fn process_rejects_corrupt_zip_missing_opf_and_preserves_existing_output() {
    let tmp = tempfile::tempdir().unwrap();
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    // 1. Corrupt ZIP payload
    let corrupt = tmp.path().join("corrupt.epub");
    std::fs::write(&corrupt, b"not a valid zip archive").unwrap();
    assert!(validate(&corrupt, OutputFormat::Webp).is_err());
    assert!(process(&corrupt, Settings::default(), &out_dir).is_err());

    // 2. Missing OPF package document referenced by container.xml
    let missing_opf = tmp.path().join("missing_opf.epub");
    write_custom_epub(
        &missing_opf,
        &[(
            "OEBPS/ch1.xhtml",
            br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>orphan</p></body></html>"#,
        )],
    );
    assert!(validate(&missing_opf, OutputFormat::Webp).is_err());
    assert!(process(&missing_opf, Settings::default(), &out_dir).is_err());

    // 3. Existing output file must fail fast without clobbering or opening the input
    let existing_out = out_dir.join("book_jpeg.epub");
    std::fs::write(&existing_out, b"SENTINEL_DO_NOT_OVERWRITE").unwrap();
    let nonexistent_input = tmp.path().join("book.epub");
    let err = process(&nonexistent_input, Settings::default(), &out_dir).unwrap_err();
    assert!(err.to_string().contains("Output exists"));
    assert_eq!(
        std::fs::read(&existing_out).unwrap(),
        b"SENTINEL_DO_NOT_OVERWRITE"
    );

    // 4. Existing output also leaves a real input file's mtime untouched
    let valid = tmp.path().join("book.epub");
    build_synthetic_epub(&valid);
    let mtime_before = std::fs::metadata(&valid).unwrap().modified().unwrap();
    assert!(process(&valid, Settings::default(), &out_dir).is_err());
    assert_eq!(
        std::fs::metadata(&valid).unwrap().modified().unwrap(),
        mtime_before
    );
    assert_eq!(
        std::fs::read(&existing_out).unwrap(),
        b"SENTINEL_DO_NOT_OVERWRITE"
    );
}

#[test]
fn process_without_format_suffix_uses_plain_stem_and_refuses_overwrite() {
    let tmp = tempfile::tempdir().unwrap();
    let in_dir = tmp.path().join("in");
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&in_dir).unwrap();
    std::fs::create_dir_all(&out_dir).unwrap();

    let src = in_dir.join("novel.epub");
    build_synthetic_epub(&src);
    let orig_bytes = std::fs::read(&src).unwrap();

    let settings = Settings {
        append_format_suffix: false,
        ..Settings::default()
    };

    // 1. Different output directory writes plain `{stem}.epub` without format suffix
    let (dst, _stats) = process(&src, settings, &out_dir).unwrap();
    assert_eq!(dst.file_name().and_then(|s| s.to_str()), Some("novel.epub"));
    assert!(dst.exists());
    assert!(!out_dir.join("novel_jpeg.epub").exists());
    validate(&dst, settings.format).unwrap();

    // 2. Same directory must refuse to overwrite the original EPUB
    let err = process(&src, settings, &in_dir).unwrap_err();
    assert!(err.to_string().contains("Output exists"));
    assert_eq!(std::fs::read(&src).unwrap(), orig_bytes);
}

#[test]
fn process_preserves_animated_gif_unchanged() {
    // Valid 2x2 2-frame animated GIF89a: frame 0 solid red (255,0,0), frame 1 solid blue (0,0,255)
    let animated_gif: &[u8] = &[
        0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x02, 0x00, 0x02, 0x00, 0x80, 0x00, 0x00, 0xFF, 0x00,
        0x00, 0x00, 0x00, 0xFF, 0x21, 0xFF, 0x0B, 0x4E, 0x45, 0x54, 0x53, 0x43, 0x41, 0x50, 0x45,
        0x32, 0x2E, 0x30, 0x03, 0x01, 0x00, 0x00, 0x00, 0x21, 0xF9, 0x04, 0x04, 0x0A, 0x00, 0x00,
        0x00, 0x2C, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00, 0x00, 0x02, 0x03, 0x04, 0x8C,
        0x02, 0x00, 0x21, 0xF9, 0x04, 0x04, 0x0A, 0x00, 0x00, 0x00, 0x2C, 0x00, 0x00, 0x00, 0x00,
        0x02, 0x00, 0x02, 0x00, 0x00, 0x02, 0x03, 0x4C, 0x9C, 0x02, 0x00, 0x3B,
    ];

    let tmp = tempfile::tempdir().unwrap();
    let src_epub = tmp.path().join("anim.epub");
    write_custom_epub(
        &src_epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="g1" href="img/anim.gif" media-type="image/gif"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/anim.gif" alt="anim.gif"/></body></html>"#,
            ),
            ("OEBPS/img/anim.gif", animated_gif),
        ],
    );

    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let settings = Settings {
        format: OutputFormat::Png,
        ..Default::default()
    };
    let (out_epub, stats) = process(&src_epub, settings, &out_dir).unwrap();
    // NF-02: animated GIF is preserved byte-identical, never flattened.
    assert_eq!(stats.images, 0);
    assert_eq!(stats.images_preserved, 1);
    assert_eq!(stats.alt_stripped, 1);

    let mut zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    let mut gif_bytes = Vec::new();
    zip.by_name("OEBPS/img/anim.gif")
        .unwrap()
        .read_to_end(&mut gif_bytes)
        .unwrap();
    assert_eq!(gif_bytes, animated_gif);
}

#[test]
fn process_auto_scrubs_os_artifacts_and_applies_opt_in_unused_css_cleanup() {
    let png = tiny_png(30, 120, 200, 255);
    let tmp = tempfile::tempdir().unwrap();
    let src_epub = tmp.path().join("dirty.epub");
    write_custom_epub(
        &src_epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest>
  <item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
  <item id="i1" href="img/cover.png" media-type="image/png"/>
  <item id="s1" href="styles/main.css" media-type="text/css"/>
  <item id="s2" href="styles/orphan.css" media-type="text/css"/>
  <item id="junk" href="img/._cover.png" media-type="image/png"/>
</manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="styles/main.css"/></head><body><p class="active">Hello</p><img src="img/cover.png"/></body></html>"#,
            ),
            ("OEBPS/img/cover.png", &png),
            ("OEBPS/img/._cover.png", b"CORRUPT_APPLEDOUBLE_BYTES"),
            ("OEBPS/.DS_Store", b"dsstore"),
            ("__MACOSX/OEBPS/._ch1.xhtml", b"appledouble"),
            ("OEBPS/Thumbs.db", b"thumbs"),
            (
                "OEBPS/styles/main.css",
                br#".active { color: #000; } .unused { color: red; }"#,
            ),
            ("OEBPS/styles/orphan.css", br#".orphan { display: none; }"#),
        ],
    );

    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let settings = Settings {
        format: OutputFormat::Png,
        remove_unused_css: true,
        ..Default::default()
    };
    let (out_epub, stats) = process(&src_epub, settings, &out_dir).unwrap();
    assert_eq!(stats.images, 1);
    assert_eq!(stats.os_artifacts_removed, 4);
    assert_eq!(stats.unused_stylesheets_removed, 1);
    assert_eq!(stats.unused_css_rules_removed, 1);

    let mut zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    assert!(zip.by_name("OEBPS/img/._cover.png").is_err());
    assert!(zip.by_name("OEBPS/.DS_Store").is_err());
    assert!(zip.by_name("__MACOSX/OEBPS/._ch1.xhtml").is_err());
    assert!(zip.by_name("OEBPS/Thumbs.db").is_err());
    assert!(zip.by_name("OEBPS/styles/orphan.css").is_err());

    let mut main_css = String::new();
    zip.by_name("OEBPS/styles/main.css")
        .unwrap()
        .read_to_string(&mut main_css)
        .unwrap();
    assert!(main_css.contains(".active"));
    assert!(!main_css.contains(".unused"));

    let mut opf = String::new();
    zip.by_name("OEBPS/package.opf")
        .unwrap()
        .read_to_string(&mut opf)
        .unwrap();
    assert!(!opf.contains("id=\"junk\""));
    assert!(!opf.contains("id=\"s2\""));
}

#[test]
fn process_handles_windows_crlf_opf_xhtml_css_and_windows_junk() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("crlf_book.epub");
    let cover_png = tiny_png(10, 80, 140, 255);
    write_custom_epub(
        &src,
        &[
            (
                "OEBPS/package.opf",
                b"<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n\
<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\"><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata>\r\n\
  <manifest>\r\n\
    <item id=\"ch1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/>\r\n\
    <item id=\"s1\" href=\"style.css\" media-type=\"text/css\"/>\r\n\
    <item id=\"cov\" href=\"cover.png\" media-type=\"image/png\" properties=\"cover-image\"/>\r\n\
  </manifest>\r\n\
  <spine><itemref idref=\"ch1\"/></spine>\r\n\
</package>",
            ),
            (
                "OEBPS/ch1.xhtml",
                b"<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n\
<html xmlns=\"http://www.w3.org/1999/xhtml\">\r\n\
<head><link rel=\"stylesheet\" href=\"style.css\"/></head>\r\n\
<body>\r\n\
  <p class=\"keep\">Hello&nbsp world</p>\r\n\
  <img src=\"cover.png\"\r\n       alt=\"stale.png\"/>\r\n\
</body>\r\n\
</html>",
            ),
            (
                "OEBPS/style.css",
                b".keep { color: #000; }\r\n.unused { color: red; }\r\n",
            ),
            ("OEBPS/cover.png", &cover_png),
            ("OEBPS/Thumbs.db", b"win-thumb"),
            ("OEBPS/Desktop.INI", b"[ShellClassInfo]\r\n"),
        ],
    );

    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let settings = Settings {
        format: OutputFormat::Png,
        repair: true,
        remove_unused_css: true,
        ..Default::default()
    };
    let (out_epub, stats) = process(&src, settings, &out_dir).unwrap();
    assert_eq!(stats.os_artifacts_removed, 2);
    assert_eq!(stats.alt_stripped, 1);
    assert_eq!(stats.unused_css_rules_removed, 1);
    assert!(validate(&out_epub, OutputFormat::Png).is_ok());

    let mut zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    assert!(zip.by_name("OEBPS/Thumbs.db").is_err());
    assert!(zip.by_name("OEBPS/Desktop.INI").is_err());
}

#[test]
fn process_handles_uppercase_content_opf_end_to_end() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("upper_opf.epub");
    let cover = tiny_png(12, 34, 56, 255);
    let file = File::create(&src).unwrap();
    let mut zip = ZipWriter::new(file);
    zip.start_file(
        "mimetype",
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
    )
    .unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("META-INF/container.xml", opts).unwrap();
    zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/CONTENT.OPF" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
    zip.start_file("OEBPS/CONTENT.OPF", opts).unwrap();
    zip.write_all(br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><meta property="rendition:layout">pre-paginated</meta></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/cover.png" media-type="image/png" properties="cover-image"/></manifest><spine><itemref idref="c1"/></spine></package>"#).unwrap();
    zip.start_file("OEBPS/ch1.xhtml", opts).unwrap();
    zip.write_all(br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/cover.png" alt="cover.png"/></body></html>"#).unwrap();
    zip.start_file("OEBPS/img/cover.png", opts).unwrap();
    zip.write_all(&cover).unwrap();
    zip.finish().unwrap();

    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let settings = Settings {
        format: OutputFormat::Webp,
        drop_layout: true,
        ..Default::default()
    };
    let (out_epub, stats) = process(&src, settings, &out_dir).unwrap();
    assert_eq!(stats.images, 1);
    assert_eq!(stats.alt_stripped, 1);
    assert!(stats.layout_rules_removed >= 1);
    assert!(validate(&out_epub, OutputFormat::Webp).is_ok());

    let mut out_zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    let mut opf = String::new();
    out_zip
        .by_name("OEBPS/CONTENT.OPF")
        .unwrap()
        .read_to_string(&mut opf)
        .unwrap();
    assert!(opf.contains(">reflowable</meta>"));
    assert!(opf.contains("media-type=\"image/webp\""));
}

#[test]
fn process_rejects_high_ratio_zip_bomb_entry_and_canonical_same_path() {
    let tmp = tempfile::tempdir().unwrap();
    let bomb_epub = tmp.path().join("bomb.epub");
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    {
        let file = File::create(&bomb_epub).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        zip.start_file("OEBPS/package.opf", opts).unwrap();
        zip.write_all(br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#).unwrap();
        zip.start_file("OEBPS/ch1.xhtml", opts).unwrap();
        zip.write_all(
            br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>Hi</p></body></html>"#,
        )
        .unwrap();
        zip.start_file("OEBPS/bomb.txt", opts).unwrap();
        // 2 MiB of zeros compresses > 1000:1, exceeding MAX_COMPRESSION_RATIO (200:1)
        zip.write_all(&vec![0u8; 2 * 1024 * 1024]).unwrap();
        zip.finish().unwrap();
    }

    let err = process(&bomb_epub, Settings::default(), &out_dir).unwrap_err();
    assert!(
        err.to_string().contains("compression ratio limit"),
        "unexpected error: {err}"
    );

    // Non-normalized path (sub/..) resolving to the same directory must still be refused
    let book = tmp.path().join("same.epub");
    build_synthetic_epub(&book);
    let sub = tmp.path().join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let same_via_dotdot = sub.join("..");
    let no_suffix = Settings {
        append_format_suffix: false,
        ..Default::default()
    };
    let same_err = process(&book, no_suffix, &same_via_dotdot).unwrap_err();
    assert!(
        same_err
            .to_string()
            .contains("Output exists or matches original"),
        "unexpected same-path error: {same_err}"
    );
}

#[test]
fn process_rejects_case_and_normalization_variant_entries() {
    // `Foo.jpg`/`foo.jpg` and NFC/NFD twins are duplicates on case-insensitive,
    // normalization-insensitive filesystems (NF-15).
    for (first, second) in [
        ("OEBPS/img/Foo.jpg", "OEBPS/img/foo.jpg"),
        ("OEBPS/café.xhtml", "OEBPS/cafe\u{301}.xhtml"),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("dup.epub");
        write_custom_epub(
            &src,
            &[
                (
                    "OEBPS/package.opf",
                    br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest/><spine/></package>"#,
                ),
                (first, b"x"),
                (second, b"y"),
            ],
        );
        let out_dir = tmp.path().join("out");
        std::fs::create_dir_all(&out_dir).unwrap();

        let err = process(&src, Settings::default(), &out_dir).unwrap_err();
        assert!(
            err.to_string().contains("Unsafe/duplicate ZIP entry"),
            "{first} vs {second}: {err}"
        );
    }
}

#[test]
fn process_refuses_case_variant_existing_output() {
    let tmp = tempfile::tempdir().unwrap();
    let in_dir = tmp.path().join("in");
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&in_dir).unwrap();
    std::fs::create_dir_all(&out_dir).unwrap();
    let src = in_dir.join("Book.epub");
    build_synthetic_epub(&src);
    // A case variant of the would-be output already sits in the output dir.
    std::fs::write(out_dir.join("book_jpeg.epub"), b"existing").unwrap();

    let err = process(&src, Settings::default(), &out_dir).unwrap_err();
    assert!(err.to_string().contains("Output exists"), "{err}");
    assert_eq!(
        std::fs::read(out_dir.join("book_jpeg.epub")).unwrap(),
        b"existing"
    );
}

#[test]
fn process_output_is_byte_identical_across_runs_with_normalized_timestamps() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("novel.epub");
    build_synthetic_epub(&src);

    let mut outputs = Vec::new();
    for run in ["run1", "run2"] {
        let out_dir = tmp.path().join(run);
        std::fs::create_dir_all(&out_dir).unwrap();
        let (out_epub, _stats) = process(&src, Settings::default(), &out_dir).unwrap();
        outputs.push(std::fs::read(&out_epub).unwrap());

        let mut zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
        for i in 0..zip.len() {
            let entry = zip.by_index(i).unwrap();
            let modified = entry.last_modified().expect("entry timestamp");
            assert_eq!(
                (modified.year(), modified.month(), modified.day()),
                (1980, 1, 1),
                "entry {} must carry the normalized ZIP-epoch timestamp",
                entry.name().unwrap()
            );
        }
    }
    assert_eq!(
        outputs[0], outputs[1],
        "identical input must produce byte-identical EPUBs"
    );
}

#[test]
fn process_handles_multibyte_text_comment_encoding_and_rejects_odd_utf16() {
    let tmp = tempfile::tempdir().unwrap();
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    // Multibyte UTF-8 crossing byte index 256 plus fake encoding= inside a comment and <p>.
    let epub = tmp.path().join("xml_decl_edge.epub");
    let body = format!(
        "<!-- <?xml version=\"1.0\" encoding=\"latin1\"?> --><html xmlns=\"http://www.w3.org/1999/xhtml\"><body><p>{}</p><p>encoding=\"ISO-8859-2\"</p></body></html>",
        "zażółć gęślą jaźń ".repeat(20)
    );
    write_custom_epub(
        &epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>pl</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            ("OEBPS/ch1.xhtml", body.as_bytes()),
        ],
    );
    let (out_epub, _) = process(&epub, Settings::default(), &out_dir).unwrap();
    validate(&out_epub, OutputFormat::Jpeg).unwrap();

    // Odd-length UTF-16 LE payload must be rejected with UnsupportedEncoding.
    let odd_epub = tmp.path().join("odd_utf16.epub");
    write_custom_epub(
        &odd_epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            ("OEBPS/ch1.xhtml", &[0xFF, 0xFE, b'a']),
        ],
    );
    let err = process(&odd_epub, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(
        nuflow_epub_optimizer::errors::error_code(&err),
        Some(nuflow_epub_optimizer::errors::ErrorCode::UnsupportedEncoding),
        "{err:#}"
    );
}

#[test]
fn process_rejects_bom_xml_encoding_mismatch_and_honors_precancel() {
    let tmp = tempfile::tempdir().unwrap();
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    // UTF-16 LE BOM paired with declared UTF-8 must be rejected.
    let mut utf16_decl_utf8 = vec![0xFF, 0xFE];
    for unit in "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html/>".encode_utf16() {
        utf16_decl_utf8.extend_from_slice(&unit.to_le_bytes());
    }
    let bad_utf16 = tmp.path().join("bom_utf8_mismatch.epub");
    write_custom_epub(
        &bad_utf16,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            ("OEBPS/ch1.xhtml", &utf16_decl_utf8),
        ],
    );
    let err1 = process(&bad_utf16, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(
        nuflow_epub_optimizer::errors::error_code(&err1),
        Some(nuflow_epub_optimizer::errors::ErrorCode::UnsupportedEncoding),
        "{err1:#}"
    );

    // UTF-8 bytes paired with declared UTF-16 must also be rejected.
    let bad_utf8 = tmp.path().join("utf8_decl_utf16_mismatch.epub");
    write_custom_epub(
        &bad_utf8,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<?xml version="1.0" encoding="UTF-16"?><html/>"#,
            ),
        ],
    );
    let err2 = process(&bad_utf8, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(
        nuflow_epub_optimizer::errors::error_code(&err2),
        Some(nuflow_epub_optimizer::errors::ErrorCode::UnsupportedEncoding),
        "{err2:#}"
    );

    // Cancelled token must stop before writing output.
    let ok_epub = tmp.path().join("ok_cancel.epub");
    build_synthetic_epub(&ok_epub);
    let cancel = nuflow_epub_optimizer::types::CancelToken::new();
    cancel.cancel();
    let err3 = nuflow_epub_optimizer::pipeline::process_cancellable(
        &ok_epub,
        Settings::default(),
        &out_dir,
        &cancel,
    )
    .unwrap_err();
    assert_eq!(
        nuflow_epub_optimizer::errors::error_code(&err3),
        Some(nuflow_epub_optimizer::errors::ErrorCode::Cancelled),
        "{err3:#}"
    );
}

#[test]
fn process_round4_missing_output_dir_bad_utf16_alias_and_duplicate_dir() {
    let tmp = tempfile::tempdir().unwrap();
    let ok_epub = tmp.path().join("ok.epub");
    build_synthetic_epub(&ok_epub);

    // R4-19: nonexistent output_dir fails fast before archive inspection.
    let missing_out = tmp.path().join("does_not_exist");
    let err_missing_dir = process(&ok_epub, Settings::default(), &missing_out).unwrap_err();
    assert_eq!(
        nuflow_epub_optimizer::errors::error_code(&err_missing_dir),
        Some(nuflow_epub_optimizer::errors::ErrorCode::Io),
        "{err_missing_dir:#}"
    );

    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    // R4-21: bogus utf-16* prefix in XML declaration must be rejected.
    let mut bad_alias = vec![0xFF, 0xFE];
    for unit in "<?xml version=\"1.0\" encoding=\"utf-16foo\"?><html/>".encode_utf16() {
        bad_alias.extend_from_slice(&unit.to_le_bytes());
    }
    let alias_epub = tmp.path().join("bad_utf16_alias.epub");
    write_custom_epub(
        &alias_epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            ("OEBPS/ch1.xhtml", &bad_alias),
        ],
    );
    let err_alias = process(&alias_epub, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(
        nuflow_epub_optimizer::errors::error_code(&err_alias),
        Some(nuflow_epub_optimizer::errors::ErrorCode::UnsupportedEncoding),
        "{err_alias:#}"
    );

    // R4-10: duplicate directory entries are rejected with UnsafeArchive.
    let dup_dir_epub = tmp.path().join("dup_dir_proc.epub");
    {
        let mut zip = ZipWriter::new(File::create(&dup_dir_epub).unwrap());
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zip.start_file("mimetype", stored).unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        zip.start_file("OEBPS/package.opf", opts).unwrap();
        zip.write_all(br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#).unwrap();
        zip.start_file("OEBPS/ch1.xhtml", opts).unwrap();
        zip.write_all(
            br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>ok</p></body></html>"#,
        )
        .unwrap();
        zip.add_directory("OEBPS/assets/", opts).unwrap();
        zip.add_directory("OEBPS/ASSETS/", opts).unwrap();
        zip.finish().unwrap();
    }
    let err_dup = process(&dup_dir_epub, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(
        nuflow_epub_optimizer::errors::error_code(&err_dup),
        Some(nuflow_epub_optimizer::errors::ErrorCode::UnsafeArchive),
        "{err_dup:#}"
    );
}

#[test]
fn process_round5_rejects_utf32_le_and_be_boms() {
    let tmp = tempfile::tempdir().unwrap();
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    for (label, bom) in [
        (
            "utf32_le.epub",
            &[0xFF, 0xFE, 0x00, 0x00, b'<', 0, 0, 0][..],
        ),
        (
            "utf32_be.epub",
            &[0x00, 0x00, 0xFE, 0xFF, 0, 0, 0, b'<'][..],
        ),
    ] {
        let epub = tmp.path().join(label);
        write_custom_epub(
            &epub,
            &[
                (
                    "OEBPS/package.opf",
                    br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
                ),
                ("OEBPS/ch1.xhtml", bom),
            ],
        );
        let err = process(&epub, Settings::default(), &out_dir).unwrap_err();
        assert_eq!(
            nuflow_epub_optimizer::errors::error_code(&err),
            Some(nuflow_epub_optimizer::errors::ErrorCode::UnsupportedEncoding),
            "{label}: {err:#}"
        );
    }
}

#[test]
fn process_round7_rejects_control_char_entry_and_handles_xml_decl_attrs() {
    let tmp = tempfile::tempdir().unwrap();
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    // RS-07: ZIP entry names containing ASCII control characters must be rejected.
    let ctrl_epub = tmp.path().join("ctrl_name.epub");
    write_custom_epub(
        &ctrl_epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>ok</p></body></html>"#,
            ),
            ("OEBPS/bad\x07file.txt", b"x"),
        ],
    );
    let err = process(&ctrl_epub, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(
        nuflow_epub_optimizer::errors::error_code(&err),
        Some(nuflow_epub_optimizer::errors::ErrorCode::UnsafeArchive),
        "{err:#}"
    );

    // RS-19: unquoted attr before encoding='UTF-16' on UTF-8 bytes must still be caught,
    // while valid UTF-8 lowercase encoding='utf-8' stays untouched (only UTF-16 transcodes rewrite).
    let unquoted_utf16 = tmp.path().join("unquoted_decl.epub");
    write_custom_epub(
        &unquoted_utf16,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<?xml version=1.0 encoding="UTF-16"?><html xmlns="http://www.w3.org/1999/xhtml"><body><p>x</p></body></html>"#,
            ),
        ],
    );
    let enc_err = process(&unquoted_utf16, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(
        nuflow_epub_optimizer::errors::error_code(&enc_err),
        Some(nuflow_epub_optimizer::errors::ErrorCode::UnsupportedEncoding),
        "{enc_err:#}"
    );

    // Non-transcoded UTF-8 preserves its original lowercase xml encoding attribute.
    let lowercase_utf8 = tmp.path().join("lower_utf8.epub");
    write_custom_epub(
        &lowercase_utf8,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><body><p>ok</p></body></html>"#,
            ),
        ],
    );
    let (out_epub, _) = process(&lowercase_utf8, Settings::default(), &out_dir).unwrap();
    let mut zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    let mut ch1 = String::new();
    zip.by_name("OEBPS/ch1.xhtml")
        .unwrap()
        .read_to_string(&mut ch1)
        .unwrap();
    assert!(ch1.contains(r#"encoding="utf-8""#), "{ch1}");
}

#[test]
fn nf07_utf16_epub_transcoded_and_missing_opf_fails_typed() {
    use nuflow_epub_optimizer::errors::{error_code, ErrorCode};
    let opf: &[u8] = br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="im" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#;
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("utf16.epub");
    let opf_text = String::from_utf8(opf.to_vec()).unwrap();
    let mut opf16 = vec![0xFF, 0xFE];
    for unit in format!("<?xml version=\"1.0\" encoding=\"UTF-16\"?>{opf_text}").encode_utf16() {
        opf16.extend_from_slice(&unit.to_le_bytes());
    }
    let ch16_text = "<html><body><p>Zażółć</p><img src=\"img/a.png\"/></body></html>";
    let mut ch16 = vec![0xFF, 0xFE];
    for unit in ch16_text.encode_utf16() {
        ch16.extend_from_slice(&unit.to_le_bytes());
    }
    write_custom_epub(
        &src,
        &[
            ("OEBPS/package.opf", &opf16),
            ("OEBPS/ch.xhtml", &ch16),
            ("OEBPS/img/a.png", &tiny_png(9, 9, 9, 255)),
        ],
    );
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let (out, _) = process(&src, Settings::default(), &out_dir).unwrap();
    let mut zip = ZipArchive::new(File::open(&out).unwrap()).unwrap();
    let mut ch = String::new();
    zip.by_name("OEBPS/ch.xhtml")
        .unwrap()
        .read_to_string(&mut ch)
        .unwrap();
    assert!(ch.contains("Zażółć"));

    // Missing OPF: typed MissingOpf before conversion.
    let src2 = tmp.path().join("noopf.epub");
    {
        let file = File::create(&src2).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<container><rootfiles><rootfile full-path="OEBPS/package.opf"/></rootfiles></container>"#).unwrap();
        zip.finish().unwrap();
    }
    let err = process(&src2, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(error_code(&err), Some(ErrorCode::MissingOpf));
}

#[test]
fn r18_typed_error_codes_for_missing_opf_nan_quality_and_existing_output() {
    use nuflow_epub_optimizer::{
        encode_image,
        errors::{error_code, ErrorCode},
        optimize,
    };
    let opf: &[u8] = br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="im" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#;
    let mut entries = vec![(
        "OEBPS/ch.xhtml".to_string(),
        br#"<html><body>x</body></html>"#.to_vec(),
        false,
    )];
    let err = optimize(&mut entries, OutputFormat::Png, true, true).unwrap_err();
    assert_eq!(error_code(&err), Some(ErrorCode::MissingOpf));

    let img = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        2,
        2,
        image::Rgba([0, 0, 0, 255]),
    ));
    let nan_err = encode_image(
        &img,
        Settings {
            format: OutputFormat::Jpeg,
            quality: f32::NAN,
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(error_code(&nan_err), Some(ErrorCode::InvalidSettings));

    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("book.epub");
    write_custom_epub(
        &src,
        &[
            ("OEBPS/package.opf", opf),
            (
                "OEBPS/ch.xhtml",
                br#"<html><body><img src="img/a.png"/></body></html>"#,
            ),
            ("OEBPS/img/a.png", &tiny_png(1, 2, 3, 255)),
        ],
    );
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let (out_path, _) = process(&src, Settings::default(), &out_dir).unwrap();
    assert!(out_path.exists());
    let exists_err = process(&src, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(error_code(&exists_err), Some(ErrorCode::OutputExists));
}

fn pipeline_temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("nuflow-pipeline-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn pipeline_opf(items: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>{items}</manifest><spine><itemref idref="ch1"/></spine></package>"#
    )
    .into_bytes()
}

fn read_zip_entry(epub: &std::path::Path, name: &str) -> Option<Vec<u8>> {
    let mut zip = ZipArchive::new(File::open(epub).unwrap()).unwrap();
    let mut f = zip.by_name(name).ok()?;
    let mut out = Vec::new();
    f.read_to_end(&mut out).unwrap();
    Some(out)
}

fn zip_entry_names(epub: &std::path::Path) -> Vec<String> {
    let mut zip = ZipArchive::new(File::open(epub).unwrap()).unwrap();
    (0..zip.len())
        .map(|i| zip.by_index(i).unwrap().name().unwrap().into_owned())
        .collect()
}

/// NF-01 memory regression: a large incompressible passthrough entry (audio)
/// is spooled/streamed and preserved byte-identical; output is deterministic.
#[test]
fn large_passthrough_entry_spooled_and_preserved() {
    let dir = pipeline_temp_dir("spool");
    // 24 MiB deterministic pseudo-random bytes (incompressible, > spool
    // threshold, below ratio/entry caps).
    let mut media = vec![0u8; 24 * 1024 * 1024];
    let mut state = 0x1234_5678_9abc_def0u64;
    for chunk in media.chunks_mut(8) {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        chunk.copy_from_slice(&state.to_le_bytes()[..chunk.len()]);
    }
    let opf = pipeline_opf(r#"<item id="au" href="audio.mp3" media-type="audio/mpeg"/>"#);
    let xhtml = br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><audio src="audio.mp3"/></body></html>"#;
    let input = dir.join("big.epub");
    write_custom_epub(
        &input,
        &[
            ("OEBPS/package.opf", &opf),
            ("OEBPS/ch1.xhtml", xhtml),
            ("OEBPS/audio.mp3", &media),
        ],
    );
    let out_dir = dir.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let (output, _stats) = process(&input, Settings::default(), &out_dir).unwrap();
    assert_eq!(read_zip_entry(&output, "OEBPS/audio.mp3").unwrap(), media);
    assert_eq!(zip_entry_names(&output)[0], "mimetype");
    // No spool temp files left behind.
    let leftovers: Vec<_> = std::fs::read_dir(&out_dir)
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with(".nuflow-spool-")
        })
        .collect();
    assert!(leftovers.is_empty(), "spool leftovers: {leftovers:?}");
    std::fs::remove_dir_all(&dir).ok();
}

/// NF-01: entry-count and entry-name caps reject before decompression.
#[test]
fn archive_shape_caps_rejected() {
    let dir = pipeline_temp_dir("caps");
    let opf = pipeline_opf("");
    let xhtml = br#"<html xmlns="http://www.w3.org/1999/xhtml"><body/></html>"#;

    // Name longer than 1024 bytes.
    let long_name = format!("OEBPS/{}.xhtml", "a".repeat(1100));
    let input = dir.join("long.epub");
    write_custom_epub(
        &input,
        &[
            ("OEBPS/package.opf", &opf),
            ("OEBPS/ch1.xhtml", xhtml),
            (long_name.as_str(), xhtml),
        ],
    );
    let out_dir = dir.join("out1");
    std::fs::create_dir_all(&out_dir).unwrap();
    let err = process(&input, Settings::default(), &out_dir).unwrap_err();
    assert!(format!("{err:#}").contains("Unsafe/duplicate"), "{err:#}");

    // More than 20_000 entries.
    let input2 = dir.join("many.epub");
    {
        let file = File::create(&input2).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        for i in 0..20_001 {
            zip.start_file(format!("OEBPS/f{i}.txt"), opts).unwrap();
            zip.write_all(b"x").unwrap();
        }
        zip.finish().unwrap();
    }
    let out_dir2 = dir.join("out2");
    std::fs::create_dir_all(&out_dir2).unwrap();
    let err = process(&input2, Settings::default(), &out_dir2).unwrap_err();
    assert!(format!("{err:#}").contains("too many entries"), "{err:#}");
    std::fs::remove_dir_all(&dir).ok();
}

/// NF-06: many images convert (parallel pool), entry order is preserved and
/// two runs are byte-identical; pre-cancelled token aborts with no output.
#[test]
fn parallel_conversion_deterministic_and_cancellable() {
    let dir = pipeline_temp_dir("parallel");
    let mut items = String::new();
    let mut imgs = String::new();
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    for i in 0..12u8 {
        items.push_str(&format!(
            r#"<item id="im{i}" href="img{i}.png" media-type="image/png"/>"#
        ));
        imgs.push_str(&format!(r#"<img src="img{i}.png" alt="pic {i}"/>"#));
        entries.push((
            format!("OEBPS/img{i}.png"),
            tiny_png(
                i.wrapping_mul(17),
                255u8.wrapping_sub(i.wrapping_mul(13)),
                i.wrapping_mul(29),
                255,
            ),
        ));
    }
    let opf = pipeline_opf(&items);
    let xhtml = format!(r#"<html xmlns="http://www.w3.org/1999/xhtml"><body>{imgs}</body></html>"#)
        .into_bytes();
    let input = dir.join("imgs.epub");
    let mut all: Vec<(&str, &[u8])> =
        vec![("OEBPS/package.opf", &opf), ("OEBPS/ch1.xhtml", &xhtml)];
    for (name, bytes) in &entries {
        all.push((name.as_str(), bytes));
    }
    write_custom_epub(&input, &all);

    let mut outputs = Vec::new();
    for run in 0..2 {
        let out_dir = dir.join(format!("out{run}"));
        std::fs::create_dir_all(&out_dir).unwrap();
        let (output, stats) = process(&input, Settings::default(), &out_dir).unwrap();
        assert_eq!(stats.images, 12);
        outputs.push(std::fs::read(&output).unwrap());
        if run == 0 {
            let names = zip_entry_names(&output);
            let expected: Vec<String> = std::iter::once("mimetype".to_string())
                .chain(std::iter::once("META-INF/container.xml".to_string()))
                .chain(std::iter::once("OEBPS/package.opf".to_string()))
                .chain(std::iter::once("OEBPS/ch1.xhtml".to_string()))
                .chain((0..12).map(|i| format!("OEBPS/img{i}.jpg")))
                .collect();
            assert_eq!(names, expected);
        }
    }
    assert_eq!(
        outputs[0], outputs[1],
        "parallel output must be deterministic"
    );

    let cancel = nuflow_epub_optimizer::types::CancelToken::new();
    cancel.cancel();
    let out_dir = dir.join("out-cancel");
    std::fs::create_dir_all(&out_dir).unwrap();
    let result = nuflow_epub_optimizer::pipeline::process_cancellable(
        &input,
        Settings::default(),
        &out_dir,
        &cancel,
    );
    assert!(result.is_err());
    assert_eq!(std::fs::read_dir(&out_dir).unwrap().count(), 0);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn process_missing_and_malformed_container_return_typed_error() {
    use nuflow_epub_optimizer::errors::{error_code, ErrorCode};

    let dir = pipeline_temp_dir("missing-container");
    let out_dir = dir.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    // 1. Archive without META-INF/container.xml -> MissingContainer.
    let no_container = dir.join("no-container.epub");
    {
        let mut zip = ZipWriter::new(File::create(&no_container).unwrap());
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        zip.start_file(
            "OEBPS/package.opf",
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
        )
        .unwrap();
        zip.write_all(&pipeline_opf("")).unwrap();
        zip.finish().unwrap();
    }
    let err = process(&no_container, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(error_code(&err), Some(ErrorCode::MissingContainer));

    // 2. Archive with empty/malformed container.xml (no <rootfile>) -> MissingContainer.
    let bad_container = dir.join("bad-container.epub");
    {
        let mut zip = ZipWriter::new(File::create(&bad_container).unwrap());
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        zip.start_file(
            "META-INF/container.xml",
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
        )
        .unwrap();
        zip.write_all(
            br#"<?xml version="1.0"?><container version="1.0"><rootfiles/></container>"#,
        )
        .unwrap();
        zip.finish().unwrap();
    }
    let err2 = process(&bad_container, Settings::default(), &out_dir).unwrap_err();
    assert_eq!(error_code(&err2), Some(ErrorCode::MissingContainer));
    assert_eq!(std::fs::read_dir(&out_dir).unwrap().count(), 0);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn aud05_aud09_directory_entries_stored_and_extraction_precancel() {
    use nuflow_epub_optimizer::{
        errors::{error_code, ErrorCode},
        pipeline::process_cancellable,
        types::CancelToken,
    };

    let dir = pipeline_temp_dir("dir-stored-cancel");
    let src = dir.join("with_dir.epub");
    {
        let mut zip = ZipWriter::new(File::create(&src).unwrap());
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("mimetype", stored).unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        zip.add_directory("OEBPS/extra/", opts).unwrap();
        zip.start_file("OEBPS/package.opf", opts).unwrap();
        zip.write_all(&pipeline_opf(
            r#"<item id="im" href="img/a.png" media-type="image/png"/>"#,
        ))
        .unwrap();
        zip.start_file("OEBPS/ch1.xhtml", opts).unwrap();
        zip.write_all(
            br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.png"/></body></html>"#,
        )
        .unwrap();
        zip.start_file("OEBPS/img/a.png", opts).unwrap();
        zip.write_all(&tiny_png(4, 5, 6, 255)).unwrap();
        zip.finish().unwrap();
    }

    let out_dir = dir.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let (out_epub, _) = process(&src, Settings::default(), &out_dir).unwrap();
    validate(&out_epub, OutputFormat::Jpeg).unwrap();

    let mut out_zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    let dir_entry = out_zip.by_name("OEBPS/extra/").unwrap();
    assert!(dir_entry.is_dir());
    assert_eq!(dir_entry.compression(), CompressionMethod::Stored);

    let cancel = CancelToken::new();
    cancel.cancel();
    let cancel_out = dir.join("cancel-out");
    std::fs::create_dir_all(&cancel_out).unwrap();
    let err = process_cancellable(&src, Settings::default(), &cancel_out, &cancel).unwrap_err();
    assert_eq!(error_code(&err), Some(ErrorCode::Cancelled));
    assert_eq!(std::fs::read_dir(&cancel_out).unwrap().count(), 0);
    std::fs::remove_dir_all(&dir).ok();
}

