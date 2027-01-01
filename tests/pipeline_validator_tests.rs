mod common;

use common::{tiny_png, write_custom_epub};
use nuflow_epub_optimizer::{
    errors::{error_code, ErrorCode},
    pipeline::{process, validate},
    types::{OutputFormat, Settings},
};
use std::{fs::File, io::Write};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.html" media-type="text/html"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="same" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="same" href="ch2.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="same"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="missing_ch"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine toc="missing_ncx"><itemref idref="c1"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><meta name="cover" content="missing_cov"/></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="img1" href="a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><meta name="cover" content="cov"/></metadata><manifest><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="css" href="styles/main.css" media-type="text/css"/><item id="cov" href="img/a.png" media-type="image/png"/></manifest><spine toc="ncx"><itemref idref="c1"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="css" href="styles/main.css" media-type="text/css"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine toc="ncx"><itemref idref="c1"/></spine></package>"#,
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
        zip.write_all(br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#).unwrap();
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
        zip.write_all(br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#).unwrap();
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
        zip.write_all(br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#).unwrap();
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine><guide><reference type="cover" href="missing_cover.xhtml"/></guide></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
fn validate_checks_svg_smil_script_bodies_and_utf8_bom() {
    let tmp = tempfile::tempdir().unwrap();
    let img = tiny_png(10, 20, 30, 255);

    let valid = tmp.path().join("valid_bom_svg_smil.epub");
    let bom_opf = "\u{FEFF}<?xml version=\"1.0\"?><package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id=\"c1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"s1\" href=\"art/fig.svg\" media-type=\"image/svg+xml\"/><item id=\"m1\" href=\"mo/ch1.smil\" media-type=\"application/smil+xml\"/><item id=\"a1\" href=\"audio/ch1.mp3\" media-type=\"audio/mpeg\"/><item id=\"p1\" href=\"img/a.png\" media-type=\"image/png\"/></manifest><spine><itemref idref=\"c1\"/></spine></package>";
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="m1" href="ch1.smil" media-type="application/smil+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.webp" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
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
fn validate_accepts_uppercase_content_opf_and_skips_revalidating_it_as_xhtml() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("upper_opf_valid.epub");
    let img = tiny_png(20, 40, 60, 255);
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
    zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/CONTENT.OPF" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
    zip.start_file("OEBPS/CONTENT.OPF", opts).unwrap();
    zip.write_all(br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#).unwrap();
    zip.start_file("OEBPS/ch1.xhtml", opts).unwrap();
    zip.write_all(
        br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.png"/></body></html>"#,
    )
    .unwrap();
    zip.start_file("OEBPS/img/a.png", opts).unwrap();
    zip.write_all(&img).unwrap();
    zip.finish().unwrap();

    assert!(validate(&epub, OutputFormat::Png).is_ok());
}

#[test]
fn validate_rejects_oversized_mimetype_entry() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("oversized_mime.epub");
    let file = File::create(&epub).unwrap();
    let mut zip = ZipWriter::new(file);
    zip.start_file(
        "mimetype",
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
    )
    .unwrap();
    let mut mime = b"application/epub+zip".to_vec();
    mime.resize(512, b' ');
    zip.write_all(&mime).unwrap();
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("META-INF/container.xml", opts).unwrap();
    zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
    zip.start_file("OEBPS/package.opf", opts).unwrap();
    zip.write_all(br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#).unwrap();
    zip.finish().unwrap();

    assert!(validate(&epub, OutputFormat::Jpeg).is_err());
}

#[test]
fn validate_handles_non_ascii_after_percent_in_fragment_without_panicking() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("pct_utf8.epub");
    write_custom_epub(
        &epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                "<html xmlns=\"http://www.w3.org/1999/xhtml\"><body><a href=\"#%aé\">x</a></body></html>".as_bytes(),
            ),
        ],
    );
    let err = validate(&epub, OutputFormat::Jpeg).unwrap_err();
    assert!(format!("{err:#}").contains("fragment"), "{err:#}");
}

#[test]
fn validate_rejects_excessive_entry_name_length() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("long_name.epub");
    let long_name = format!("OEBPS/{}.txt", "x".repeat(1100));
    write_custom_epub(
        &epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>ok</p></body></html>"#,
            ),
            (long_name.as_str(), b"x"),
        ],
    );
    let err = validate(&epub, OutputFormat::Jpeg).unwrap_err();
    assert!(format!("{err:#}").contains("length limit"), "{err:#}");
}

