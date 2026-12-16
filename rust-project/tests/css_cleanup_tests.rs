use nuflow_epub_optimizer::css_cleanup::{drop_unsupported_layout, remove_embedded_fonts};

#[test]
fn remove_embedded_fonts_strips_files_opf_encryption_and_font_face() {
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><manifest><item id="f1" href="Fonts/BookFont.ttf" media-type="font/ttf"/><item id="css" href="Styles/main.css" media-type="text/css"/><item id="ch" href="Text/ch1.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#.to_vec(),
            false,
        ),
        (
            "META-INF/encryption.xml".into(),
            br#"<encryption><EncryptedData><CipherData><CipherReference URI="../OPS/Fonts/BookFont.ttf"/></CipherData></EncryptedData></encryption>"#.to_vec(),
            false,
        ),
        ("OPS/Fonts/BookFont.ttf".into(), vec![0, 1, 2, 3], false),
        (
            "OPS/Styles/main.css".into(),
            br#"@font-face { font-family: "BookFont"; src: url('../Fonts/BookFont.ttf'); }
body { font-family: "BookFont", serif; line-height: 1.5; }
code { font-family: monospace; }"#
                .to_vec(),
            false,
        ),
        (
            "OPS/Text/ch1.xhtml".into(),
            Vec::from(r#"<html><head><style>@font-face{font-family:'InlineFont';src:url('../Fonts/BookFont.ttf')}</style></head><body style="font-family: 'BookFont';"><p>Rozdział pierwszy <span style='font-family: "BookFont", monospace;'>kod</span></p></body></html>"#),
            false,
        ),
    ];

    let removed = remove_embedded_fonts(&mut entries).unwrap();
    assert_eq!(removed, 1);
    assert!(!entries.iter().any(|e| e.0.ends_with(".ttf")));
    assert!(!entries.iter().any(|e| e.0 == "META-INF/encryption.xml"));

    let opf = String::from_utf8_lossy(&entries[0].1);
    assert!(!opf.contains("BookFont.ttf"));
    assert!(opf.contains("Styles/main.css"));

    let css = String::from_utf8_lossy(&entries[1].1);
    assert!(!css.contains("@font-face"));
    assert!(!css.contains("BookFont"));
    assert!(css.contains("font-family: serif;"));
    assert!(css.contains("font-family: monospace;"));
    assert!(css.contains("line-height: 1.5;"));

    let xhtml = String::from_utf8_lossy(&entries[2].1);
    assert!(!xhtml.contains("@font-face"));
    assert!(!xhtml.contains("BookFont"));
    assert!(xhtml.contains("font-family: monospace;"));
    assert!(xhtml.contains("Rozdział pierwszy"));
}

#[test]
fn drop_unsupported_layout_removes_fixed_flex_grid_and_preserves_content_and_toc() {
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><meta property="rendition:layout">pre-paginated</meta></metadata><manifest><item id="nav" href="nav.xhtml" properties="nav"/></manifest></package>"#.to_vec(),
            false,
        ),
        (
            "OPS/styles.css".into(),
            Vec::from(
                r#"/* Комментарий 日本語 العربية */
.rozdział { color: #333; }
.header { position: fixed; top: 0; left: 0; z-index: 10; color: #111; }
.cards { display: flex; flex-direction: column; gap: 12px; margin: 1em 0; }
.grid-only { display: grid; grid-template-columns: 1fr 1fr; }
p { text-indent: 1.5em; }"#,
            ),
            false,
        ),
        (
            "OPS/ch1.xhtml".into(),
            Vec::from(r#"<html><head><meta name="viewport" content="width=1200, height=1600"/></head><body><div style="display: -webkit-flex; justify-content: center; padding: 8px;"><p>Treść rozdziału</p></div></body></html>"#),
            false,
        ),
        (
            "OPS/nav.xhtml".into(),
            Vec::from(r#"<nav epub:type="toc"><ol><li><a href="ch1.xhtml">Rozdział 1</a></li></ol></nav>"#),
            false,
        ),
    ];

    let count = drop_unsupported_layout(&mut entries);
    assert!(count >= 10);

    let opf = String::from_utf8_lossy(&entries[0].1);
    assert!(opf.contains(">reflowable</meta>"));

    let css = String::from_utf8_lossy(&entries[1].1);
    assert!(!css.contains("position: fixed"));
    assert!(!css.contains("z-index"));
    assert!(!css.contains("display: flex"));
    assert!(!css.contains("display: grid"));
    assert!(!css.contains("grid-only"));
    assert!(css.contains(".rozdział { color: #333; }"));
    assert!(css.contains("color: #111;"));
    assert!(css.contains("margin: 1em 0;"));
    assert!(css.contains("text-indent: 1.5em;"));

    let ch1 = String::from_utf8_lossy(&entries[2].1);
    assert!(!ch1.contains("viewport"));
    assert!(!ch1.contains("-webkit-flex"));
    assert!(!ch1.contains("justify-content"));
    assert!(ch1.contains("padding: 8px;"));
    assert!(ch1.contains("Treść rozdziału"));

    let nav = String::from_utf8_lossy(&entries[3].1);
    assert!(nav.contains("Rozdział 1"));
}

#[test]
fn drop_unsupported_layout_removes_reversed_attribute_order_viewport_meta() {
    let mut entries = vec![(
        "OPS/ch1.xhtml".into(),
        br#"<html><head><meta charset="utf-8"/><meta content="width=1024, initial-scale=1.0" name="viewport"/><meta name="viewport" content="initial-scale=1.0"/></head><body><p>Body</p></body></html>"#.to_vec(),
        false,
    )];

    let count = drop_unsupported_layout(&mut entries);
    assert_eq!(count, 1);

    let html = String::from_utf8_lossy(&entries[0].1);
    assert!(!html.contains("width=1024"));
    assert!(html.contains(r#"<meta charset="utf-8"/>"#));
    assert!(html.contains(r#"<meta name="viewport" content="initial-scale=1.0"/>"#));
}
