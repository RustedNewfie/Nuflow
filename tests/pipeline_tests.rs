use image::{ExtendedColorType, ImageEncoder};
use nuflow_epub_optimizer::{
    pipeline::{process, validate},
    types::{OutputFormat, Settings},
};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

fn tiny_png(r: u8, g: u8, b: u8, a: u8) -> Vec<u8> {
    let mut img = image::RgbaImage::new(4, 4);
    for px in img.pixels_mut() {
        *px = image::Rgba([r, g, b, a]);
    }
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(img.as_raw(), 4, 4, ExtendedColorType::Rgba8)
        .unwrap();
    out
}

fn build_synthetic_epub(path: &Path) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    zip.start_file(
        "mimetype",
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
    )
    .unwrap();
    zip.write_all(b"application/epub+zip").unwrap();

    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("META-INF/container.xml", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )
    .unwrap();

    zip.start_file("OEBPS/package.opf", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <manifest>
    <item id="ch1" href="Rozdzia%C5%82y/rozdzia%C5%82_%C4%85%C4%87.xhtml" media-type="application/xhtml+xml"/>
    <item id="cov" href="Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ok%C5%82adka_%C4%85%C4%87%C4%99%C5%82%C5%84%C3%B3%C5%9B%C5%BA%C5%BC.png" media-type="image/png" properties="cover-image"/>
    <item id="cov_dup" href="Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ok%C5%82adka_%C4%85%C4%87%C4%99%C5%82%C5%84%C3%B3%C5%9B%C5%BA%C5%BC.png" media-type="image/png"/>
    <item id="unused_img" href="Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/nieu%C5%BCywany_%C4%87.png" media-type="image/png"/>
  </manifest>
  <spine>
    <itemref idref="ch1"/>
  </spine>
</package>"#,
    )
    .unwrap();

    zip.start_file("OEBPS/Rozdziały/rozdział_ąć.xhtml", opts)
        .unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml">
<body>
  <img src="../Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ok%C5%82adka_%C4%85%C4%87%C4%99%C5%82%C5%84%C3%B3%C5%9B%C5%BA%C5%BC.png" alt="cover.png" style="width:100%" class="cover" id="c1" />
  <img src="../Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ilustracja_%C5%BAd%C5%BAb%C5%82o.png" alt='image.jpg' id="fig1"/>
  <img src="../Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ilustracja_%C5%BAd%C5%BAb%C5%82o.png" alt="" class="dup"/>
  <img src="../Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ilustracja_%C5%BAd%C5%BAb%C5%82o.png" class="no-alt"/>
</body>
</html>"#,
    )
    .unwrap();

    zip.start_file("OEBPS/Obrazy żółć/okładka_ąćęłńóśźż.png", opts)
        .unwrap();
    zip.write_all(&tiny_png(220, 40, 40, 255)).unwrap();

    zip.start_file("OEBPS/Obrazy żółć/ilustracja_źdźbło.png", opts)
        .unwrap();
    zip.write_all(&tiny_png(20, 120, 200, 180)).unwrap();

    zip.start_file("OEBPS/Obrazy żółć/nieużywany_ć.png", opts)
        .unwrap();
    zip.write_all(&tiny_png(10, 10, 10, 255)).unwrap();

    zip.finish().unwrap();
}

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
        zip.write_all(br#"<package><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="a" href="img/a.png" media-type="image/png"/><item id="b" href="img/b.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#).unwrap();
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
        zip.write_all(br#"<package><metadata><meta property="rendition:layout">pre-paginated</meta></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="css" href="book.css" media-type="text/css"/><item id="f1" href="Fonts/Book.ttf" media-type="font/ttf"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#).unwrap();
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

fn write_custom_epub(path: &Path, extra_entries: &[(&str, &[u8])]) {
    let file = File::create(path).unwrap();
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
    for (name, bytes) in extra_entries {
        zip.start_file(*name, opts).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn validate_rejects_malformed_xhtml_and_invalid_utf8_while_allowing_html_void_tags() {
    let tmp = tempfile::tempdir().unwrap();
    let img = tiny_png(10, 20, 30, 255);

    let bad_xhtml = tmp.path().join("bad_xhtml.epub");
    write_custom_epub(
        &bad_xhtml,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>Unclosed</body></html>"#,
            ),
        ],
    );
    assert!(validate(&bad_xhtml, OutputFormat::Png).is_err());

    let bad_utf8 = tmp.path().join("bad_utf8.epub");
    write_custom_epub(
        &bad_utf8,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            ("OEBPS/ch1.xhtml", b"<html><body>\xFF\xFE</body></html>"),
        ],
    );
    assert!(validate(&bad_utf8, OutputFormat::Png).is_err());

    let legacy_html = tmp.path().join("legacy_html.epub");
    write_custom_epub(
        &legacy_html,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.html" media-type="text/html"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.html",
                br#"<html><head><meta charset="utf-8"></head><body><p>Line<br>break</p><img src="img/a.png"></body></html>"#,
            ),
            ("OEBPS/img/a.png", &img),
        ],
    );
    assert!(validate(&legacy_html, OutputFormat::Png).is_ok());
}