#[test]
fn validate_rejects_mimetype_dir_and_handles_nested_metadata() {
    let tmp = tempfile::tempdir().unwrap();

    // Directory named mimetype at index 0 must be rejected.
    let mime_dir = tmp.path().join("mime_dir.epub");
    {
        let mut zip = ZipWriter::new(File::create(&mime_dir).unwrap());
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zip.add_directory("mimetype", opts).unwrap();
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<container version="1.0"><rootfiles><rootfile full-path="OEBPS/package.opf"/></rootfiles></container>"#).unwrap();
        zip.start_file("OEBPS/package.opf", opts).unwrap();
        zip.write_all(br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#).unwrap();
        zip.finish().unwrap();
    }
    assert!(validate(&mime_dir, OutputFormat::Jpeg).is_err());

    // Nested <metadata> inside <metadata> must not prematurely close outer metadata scope.
    let nested_meta = tmp.path().join("nested_meta.epub");
    write_custom_epub(
        &nested_meta,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><metadata/><dc:title>Book</dc:title><dc:identifier>urn:test:nested</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>ok</p></body></html>"#,
            ),
        ],
    );
    assert!(validate(&nested_meta, OutputFormat::Jpeg).is_ok());
}

#[test]
fn validate_rejects_nul_entry_and_duplicate_directory_entries() {
    let tmp = tempfile::tempdir().unwrap();

    // R4-10: ZIP entry name containing NUL byte must fail validation.
    let nul_epub = tmp.path().join("nul_entry.epub");
    write_custom_epub(
        &nul_epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>ok</p></body></html>"#,
            ),
            ("OEBPS/bad\0.txt", b"x"),
        ],
    );
    let nul_err = validate(&nul_epub, OutputFormat::Jpeg).unwrap_err();
    assert!(
        format!("{nul_err:#}").contains("Unsafe ZIP entry"),
        "{nul_err:#}"
    );

    // R4-10: duplicate/case-colliding directory entries must fail validation just like process().
    let dup_dir_epub = tmp.path().join("dup_dir.epub");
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
        zip.add_directory("OEBPS/extra/", opts).unwrap();
        zip.add_directory("OEBPS/EXTRA/", opts).unwrap();
        zip.finish().unwrap();
    }
    let dir_err = validate(&dup_dir_epub, OutputFormat::Jpeg).unwrap_err();
    assert!(
        format!("{dir_err:#}").contains("Duplicate ZIP entry"),
        "{dir_err:#}"
    );
}

#[test]
fn validate_round5_ignores_url_text_inside_css_strings() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("css_quoted_url.epub");
    write_custom_epub(
        &epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="s1" href="style.css" media-type="text/css"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="style.css"/></head><body><p>ok</p></body></html>"#,
            ),
            (
                "OEBPS/style.css",
                br#".demo::before { content: "url(missing.png)"; }"#,
            ),
        ],
    );
    assert!(validate(&epub, OutputFormat::Jpeg).is_ok());

    let broken = tmp.path().join("css_real_broken_url.epub");
    write_custom_epub(
        &broken,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="s1" href="style.css" media-type="text/css"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="style.css"/></head><body><p>ok</p></body></html>"#,
            ),
            (
                "OEBPS/style.css",
                br#".demo { background: url('missing.png'); }"#,
            ),
        ],
    );
    assert!(validate(&broken, OutputFormat::Jpeg).is_err());
}

#[test]
fn validate_round6_ignores_prefixed_url_ident() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("prefixed_url.epub");
    write_custom_epub(
        &epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="s1" href="style.css" media-type="text/css"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="style.css"/></head><body><p>ok</p></body></html>"#,
            ),
            (
                "OEBPS/style.css",
                ".a { --x: myurl(missing.png); --y: éurl(missing2.png); }".as_bytes(),
            ),
        ],
    );
    assert!(validate(&epub, OutputFormat::Jpeg).is_ok());

    let broken = tmp.path().join("real_url_after_utf8.epub");
    write_custom_epub(
        &broken,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="s1" href="style.css" media-type="text/css"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="style.css"/></head><body><p>ok</p></body></html>"#,
            ),
            (
                "OEBPS/style.css",
                ".a { --x: é; background: url(missing.png); }".as_bytes(),
            ),
        ],
    );
    assert!(validate(&broken, OutputFormat::Jpeg).is_err());
}

