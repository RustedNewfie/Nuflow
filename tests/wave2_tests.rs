#[allow(dead_code)]
mod common;
use common::tiny_png;
use nuflow_epub_optimizer::{
    app::{format_error_localized, spawn_batch_worker_cancellable, BatchMode, WorkerEvent},
    clean_img_alt, convert_entries, detect_image_traits, drop_unsupported_layout, encode_image,
    errors::{error_code, ErrorCode},
    i18n::Language,
    optimize,
    pipeline::{process, validate},
    reconcile_manifest, remove_embedded_fonts, remove_unused_css, strip_unsupported_layout_css,
    transform_html,
    types::{CancelToken, CleanCategories, OutputFormat, Settings, Stats},
};
use std::{collections::HashSet, fs::File, io::Write, path::Path};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

fn write_epub(path: &Path, opf: &[u8], extra: &[(&str, &[u8])]) {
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
    zip.write_all(br#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
    zip.start_file("OEBPS/package.opf", opts).unwrap();
    zip.write_all(opf).unwrap();
    for (name, bytes) in extra {
        zip.start_file(*name, opts).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

const OPF: &[u8] = br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="im" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#;

fn animated_gif() -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = image::codecs::gif::GifEncoder::new(&mut out);
        for shade in [0u8, 255] {
            let frame = image::Frame::new(image::RgbaImage::from_pixel(
                2,
                2,
                image::Rgba([shade, shade, shade, 255]),
            ));
            enc.encode_frame(frame).unwrap();
        }
    }
    out
}

fn multipage_tiff() -> Vec<u8> {
    // Little-endian TIFF, two IFDs chained, BitsPerSample=16, CMYK, ICC tag.
    let mut b = Vec::new();
    b.extend_from_slice(b"II*\0");
    b.extend_from_slice(&8u32.to_le_bytes()); // first IFD at 8
    let ifd = |b: &mut Vec<u8>, next: u32| {
        b.extend_from_slice(&3u16.to_le_bytes());
        for (tag, value) in [(258u16, 16u16), (262, 5), (34675, 0)] {
            b.extend_from_slice(&tag.to_le_bytes());
            b.extend_from_slice(&3u16.to_le_bytes());
            b.extend_from_slice(&1u32.to_le_bytes());
            b.extend_from_slice(&value.to_le_bytes());
            b.extend_from_slice(&[0, 0]);
        }
        b.extend_from_slice(&next.to_le_bytes());
    };
    ifd(&mut b, 8 + 2 + 36 + 4);
    ifd(&mut b, 0);
    b
}

#[test]
fn nf02_animated_gif_and_multipage_tiff_preserved_with_warning() {
    let gif = animated_gif();
    assert!(detect_image_traits("a.gif", &gif).animated);
    let tiff = multipage_tiff();
    let traits = detect_image_traits("a.tiff", &tiff);
    assert!(traits.multi_page && traits.cmyk && traits.high_bit_depth && traits.icc_profile);

    let mut entries = vec![
        ("img/a.gif".to_string(), gif.clone(), false),
        ("img/b.tiff".to_string(), tiff.clone(), false),
    ];
    let mut names: HashSet<String> = entries.iter().map(|e| e.0.clone()).collect();
    let mut stats = Stats::default();
    let refs = convert_entries(&mut entries, &mut names, Settings::default(), &mut stats).unwrap();
    assert!(refs.is_empty());
    assert_eq!(entries[0].1, gif);
    assert_eq!(entries[1].1, tiff);
    assert_eq!(stats.images_preserved, 2);
    assert_eq!(stats.warnings.len(), 2);
    assert_eq!(stats.images, 0);
}

#[test]
fn nf02_animated_webp_and_16bit_png_detected() {
    // Minimal RIFF/WEBP with VP8X animation flag + ANIM chunk.
    let mut webp = Vec::new();
    webp.extend_from_slice(b"RIFF");
    webp.extend_from_slice(&30u32.to_le_bytes());
    webp.extend_from_slice(b"WEBPVP8X");
    webp.extend_from_slice(&10u32.to_le_bytes());
    webp.push(0x02); // animation flag
    webp.extend_from_slice(&[0; 9]);
    webp.extend_from_slice(b"ANIM");
    assert!(detect_image_traits("a.webp", &webp).animated);

    let img = image::DynamicImage::ImageLuma16(image::ImageBuffer::from_pixel(
        2,
        2,
        image::Luma([1000u16]),
    ));
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    assert!(detect_image_traits("a.png", &png).high_bit_depth);
    // 16-bit converts with a warning, not silently.
    let mut entries = vec![("img/a.png".to_string(), png, false)];
    let mut names: HashSet<String> = ["img/a.png".to_string()].into();
    let mut stats = Stats::default();
    convert_entries(&mut entries, &mut names, Settings::default(), &mut stats).unwrap();
    assert_eq!(stats.images, 1);
    assert!(stats.warnings.iter().any(|w| w.contains("16-bit")));
}

#[test]
fn nf04_meaningful_alt_preserved_filename_alt_removed() {
    let html = r#"<img src="a.png" alt="A red barn at dusk"/><img src="b.png" alt="b.png"/><img src="c.png" alt=""/><img src="d.png" alt="d"/>"#;
    let (out, removed) = clean_img_alt(html, false);
    assert!(out.contains("A red barn at dusk"));
    assert_eq!(removed, 3);
    let (out_all, removed_all) = clean_img_alt(html, true);
    assert!(!out_all.contains("alt="));
    assert_eq!(removed_all, 4);
}

#[test]
fn nf05_cancelled_worker_stops_and_progress_reported() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("book.epub");
    write_epub(
        &src,
        OPF,
        &[
            (
                "OEBPS/ch.xhtml",
                br#"<html><body><img src="img/a.png"/></body></html>"#,
            ),
            ("OEBPS/img/a.png", &tiny_png(1, 2, 3, 255)),
        ],
    );
    // Pre-cancelled: no success, cancelled log, Done.
    let cancel = CancelToken::new();
    cancel.cancel();
    let rx = spawn_batch_worker_cancellable(
        vec![src.clone()],
        Settings::default(),
        Language::En,
        BatchMode::Preview,
        cancel,
    );
    let mut logs = Vec::new();
    for event in rx {
        match event {
            WorkerEvent::Log(line) => logs.push(line.text),
            WorkerEvent::Done => break,
            WorkerEvent::Progress { .. } => {}
        }
    }
    assert!(logs.iter().any(|l| l.contains("Cancelled")), "{logs:?}");

    // Normal run reports progress 0/1 before the file, then 1/1 after it.
    let rx = spawn_batch_worker_cancellable(
        vec![src],
        Settings::default(),
        Language::En,
        BatchMode::Preview,
        CancelToken::new(),
    );
    let mut progress = Vec::new();
    for event in rx {
        match event {
            WorkerEvent::Progress { done, total, .. } => progress.push((done, total)),
            WorkerEvent::Done => break,
            WorkerEvent::Log(_) => {}
        }
    }
    assert_eq!(progress, vec![(0, 1), (1, 1)]);
}