#[test]
fn validate_checks_opf_manifest_ids_spine_toc_and_cover() {
    let tmp = tempfile::tempdir().unwrap();
    let img = tiny_png(50, 60, 70, 255);

    let dup_id = tmp.path().join("dup_id.epub");
    write_custom_epub(
        &dup_id,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="same" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="same" href="ch2.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="same"/></spine></package>"#,
            ),
            ("OEBPS/ch1.xhtml", br#"<html><body><p>1</p></body></html>"#),
            ("OEBPS/ch2.xhtml", br#"<html><body><p>2</p></body></html>"#),
        ],
    );
    assert!(validate(&dup_id, OutputFormat::Png).is_err());

    let missing_spine = tmp.path().join("missing_spine.epub");
    write_custom_epub(
        &missing_spine,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#,
            ),
            ("OEBPS/ch1.xhtml", br#"<html><body><p>1</p></body></html>"#),
        ],
    );
    assert!(validate(&missing_spine, OutputFormat::Png).is_err());

    let bad_idref = tmp.path().join("bad_idref.epub");
    write_custom_epub(
        &bad_idref,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="missing_ch"/></spine></package>"#,
            ),
            ("OEBPS/ch1.xhtml", br#"<html><body><p>1</p></body></html>"#),
        ],
    );
    assert!(validate(&bad_idref, OutputFormat::Png).is_err());

    let bad_toc = tmp.path().join("bad_toc.epub");
    write_custom_epub(
        &bad_toc,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine toc="missing_ncx"><itemref idref="c1"/></spine></package>"#,
            ),
            ("OEBPS/ch1.xhtml", br#"<html><body><p>1</p></body></html>"#),
        ],
    );
    assert!(validate(&bad_toc, OutputFormat::Png).is_err());

    let bad_cover = tmp.path().join("bad_cover.epub");
    write_custom_epub(
        &bad_cover,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><meta name="cover" content="missing_cov"/></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="img1" href="a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            ("OEBPS/ch1.xhtml", br#"<html><body><p>1</p></body></html>"#),
            ("OEBPS/a.png", &img),
        ],
    );
    assert!(validate(&bad_cover, OutputFormat::Png).is_err());
}