#[test]
fn validate_round7_rejects_root_relative_uris_missing_media_type_and_ignores_script_style() {
    let tmp = tempfile::tempdir().unwrap();
    let img = tiny_png(8, 8, 8, 255);

    // RS-10: root-relative href starting with '/' must be rejected rather than ignored as external.
    let root_rel = tmp.path().join("root_rel.epub");
    write_custom_epub(
        &root_rel,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="/OEBPS/img/a.png"/></body></html>"#,
            ),
            ("OEBPS/img/a.png", &img),
        ],
    );
    assert!(validate(&root_rel, OutputFormat::Png).is_err());

    // RS-10: OPF manifest <item> missing media-type or href must fail validation.
    let missing_mt = tmp.path().join("missing_media_type.epub");
    write_custom_epub(
        &missing_mt,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>ok</p></body></html>"#,
            ),
        ],
    );
    assert!(validate(&missing_mt, OutputFormat::Png).is_err());

    // RS-10: nested <style> inside <script> must not decrement/desync outer style tracking.
    let script_with_style = tmp.path().join("script_with_style.epub");
    write_custom_epub(
        &script_with_style,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><script><style>.ok { color: #111; }</style>var x = 'url(missing.png)';</script></head><body><p>ok</p></body></html>"#,
            ),
        ],
    );
    assert!(validate(&script_with_style, OutputFormat::Png).is_ok());
}

#[test]
fn validate_accepts_legacy_a_name_anchor_fragment_links() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("name_anchor.epub");
    write_custom_epub(
        &epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br##"<html xmlns="http://www.w3.org/1999/xhtml"><body><a href="#sec1">Go to Sec 1</a><p><a name="sec1"/>Section 1 Content</p></body></html>"##,
            ),
        ],
    );
    assert!(validate(&epub, OutputFormat::Webp).is_ok());
}

#[test]
fn validate_accepts_dtbook_spine_media_type() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("dtbook.epub");
    write_custom_epub(
        &epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="dt" href="book.xml" media-type="application/x-dtbook+xml"/></manifest><spine><itemref idref="dt"/></spine></package>"#,
            ),
            (
                "OEBPS/book.xml",
                br#"<dtbook version="2005-3"><head/><book><frontmatter/><bodymatter><level1><p>Content</p></level1></bodymatter></book></dtbook>"#,
            ),
        ],
    );
    assert!(validate(&epub, OutputFormat::Webp).is_ok());
}

#[test]
fn validate_rejects_import_without_whitespace_before_quote() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("import_no_space.epub");
    write_custom_epub(
        &epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="s1" href="style.css" media-type="text/css"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="style.css"/></head><body><p>ok</p></body></html>"#,
            ),
            ("OEBPS/style.css", br#"@import"missing.css";"#),
        ],
    );
    assert!(validate(&epub, OutputFormat::Webp).is_err());
}

#[test]
fn process_reports_malformed_opf_xml_instead_of_missing_metadata() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("malformed_opf.epub");
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    write_custom_epub(
        &epub,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>Broken</metadata></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>ok</p></body></html>"#,
            ),
        ],
    );
    let err = process(&epub, Settings::default(), &out_dir).unwrap_err();
    let msg = format!("{err:#}");
    assert!(
        msg.contains("Malformed OPF"),
        "expected Malformed OPF error, got: {msg}"
    );
}