#[test]
fn nf07_utf16_epub_transcoded_and_missing_opf_fails_typed() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("utf16.epub");
    let opf_text = String::from_utf8(OPF.to_vec()).unwrap();
    let mut opf16 = vec![0xFF, 0xFE];
    for unit in format!("<?xml version=\"1.0\" encoding=\"UTF-16\"?>{opf_text}").encode_utf16() {
        opf16.extend_from_slice(&unit.to_le_bytes());
    }
    let ch16_text = "<html><body><p>Zażółć</p><img src=\"img/a.png\"/></body></html>";
    let mut ch16 = vec![0xFF, 0xFE];
    for unit in ch16_text.encode_utf16() {
        ch16.extend_from_slice(&unit.to_le_bytes());
    }
    write_epub(
        &src,
        &opf16,
        &[
            ("OEBPS/ch.xhtml", &ch16),
            ("OEBPS/img/a.png", &tiny_png(9, 9, 9, 255)),
        ],
    );
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let (out, _) = process(&src, Settings::default(), &out_dir).unwrap();
    let mut zip = zip::ZipArchive::new(File::open(&out).unwrap()).unwrap();
    let mut ch = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("OEBPS/ch.xhtml").unwrap(), &mut ch).unwrap();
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
fn nf09_broken_fragment_and_missing_metadata_rejected() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("frag.epub");
    write_epub(
        &src,
        OPF,
        &[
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
    write_epub(
        &src2,
        br#"<package><metadata></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch"/></spine></package>"#,
        &[("OEBPS/ch.xhtml", br#"<html><body>x</body></html>"#)],
    );
    let err = validate(&src2, OutputFormat::Png).unwrap_err();
    assert!(format!("{err:#}").contains("dc:title"), "{err:#}");
}

#[test]
fn nf10_error_labels_localized() {
    let err = anyhow::Error::new(nuflow_epub_optimizer::errors::NuflowError::new(
        ErrorCode::MissingOpf,
        "Missing rootfile OPF: x.opf",
    ));
    let en = format_error_localized(&err, Language::En);
    let pl = format_error_localized(&err, Language::Pl);
    assert!(en.starts_with("Missing package file"), "{en}");
    assert!(pl.starts_with("Brak pliku pakietu"), "{pl}");
    assert!(pl.contains("Missing rootfile OPF"));
    for lang in Language::ALL {
        for code in ErrorCode::ALL {
            assert!(!lang.error_label(code).is_empty());
        }
        assert!(!lang.chk_strip_alt().is_empty());
        assert!(!lang.btn_cancel().is_empty());
    }
}

#[test]
fn nf14_settings_validation_and_categories() {
    assert!(Settings::default().validate().is_ok());
    let bad = Settings {
        quality: f32::NAN,
        ..Default::default()
    };
    assert_eq!(
        error_code(&bad.validate().unwrap_err()),
        Some(ErrorCode::InvalidSettings)
    );
    let bad_limits = Settings {
        limits: Some((0, 0)),
        ..Default::default()
    };
    assert!(bad_limits.validate().is_err());
    let cats = CleanCategories::from_array([true, false, true, false, true]);
    assert!(cats.invisible && !cats.soft_hyphen && cats.ligatures);
    assert_eq!(cats.as_array(), [true, false, true, false, true]);
}

#[test]
fn nf11_accessibility_guards_in_source() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Windows checkouts may use CRLF; normalize before literal matching.
    let queue = std::fs::read_to_string(root.join("src/app/queue.rs"))
        .unwrap()
        .replace("\r\n", "\n");
    assert!(queue.contains("vec2(24.0, 24.0)"));
    assert!(queue.contains("widget_info"));
    assert!(queue.contains("!self.busy,"));
    assert!(queue.contains("tr.tooltip_remove_queue, name"));
    let app = std::fs::read_to_string(root.join("src/app/mod.rs")).unwrap();
    assert!(app.contains("with_min_inner_size"));
    assert!(app.contains("zoom_with_keyboard = false"));
    assert!(app.contains("interact_size.y"));
    assert!(app.contains("min_size(egui::vec2(72.0, 24.0))"));
    assert!(!app.contains("ctx.zoom_factor()"));
    assert!(!app.contains("set_zoom_factor"));
    let options = std::fs::read_to_string(root.join("src/app/options.rs")).unwrap();
    // Dimension inputs expose distinct width/height names via widget_info
    // (WidgetInfo::labeled); preset combo and quality slider accessibility
    // live in theme.rs.
    assert!(options.matches("WidgetInfo::labeled(").count() >= 2);
    assert!(options.contains("label_max_width()"));
    assert!(options.contains("label_max_height()"));
    let theme = std::fs::read_to_string(root.join("src/app/theme.rs")).unwrap();
    assert!(theme.matches(".labelled_by(").count() >= 1);
    assert!(theme.contains("egui::Role::Slider"));
    let dialogs = std::fs::read_to_string(root.join("src/app/dialogs.rs")).unwrap();
    assert!(dialogs.matches(".labelled_by(").count() >= 2);
}

#[test]
fn r2_15_extra_localization_helpers_non_empty() {
    for lang in Language::ALL {
        assert!(!lang.msg_worker_stopped().is_empty(), "{lang:?}");
        let warn = lang.format_duplicate_output_warning("book.epub", 2);
        assert!(warn.contains("book.epub"), "{lang:?}: {warn}");
        assert!(warn.contains('2'), "{lang:?}: {warn}");
    }
}

#[test]
fn r03_inline_script_protects_unreferenced_image() {
    let mut entries = vec![
        ("OEBPS/package.opf".to_string(), OPF.to_vec(), false),
        (
            "OEBPS/ch.xhtml".to_string(),
            br#"<html><body><script>var p = "img/" + "a.png";</script></body></html>"#.to_vec(),
            false,
        ),
        ("OEBPS/img/a.png".to_string(), tiny_png(1, 2, 3, 255), false),
    ];
    let (dups, unused) = optimize(&mut entries, OutputFormat::Png, true, true).unwrap();
    assert_eq!((dups, unused), (0, 0));
    assert!(entries.iter().any(|(n, _, _)| n == "OEBPS/img/a.png"));
}

#[test]
fn r04_validator_handles_html_void_tags_xml_id_and_query_fragments() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("html_ids.epub");
    let opf = br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:r04</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.html" media-type="text/html"/><item id="im" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#;
    write_epub(
        &src,
        opf,
        &[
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
fn r05_remove_embedded_fonts_ignores_quoted_font_family_and_keeps_parens() {
    let css = concat!(
        "@font-face { font-family: 'CustomFace'; src: url(\"fonts/a.woff2\") format(\"woff2\"); }\n",
        "@font-face { font-family: 'KeepRemote'; src: url(\"https://example.com/font-family:Fake.woff2\"); }\n",
        "body { font-family: 'CustomFace', \"Fallback\", serif; }\n",
        "p { content: \"font-family: CustomFace;\"; }\n",
    );
    let mut entries = vec![
        (
            "OEBPS/package.opf".to_string(),
            br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:r05</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="css" href="style.css" media-type="text/css"/><item id="f" href="fonts/a.woff2" media-type="font/woff2"/></manifest><spine/></package>"#.to_vec(),
            false,
        ),
        ("OEBPS/style.css".to_string(), css.as_bytes().to_vec(), false),
        ("OEBPS/fonts/a.woff2".to_string(), b"wOF2".to_vec(), false),
    ];
    let removed = remove_embedded_fonts(&mut entries).unwrap();
    assert_eq!(removed, 1);
    let out_css = std::str::from_utf8(
        &entries
            .iter()
            .find(|(n, _, _)| n == "OEBPS/style.css")
            .unwrap()
            .1,
    )
    .unwrap();
    assert!(!out_css.contains("'CustomFace'"), "{out_css}");
    assert!(out_css.contains("\"Fallback\", serif"), "{out_css}");
    assert!(out_css.contains("KeepRemote"), "{out_css}");
    assert!(
        out_css.contains("content: \"font-family: CustomFace;\""),
        "{out_css}"
    );
}

#[test]
fn r08_remove_unused_css_decodes_xml_entities_in_class_and_id() {
    let mut entries = vec![
        (
            "OEBPS/package.opf".to_string(),
            br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:r08</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="css" href="style.css" media-type="text/css"/></manifest><spine><itemref idref="ch"/></spine></package>"#.to_vec(),
            false,
        ),
        (
            "OEBPS/ch.xhtml".to_string(),
            br#"<html><head><link rel="stylesheet" href="style.css"/></head><body><p class="&#x66;oo" id="&#x62;ar">hi</p></body></html>"#.to_vec(),
            false,
        ),
        (
            "OEBPS/style.css".to_string(),
            b".foo { color: red; } #bar { margin: 0; } .unused { color: blue; }".to_vec(),
            false,
        ),
    ];
    let stats = remove_unused_css(&mut entries).unwrap();
    assert_eq!(stats.rules_removed, 1);
    let out_css = std::str::from_utf8(
        &entries
            .iter()
            .find(|(n, _, _)| n == "OEBPS/style.css")
            .unwrap()
            .1,
    )
    .unwrap();
    assert!(out_css.contains(".foo"), "{out_css}");
    assert!(out_css.contains("#bar"), "{out_css}");
    assert!(!out_css.contains(".unused"), "{out_css}");
}

#[test]
fn r09_reconcile_manifest_avoids_id_collision_with_external_item() {
    let opf = br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:r09</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="img_added_0" href="https://example.com/remote.png" media-type="image/png"/><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch"/></spine></package>"#;
    let mut entries = vec![
        ("OEBPS/package.opf".to_string(), opf.to_vec(), false),
        (
            "OEBPS/ch.xhtml".to_string(),
            br#"<html><body><img src="img/new.png"/></body></html>"#.to_vec(),
            false,
        ),
        (
            "OEBPS/img/new.png".to_string(),
            tiny_png(4, 5, 6, 255),
            false,
        ),
    ];
    reconcile_manifest(&mut entries, OutputFormat::Png).unwrap();
    let out_opf = std::str::from_utf8(&entries[0].1).unwrap();
    assert_eq!(
        out_opf.matches(r#"id="img_added_0""#).count(),
        1,
        "{out_opf}"
    );
    assert!(out_opf.contains(r#"href="img/new.png""#), "{out_opf}");
}

#[test]
fn r10_layout_cleanup_tracks_parens_brackets_and_strips_svg_styles() {
    let css = "p[data-x=\"{ }\"] { position: fixed; color: black; }";
    let (cleaned, removed) = strip_unsupported_layout_css(css, false);
    assert_eq!(removed, 1);
    assert!(cleaned.contains("color: black"), "{cleaned}");
    assert!(!cleaned.contains("position: fixed"), "{cleaned}");

    let mut entries = vec![(
        "OEBPS/fig.svg".to_string(),
        br#"<svg xmlns="http://www.w3.org/2000/svg"><style>.a { display: flex; fill: black; }</style></svg>"#.to_vec(),
        false,
    )];
    let removed_svg = drop_unsupported_layout(&mut entries);
    assert_eq!(removed_svg, 1);
    let out_svg = std::str::from_utf8(&entries[0].1).unwrap();
    assert!(!out_svg.contains("display: flex"), "{out_svg}");
    assert!(out_svg.contains("fill: black"), "{out_svg}");
}

#[test]
fn r11_protected_stack_and_pi_skipping() {
    let settings = Settings {
        clean: true,
        categories: CleanCategories::ALL,
        ..Default::default()
    };
    let html = "<pre>keep</code>\u{200B}inside</pre><p>out\u{200B}side</p>";
    let (out, _) = transform_html(html, settings);
    assert!(
        out.contains("<pre>keep</code>\u{200B}inside</pre>"),
        "{out}"
    );
    assert!(out.contains("<p>outside</p>"), "{out}");

    let with_pi = r#"<?pi img alt="keepme"?><img src="a.png" alt="a.png"/>"#;
    let (alt_out, removed) = clean_img_alt(with_pi, true);
    assert_eq!(removed, 1);
    assert!(alt_out.contains(r#"<?pi img alt="keepme"?>"#), "{alt_out}");
    assert!(!alt_out.contains(r#"alt="a.png""#), "{alt_out}");
}

#[test]
fn r18_typed_error_codes_for_missing_opf_nan_quality_and_existing_output() {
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
    write_epub(
        &src,
        OPF,
        &[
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

#[test]
fn r20b_encryption_xml_preserves_comment_before_encrypted_data() {
    let enc_xml = concat!(
        r#"<?xml version="1.0" encoding="UTF-8"?>"#,
        r#"<encryption xmlns="urn:oasis:names:tc:opendocument:xmlns:container">"#,
        r#"<!-- keep-comment -->"#,
        r#"<EncryptedData><CipherData><CipherReference URI="OEBPS/fonts/a.woff2"/></CipherData></EncryptedData>"#,
        r#"<EncryptedData><CipherData><CipherReference URI="OEBPS/secret.bin"/></CipherData></EncryptedData>"#,
        r#"</encryption>"#,
    );
    let mut entries = vec![
        (
            "META-INF/encryption.xml".to_string(),
            enc_xml.as_bytes().to_vec(),
            false,
        ),
        ("OEBPS/fonts/a.woff2".to_string(), b"wOF2".to_vec(), false),
        ("OEBPS/secret.bin".to_string(), b"sec".to_vec(), false),
    ];
    let removed = remove_embedded_fonts(&mut entries).unwrap();
    assert_eq!(removed, 1);
    let cleaned = std::str::from_utf8(
        &entries
            .iter()
            .find(|(n, _, _)| n == "META-INF/encryption.xml")
            .unwrap()
            .1,
    )
    .unwrap();
    assert!(cleaned.contains("<!-- keep-comment -->"), "{cleaned}");
    assert!(!cleaned.contains("OEBPS/fonts/a.woff2"), "{cleaned}");
    assert!(cleaned.contains("OEBPS/secret.bin"), "{cleaned}");
}