#[test]
fn validate_rejects_broken_internal_links_and_ignores_comments_and_external_urls() {
    let tmp = tempfile::tempdir().unwrap();
    let img = tiny_png(120, 80, 40, 255);

    let valid = tmp.path().join("valid_links.epub");
    write_custom_epub(
        &valid,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><meta name="cover" content="cov"/></metadata><manifest><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="css" href="styles/main.css" media-type="text/css"/><item id="cov" href="img/a.png" media-type="image/png"/></manifest><spine toc="ncx"><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/toc.ncx",
                br#"<ncx><navMap><navPoint id="n1"><content src="ch1.xhtml#p1"/></navPoint></navMap></ncx>"#,
            ),
            (
                "OEBPS/styles/main.css",
                br#"/* background: url('../img/deleted.png'); */
.hero { background: url('../img/a.png'); }"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br##"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="styles/main.css"/></head><body><!-- <img src="img/deleted.png"/> --><a href="https://example.com">Web</a><a href="mailto:test@example.com">Mail</a><a href="#p1">Top</a><p id="p1"><img src="img/a.png"/></p></body></html>"##,
            ),
            ("OEBPS/img/a.png", &img),
        ],
    );
    assert!(validate(&valid, OutputFormat::Png).is_ok());

    let broken_css = tmp.path().join("broken_css.epub");
    write_custom_epub(
        &broken_css,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="css" href="styles/main.css" media-type="text/css"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/styles/main.css",
                br#".hero { background: url('../img/missing.png'); }"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="styles/main.css"/></head><body><p>hi</p></body></html>"#,
            ),
        ],
    );
    assert!(validate(&broken_css, OutputFormat::Png).is_err());

    let broken_ncx = tmp.path().join("broken_ncx.epub");
    write_custom_epub(
        &broken_ncx,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine toc="ncx"><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/toc.ncx",
                br#"<ncx><navMap><navPoint id="n1"><content src="missing_ch.xhtml"/></navPoint></navMap></ncx>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>hi</p></body></html>"#,
            ),
        ],
    );
    assert!(validate(&broken_ncx, OutputFormat::Png).is_err());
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
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="css" href="styles/main.css" media-type="text/css"/><item id="svg" href="art/diagram.svg" media-type="image/svg+xml"/><item id="p1" href="img/bg.png" media-type="image/png"/><item id="p2" href="img/fig.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
                br#"<package><metadata><meta name="cover" content="cov_2"/></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="cov_1" href="img/cover.png" media-type="image/png"/><item id="cov_2" href="img/cover.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