#[test]
fn validate_and_process_reject_windows_reserved_and_trailing_dot_zip_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    for bad_path in [
        "OEBPS/CON",
        "OEBPS/NUL.txt",
        "OEBPS/com1.xhtml",
        "OEBPS/dir./a.xhtml",
        "OEBPS/space /a.xhtml",
    ] {
        let epub = tmp.path().join("reserved.epub");
        write_custom_epub(
            &epub,
            &[
                (
                    "OEBPS/package.opf",
                    br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
                ),
                (
                    "OEBPS/ch1.xhtml",
                    br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>ok</p></body></html>"#,
                ),
                (bad_path, b"x"),
            ],
        );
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
fn nf2_03_validate_rejects_crc_corrupt_binary_entry() {
    let opf_png: &[u8] = br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#;
    let ch1: &[u8] =
        br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.png"/></body></html>"#;
    let tmp = tempfile::tempdir().unwrap();
    let book = tmp.path().join("crc.epub");
    // Stored (uncompressed) image entry so a byte flip hits payload, not the
    // deflate stream: only the CRC-32 check can catch it (NF2-03).
    let img = tiny_png(9, 9, 9, 255);
    {
        let file = File::create(&book).unwrap();
        let mut zip = ZipWriter::new(file);
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zip.start_file("mimetype", stored).unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        zip.start_file("META-INF/container.xml", stored).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        zip.start_file("OEBPS/package.opf", stored).unwrap();
        zip.write_all(opf_png).unwrap();
        zip.start_file("OEBPS/ch1.xhtml", stored).unwrap();
        zip.write_all(ch1).unwrap();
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
    let opf_png: &[u8] = br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#;
    let ch1: &[u8] =
        br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.png"/></body></html>"#;
    let tmp = tempfile::tempdir().unwrap();
    // PNG signature + IHDR-ish bytes but no IEND: corrupt beyond the header.
    let mut img = tiny_png(1, 2, 3, 255);
    img.truncate(img.len() - 12);
    let book = tmp.path().join("trunc.epub");
    write_custom_epub(
        &book,
        &[
            ("OEBPS/package.opf", opf_png),
            ("OEBPS/ch1.xhtml", ch1),
            ("OEBPS/img/a.png", &img),
        ],
    );
    let err = validate(&book, OutputFormat::Png).unwrap_err();
    assert!(
        format!("{err:#}").contains("IEND"),
        "expected IEND failure, got {err:#}"
    );
}

#[test]
fn nf2_16_validate_rejects_excessive_xml_nesting() {
    let opf_png: &[u8] = br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#;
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
            ("OEBPS/package.opf", opf_png),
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

#[test]
fn nf09_broken_fragment_and_missing_metadata_rejected() {
    let opf: &[u8] = br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="im" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#;
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("frag.epub");
    write_custom_epub(
        &src,
        &[
            ("OEBPS/package.opf", opf),
            (
                "OEBPS/ch.xhtml",
                br##"<html><body><a href="#nowhere">x</a><img src="img/a.png"/></body></html>"##,
            ),
            ("OEBPS/img/a.png", &tiny_png(1, 1, 1, 255)),
        ],
    );
    let err = validate(&src, OutputFormat::Png).unwrap_err();
    assert!(format!("{err:#}").contains("fragment"), "{err:#}");

    let src2 = tmp.path().join("nometa.epub");
    write_custom_epub(
        &src2,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch"/></spine></package>"#,
            ),
            ("OEBPS/ch.xhtml", br#"<html><body>x</body></html>"#),
        ],
    );
    let err = validate(&src2, OutputFormat::Png).unwrap_err();
    assert!(format!("{err:#}").contains("dc:title"), "{err:#}");
}

#[test]
fn r04_validator_handles_html_void_tags_xml_id_and_query_fragments() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("html_ids.epub");
    let opf = br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:r04</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.html" media-type="text/html"/><item id="im" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#;
    write_custom_epub(
        &src,
        &[
            ("OEBPS/package.opf", opf),
            (
                "OEBPS/ch.html",
                br##"<html><body><div><br><span xml:id="target">ok</span></div><a href="#target?v=1">go</a><img src="img/a.png"></body></html>"##,
            ),
            ("OEBPS/img/a.png", &tiny_png(2, 2, 2, 255)),
        ],
    );
    validate(&src, OutputFormat::Png).unwrap();
}

#[test]
fn aud20_validator_css_image_set_and_bmp_tiff_header_bounds() {
    let tmp = tempfile::tempdir().unwrap();
    let img_a = tiny_png(10, 20, 30, 255);
    let img_b = tiny_png(40, 50, 60, 255);

    // 1. Valid CSS image-set() referencing two PNGs and a `type("image/png")` hint passes.
    let valid_iset = tmp.path().join("valid_image_set.epub");
    write_custom_epub(
        &valid_iset,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:iset:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="s1" href="style.css" media-type="text/css"/><item id="p1" href="img/a.png" media-type="image/png"/><item id="p2" href="img/b.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="style.css"/></head><body><div class="hero">ok</div></body></html>"#,
            ),
            (
                "OEBPS/style.css",
                br#".hero { background-image: image-set("img/a.png" 1x, url("img/b.png") 2x type("image/png")); }"#,
            ),
            ("OEBPS/img/a.png", &img_a),
            ("OEBPS/img/b.png", &img_b),
        ],
    );
    validate(&valid_iset, OutputFormat::Png).unwrap();

    // 2. Broken bare image-set() candidate inside -webkit-image-set() must fail validation.
    let broken_iset = tmp.path().join("broken_image_set.epub");
    write_custom_epub(
        &broken_iset,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:iset:2</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="s1" href="style.css" media-type="text/css"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" href="style.css"/></head><body><div class="hero">ok</div></body></html>"#,
            ),
            (
                "OEBPS/style.css",
                br#".hero { background-image: -webkit-image-set("img/missing.png" 1x); }"#,
            ),
        ],
    );
    assert!(validate(&broken_iset, OutputFormat::Png).is_err());

    // 3. Truncated BMP (declares 4096 bytes in header, only 20 bytes present) must fail,
    // while a valid 64-byte BMP matching bfSize passes.
    let mut bad_bmp = vec![0u8; 20];
    bad_bmp[0..2].copy_from_slice(b"BM");
    bad_bmp[2..6].copy_from_slice(&4096u32.to_le_bytes());
    let bmp_trunc = tmp.path().join("bad_bmp.epub");
    write_custom_epub(
        &bmp_trunc,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:bmp:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="b1" href="img/a.bmp" media-type="image/bmp"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.bmp"/></body></html>"#,
            ),
            ("OEBPS/img/a.bmp", &bad_bmp),
        ],
    );
    assert!(validate(&bmp_trunc, OutputFormat::Png).is_err());

    let mut good_bmp = vec![0u8; 64];
    good_bmp[0..2].copy_from_slice(b"BM");
    good_bmp[2..6].copy_from_slice(&64u32.to_le_bytes());
    let bmp_ok = tmp.path().join("good_bmp.epub");
    write_custom_epub(
        &bmp_ok,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:bmp:2</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="b1" href="img/a.bmp" media-type="image/bmp"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.bmp"/></body></html>"#,
            ),
            ("OEBPS/img/a.bmp", &good_bmp),
        ],
    );
    validate(&bmp_ok, OutputFormat::Png).unwrap();

    // 4. Truncated TIFF (IFD offset past end of entry) fails; minimal bounded TIFF passes.
    let mut bad_tiff = vec![0u8; 16];
    bad_tiff[0..4].copy_from_slice(b"II*\0");
    bad_tiff[4..8].copy_from_slice(&128u32.to_le_bytes());
    let tiff_trunc = tmp.path().join("bad_tiff.epub");
    write_custom_epub(
        &tiff_trunc,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:tiff:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="t1" href="img/a.tif" media-type="image/tiff"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.tif"/></body></html>"#,
            ),
            ("OEBPS/img/a.tif", &bad_tiff),
        ],
    );
    assert!(validate(&tiff_trunc, OutputFormat::Png).is_err());

    let mut good_tiff = vec![0u8; 16];
    good_tiff[0..4].copy_from_slice(b"II*\0");
    good_tiff[4..8].copy_from_slice(&8u32.to_le_bytes());
    let tiff_ok = tmp.path().join("good_tiff.epub");
    write_custom_epub(
        &tiff_ok,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:tiff:2</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="t1" href="img/a.tif" media-type="image/tiff"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.tif"/></body></html>"#,
            ),
            ("OEBPS/img/a.tif", &good_tiff),
        ],
    );
    validate(&tiff_ok, OutputFormat::Png).unwrap();
}