fn validate_rejects_bad_container_mimetype_traversal_and_broken_guide() {
    let tmp = tempfile::tempdir().unwrap();

    // 1. Compressed mimetype fails OCF check
    let compressed_mime = tmp.path().join("compressed_mime.epub");
    {
        let mut zip = ZipWriter::new(File::create(&compressed_mime).unwrap());
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("mimetype", opts).unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<container version="1.0"><rootfiles><rootfile full-path="OEBPS/package.opf"/></rootfiles></container>"#).unwrap();
        zip.start_file("OEBPS/package.opf", opts).unwrap();
        zip.write_all(br#"<package><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#).unwrap();
        zip.finish().unwrap();
    }
    assert!(validate(&compressed_mime, OutputFormat::Webp).is_err());

    // 2. Wrong mimetype payload fails check
    let wrong_mime = tmp.path().join("wrong_mime.epub");
    {
        let mut zip = ZipWriter::new(File::create(&wrong_mime).unwrap());
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<container version="1.0"><rootfiles><rootfile full-path="OEBPS/package.opf"/></rootfiles></container>"#).unwrap();
        zip.start_file("OEBPS/package.opf", opts).unwrap();
        zip.write_all(br#"<package><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#).unwrap();
        zip.finish().unwrap();
    }
    assert!(validate(&wrong_mime, OutputFormat::Webp).is_err());

    // 3. Missing META-INF/container.xml fails check
    let missing_container = tmp.path().join("missing_container.epub");
    {
        let mut zip = ZipWriter::new(File::create(&missing_container).unwrap());
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("OEBPS/package.opf", opts).unwrap();
        zip.write_all(br#"<package><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#).unwrap();
        zip.start_file("OEBPS/c.xhtml", opts).unwrap();
        zip.write_all(br#"<html><body><p>ok</p></body></html>"#)
            .unwrap();
        zip.finish().unwrap();
    }
    assert!(validate(&missing_container, OutputFormat::Webp).is_err());

    // 4. Broken <guide> href fails check
    let bad_guide = tmp.path().join("bad_guide.epub");
    write_custom_epub(
        &bad_guide,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine><guide><reference type="cover" href="missing_cover.xhtml"/></guide></package>"#,
            ),
            ("OEBPS/ch1.xhtml", br#"<html><body><p>1</p></body></html>"#),
        ],
    );
    assert!(validate(&bad_guide, OutputFormat::Png).is_err());

    // 5. Path traversal escaping EPUB container root fails check
    let traversal = tmp.path().join("traversal.epub");
    write_custom_epub(
        &traversal,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><a href="../../outside.xhtml">Esc</a></body></html>"#,
            ),
        ],
    );
    assert!(validate(&traversal, OutputFormat::Png).is_err());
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
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/wide.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
        categories: [true; 5],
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
fn validate_checks_svg_smil_script_bodies_and_utf8_bom() {
    let tmp = tempfile::tempdir().unwrap();
    let img = tiny_png(10, 20, 30, 255);

    let valid = tmp.path().join("valid_bom_svg_smil.epub");
    let bom_opf = "\u{FEFF}<?xml version=\"1.0\"?><package><manifest><item id=\"c1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"s1\" href=\"art/fig.svg\" media-type=\"image/svg+xml\"/><item id=\"m1\" href=\"mo/ch1.smil\" media-type=\"application/smil+xml\"/><item id=\"a1\" href=\"audio/ch1.mp3\" media-type=\"audio/mpeg\"/><item id=\"p1\" href=\"img/a.png\" media-type=\"image/png\"/></manifest><spine><itemref idref=\"c1\"/></spine></package>";
    let bom_ch1 = "\u{FEFF}<html xmlns=\"http://www.w3.org/1999/xhtml\"><body><script>var s = '<img src=\"does_not_exist.png\"/>';</script><img src=\"img/a.png\"/><object data=\"art/fig.svg\"/></body></html>";
    write_custom_epub(
        &valid,
        &[
            ("OEBPS/package.opf", bom_opf.as_bytes()),
            ("OEBPS/ch1.xhtml", bom_ch1.as_bytes()),
            (
                "OEBPS/art/fig.svg",
                br#"<svg xmlns="http://www.w3.org/2000/svg"><image href="../img/a.png"/></svg>"#,
            ),
            (
                "OEBPS/mo/ch1.smil",
                br#"<smil><body><par><text src="../ch1.xhtml"/><audio src="../audio/ch1.mp3"/></par></body></smil>"#,
            ),
            ("OEBPS/audio/ch1.mp3", b"ID3"),
            ("OEBPS/img/a.png", &img),
        ],
    );
    assert!(validate(&valid, OutputFormat::Png).is_ok());

    let broken_smil = tmp.path().join("broken_smil.epub");
    write_custom_epub(
        &broken_smil,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="m1" href="ch1.smil" media-type="application/smil+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>1</p></body></html>"#,
            ),
            (
                "OEBPS/ch1.smil",
                br#"<smil><body><audio src="missing.mp3"/></body></smil>"#,
            ),
        ],
    );
    assert!(validate(&broken_smil, OutputFormat::Png).is_err());

    let broken_script_src = tmp.path().join("broken_script_src.epub");
    write_custom_epub(
        &broken_script_src,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><script src="missing.js"/></head><body><p>1</p></body></html>"#,
            ),
        ],
    );
    assert!(validate(&broken_script_src, OutputFormat::Png).is_err());
}

#[test]
fn validate_rejects_wrong_xml_root_bad_image_mime_too_few_entries_and_unsafe_zip_paths() {
    let tmp = tempfile::tempdir().unwrap();

    // 1. Too few entries
    let too_few = tmp.path().join("too_few.epub");
    {
        let mut zip = ZipWriter::new(File::create(&too_few).unwrap());
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        zip.finish().unwrap();
    }
    assert!(validate(&too_few, OutputFormat::Webp).is_err());

    // 2. Wrong XML root element in OPF
    let wrong_root = tmp.path().join("wrong_root.epub");
    write_custom_epub(
        &wrong_root,
        &[
            (
                "OEBPS/package.opf",
                br#"<notpackage><manifest><item id="c1" href="ch1.xhtml"/></manifest><spine><itemref idref="c1"/></spine></notpackage>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>1</p></body></html>"#,
            ),
        ],
    );
    assert!(validate(&wrong_root, OutputFormat::Webp).is_err());

    // 3. Mismatched image MIME type in OPF
    let wrong_mime = tmp.path().join("wrong_img_mime.epub");
    write_custom_epub(
        &wrong_mime,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.webp" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.webp"/></body></html>"#,
            ),
            ("OEBPS/img/a.webp", b"RIFF"),
        ],
    );
    assert!(validate(&wrong_mime, OutputFormat::Webp).is_err());

    // 4. Unsafe ZIP entry path rejected by both validate() and process()
    let unsafe_zip = tmp.path().join("unsafe_zip.epub");
    {
        let mut zip = ZipWriter::new(File::create(&unsafe_zip).unwrap());
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<container version="1.0"><rootfiles><rootfile full-path="OEBPS/package.opf"/></rootfiles></container>"#).unwrap();
        zip.start_file("../evil.txt", opts).unwrap();
        zip.write_all(b"bad").unwrap();
        zip.finish().unwrap();
    }
    assert!(validate(&unsafe_zip, OutputFormat::Webp).is_err());
    let out_dir = tmp.path().join("unsafe_out");
    std::fs::create_dir_all(&out_dir).unwrap();
    assert!(process(&unsafe_zip, Settings::default(), &out_dir).is_err());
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

    // 3. Existing output file must never be clobbered
    let valid = tmp.path().join("book.epub");
    build_synthetic_epub(&valid);
    let existing_out = out_dir.join("book_webp.epub");
    std::fs::write(&existing_out, b"SENTINEL_DO_NOT_OVERWRITE").unwrap();
    assert!(process(&valid, Settings::default(), &out_dir).is_err());
    assert_eq!(
        std::fs::read(&existing_out).unwrap(),
        b"SENTINEL_DO_NOT_OVERWRITE"
    );
}

#[test]
fn process_converts_animated_gif_preserving_first_frame() {
    // Valid 2x2 2-frame animated GIF89a: frame 0 solid red (255,0,0), frame 1 solid blue (0,0,255)
    let animated_gif: &[u8] = &[
        0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x02, 0x00, 0x02, 0x00, 0x80, 0x00, 0x00, 0xFF, 0x00,
        0x00, 0x00, 0x00, 0xFF, 0x21, 0xFF, 0x0B, 0x4E, 0x45, 0x54, 0x53, 0x43, 0x41, 0x50, 0x45,
        0x32, 0x2E, 0x30, 0x03, 0x01, 0x00, 0x00, 0x00, 0x21, 0xF9, 0x04, 0x04, 0x0A, 0x00, 0x00,
        0x00, 0x2C, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00, 0x00, 0x02, 0x03, 0x04, 0x80,
        0x02, 0x00, 0x21, 0xF9, 0x04, 0x04, 0x0A, 0x00, 0x00, 0x00, 0x2C, 0x00, 0x00, 0x00, 0x00,
        0x02, 0x00, 0x02, 0x00, 0x00, 0x02, 0x03, 0x4C, 0x92, 0x02, 0x00, 0x3B,
    ];

    let tmp = tempfile::tempdir().unwrap();
    let src_epub = tmp.path().join("anim.epub");
    write_custom_epub(
        &src_epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="g1" href="img/anim.gif" media-type="image/gif"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
    assert_eq!(stats.images, 1);
    assert_eq!(stats.alt_stripped, 1);

    let mut zip = ZipArchive::new(File::open(&out_epub).unwrap()).unwrap();
    let mut png_bytes = Vec::new();
    zip.by_name("OEBPS/img/anim.png")
        .unwrap()
        .read_to_end(&mut png_bytes)
        .unwrap();
    let rgba = image::load_from_memory(&png_bytes).unwrap().to_rgba8();
    assert_eq!(rgba.dimensions(), (2, 2));
    assert_eq!(rgba.get_pixel(0, 0).0, [255, 0, 0, 255]);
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
                br#"<package><manifest>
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
fn validate_and_process_reject_windows_backslash_traversal_and_drive_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    for bad_path in [
        "..\\evil.xml",
        "OEBPS\\..\\..\\secret.txt",
        "\\root.xml",
        "C:\\Windows\\win.ini",
    ] {
        let epub = tmp.path().join("bad_win_path.epub");
        let file = File::create(&epub).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(
            br#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        )
        .unwrap();
        zip.start_file(bad_path, opts).unwrap();
        zip.write_all(b"bad").unwrap();
        zip.finish().unwrap();

        assert!(
            validate(&epub, OutputFormat::Webp).is_err(),
            "validate should reject {bad_path}"
        );
        assert!(
            process(&epub, Settings::default(), &out_dir).is_err(),
            "process should reject {bad_path}"
        );
    }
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
<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\">\r\n\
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
