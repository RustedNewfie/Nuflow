use nuflow_epub_optimizer::{
    drop_unsupported_layout, is_css_file, is_font_file, remove_embedded_fonts, remove_unused_css,
    strip_css_comments, strip_unsupported_layout_css,
};

#[test]
fn remove_embedded_fonts_strips_files_opf_encryption_and_font_face() {
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="f1" href="Fonts/BookFont.ttf" media-type="font/ttf"/><item id="css" href="Styles/main.css" media-type="text/css"/><item id="ch" href="Text/ch1.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#.to_vec(),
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
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><meta property="rendition:layout">pre-paginated</meta></metadata><manifest><item id="nav" href="nav.xhtml" properties="nav"/></manifest></package>"#.to_vec(),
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

#[test]
fn font_and_css_extension_checks_plus_noop_and_partial_encryption_and_svg() {
    for path in [
        "Fonts/a.ttf",
        "Fonts/b.OTF",
        "Fonts/c.woff",
        "Fonts/d.WOFF2",
        "Fonts/e.eot",
        "Fonts/f.ttc",
        "Fonts/g.dfont",
    ] {
        assert!(is_font_file(path), "expected font file: {path}");
    }
    assert!(!is_font_file("Styles/main.css"));
    assert!(is_css_file("Styles/MAIN.CSS"));
    assert!(!is_css_file("Text/ch1.xhtml"));

    // No font files present -> no-op must preserve @font-face
    let mut no_fonts = vec![(
        "OPS/main.css".into(),
        br#"@font-face { font-family: "Keep"; src: local("Georgia"); }"#.to_vec(),
        false,
    )];
    assert_eq!(remove_embedded_fonts(&mut no_fonts).unwrap(), 0);
    assert!(String::from_utf8_lossy(&no_fonts[0].1).contains("@font-face"));

    // Mixed encryption.xml (font + encrypted chapter) and SVG <style> font-family cleanup
    let mut mixed = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="f1" href="Fonts/A.woff2" media-type="font/woff2"/><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#.to_vec(),
            false,
        ),
        (
            "META-INF/encryption.xml".into(),
            br#"<encryption><EncryptedData><CipherData><CipherReference URI="OPS/Fonts/A.woff2"/></CipherData></EncryptedData><EncryptedData><CipherData><CipherReference URI="OPS/ch1.xhtml"/></CipherData></EncryptedData></encryption>"#.to_vec(),
            false,
        ),
        ("OPS/Fonts/A.woff2".into(), vec![1, 2, 3], false),
        (
            "OPS/cover.svg".into(),
            br#"<svg xmlns="http://www.w3.org/2000/svg"><style>@font-face { font-family: 'SvgFont'; src: url('Fonts/A.woff2'); } text { font-family: 'SvgFont', sans-serif; }</style></svg>"#.to_vec(),
            false,
        ),
    ];
    assert_eq!(remove_embedded_fonts(&mut mixed).unwrap(), 1);
    let enc = mixed
        .iter()
        .find(|e| e.0 == "META-INF/encryption.xml")
        .expect("non-font EncryptedData must keep encryption.xml alive");
    let enc_str = String::from_utf8_lossy(&enc.1);
    assert!(!enc_str.contains("Fonts/A.woff2"));
    assert!(enc_str.contains("OPS/ch1.xhtml"));

    let svg = mixed.iter().find(|e| e.0 == "OPS/cover.svg").unwrap();
    let svg_str = String::from_utf8_lossy(&svg.1);
    assert!(!svg_str.contains("@font-face"));
    assert!(!svg_str.contains("SvgFont"));
    assert!(svg_str.contains("font-family: sans-serif;"));
}

#[test]
fn drop_unsupported_layout_handles_media_queries_sticky_absolute_and_keeps_relative() {
    let mut entries = vec![(
        "OPS/book.css".into(),
        br#"@media (min-width: 600px) {
  .sticky-nav { position: sticky; inset: 0; color: #000; }
  p { margin: 1em; }
}
@media (max-width: 400px) {
  .grid-only { display: -ms-flexbox; place-items: center; order: 2; }
}
.callout { position: relative; top: 4px; left: 6px; z-index: 2; border: 1px solid #000; }
.overlay { position: absolute !important; bottom: 0; right: 0; }"#
            .to_vec(),
        false,
    )];

    let removed = drop_unsupported_layout(&mut entries);
    assert_eq!(removed, 8);

    let css = String::from_utf8_lossy(&entries[0].1);
    assert!(css.contains("@media (min-width: 600px)"));
    assert!(css.contains("p { margin: 1em; }"));
    assert!(css.contains("color: #000;"));
    assert!(!css.contains("position: sticky"));
    assert!(!css.contains("inset:"));
    assert!(!css.contains("max-width: 400px"));
    assert!(!css.contains(".grid-only"));
    assert!(!css.contains("position: absolute"));
    assert!(css.contains(
        ".callout { position: relative; top: 4px; left: 6px; z-index: 2; border: 1px solid #000; }"
    ));
}

#[test]
fn strip_unsupported_layout_css_preserves_braces_in_quoted_content_strings() {
    let css = r#".quote::before { content: "{flex}"; color: #222; } .bad { display: inline-grid; grid-gap: 4px; }"#;
    let (cleaned, removed) = strip_unsupported_layout_css(css, false);
    assert_eq!(removed, 2);
    assert!(cleaned.contains(r#".quote::before { content: "{flex}"; color: #222; }"#));
    assert!(!cleaned.contains(".bad"));
}

#[test]
fn remove_embedded_fonts_handles_nested_quotes_generic_families_and_meta_inf_relative_encryption() {
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="f1" href="Fonts/Nested.otf" media-type="font/otf"/><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="css" href="main.css" media-type="text/css"/></manifest></package>"#.to_vec(),
            false,
        ),
        (
            "META-INF/encryption.xml".into(),
            br#"<encryption><EncryptedData><CipherData><CipherReference URI="../OPS/Fonts/Nested.otf"/></CipherData></EncryptedData></encryption>"#.to_vec(),
            false,
        ),
        ("OPS/Fonts/Nested.otf".into(), vec![0, 1, 2, 3], false),
        (
            "OPS/main.css".into(),
            br#"@font-face { font-family: "NestedFont"; src: url('Fonts/Nested.otf'); }
.a { font-family: "NestedFont", sans-serif; }
.b { font-family: 'NestedFont', monospace; }
.c { font-family: cursive; }
.d { font-family: fantasy; }
.e { font-family: system-ui; }"#
                .to_vec(),
            false,
        ),
        (
            "OPS/ch1.xhtml".into(),
            Vec::from(
                r#"<html><body><p style='font-family: "NestedFont", serif; color: #111;'>One</p><p style="font-family: 'NestedFont', sans-serif;">Two</p><p style='font-family: "NestedFont";'>Three</p></body></html>"#,
            ),
            false,
        ),
    ];

    assert_eq!(remove_embedded_fonts(&mut entries).unwrap(), 1);
    assert!(!entries.iter().any(|e| e.0 == "META-INF/encryption.xml"));

    let css = String::from_utf8_lossy(&entries.iter().find(|e| e.0 == "OPS/main.css").unwrap().1);
    assert!(!css.contains("@font-face"));
    assert!(!css.contains("NestedFont"));
    assert!(css.contains(".a { font-family: sans-serif; }"));
    assert!(css.contains(".b { font-family: monospace; }"));
    assert!(css.contains(".c { font-family: cursive; }"));
    assert!(css.contains(".d { font-family: fantasy; }"));
    assert!(css.contains(".e { font-family: system-ui; }"));

    let xhtml =
        String::from_utf8_lossy(&entries.iter().find(|e| e.0 == "OPS/ch1.xhtml").unwrap().1);
    assert!(!xhtml.contains("NestedFont"));
    assert!(xhtml.contains("style='font-family: serif; color: #111;'"));
    assert!(xhtml.contains(r#"style="font-family: sans-serif;""#));
    assert!(xhtml.contains("<p>Three</p>"));
}

#[test]
fn remove_unused_css_prunes_unreferenced_stylesheets_and_respects_imports_and_xml_stylesheet() {
    let mut entries = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest>
  <item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
  <item id="s_main" href="styles/main.css" media-type="text/css"/>
  <item id="s_imp" href="styles/imported.css" media-type="text/css"/>
  <item id="s_xml" href="styles/xml_linked.css" media-type="text/css"/>
  <item id="s_dead" href="styles/orphan.css" media-type="text/css"/>
  <item id="s_dead2" href="styles/orphan_imported.css" media-type="text/css"/>
</manifest></package>"#.to_vec(),
            false,
        ),
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<?xml-stylesheet type="text/css" href="styles/xml_linked.css"?>
<html><head><link href="styles/main.css" rel="alternate stylesheet"/></head><body><p class="keep">Hi</p></body></html>"#.to_vec(),
            false,
        ),
        (
            "OEBPS/styles/main.css".into(),
            br#"@import url("imported.css"); .keep { color: #000; }"#.to_vec(),
            false,
        ),
        (
            "OEBPS/styles/imported.css".into(),
            br#"p { margin: 1em; }"#.to_vec(),
            false,
        ),
        (
            "OEBPS/styles/xml_linked.css".into(),
            br#"body { line-height: 1.5; }"#.to_vec(),
            false,
        ),
        (
            "OEBPS/styles/orphan.css".into(),
            br#"@import "orphan_imported.css"; .dead { display: block; }"#.to_vec(),
            false,
        ),
        (
            "OEBPS/styles/orphan_imported.css".into(),
            br#".dead2 { color: red; }"#.to_vec(),
            false,
        ),
    ];

    let stats = remove_unused_css(&mut entries).unwrap();
    assert_eq!(stats.stylesheets_removed, 2);
    assert_eq!(stats.rules_removed, 0);
    assert!(entries.iter().any(|e| e.0 == "OEBPS/styles/main.css"));
    assert!(entries.iter().any(|e| e.0 == "OEBPS/styles/imported.css"));
    assert!(entries.iter().any(|e| e.0 == "OEBPS/styles/xml_linked.css"));
    assert!(!entries.iter().any(|e| e.0 == "OEBPS/styles/orphan.css"));
    assert!(!entries
        .iter()
        .any(|e| e.0 == "OEBPS/styles/orphan_imported.css"));

    let opf = String::from_utf8_lossy(&entries[0].1);
    assert!(opf.contains("id=\"s_main\""));
    assert!(opf.contains("id=\"s_imp\""));
    assert!(opf.contains("id=\"s_xml\""));
    assert!(!opf.contains("id=\"s_dead\""));
    assert!(!opf.contains("id=\"s_dead2\""));
}

#[test]
fn remove_unused_css_prunes_unused_rules_safely_with_utf8_and_protected_selectors() {
    let mut entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            Vec::from(
                r#"<html><head><link rel="stylesheet" href="main.css"/><style>.inline-used { color: #111; } .inline-dead { color: #999; }</style></head>
<!-- <p class="commented-only">hidden</p> -->
<body><div id="intro" class="rozdział inline-used">Tekst</div></body></html>"#,
            ),
            false,
        ),
        (
            "OEBPS/main.css".into(),
            Vec::from(
                r#"@font-face { font-family: "Keep"; src: local("Georgia"); }
@page { margin: 1cm; }
* { box-sizing: border-box; }
html, body { color: #000; }
:root { --accent: #000; }
p { margin: 0; }
.rozdział { font-weight: bold; }
#intro::before { content: "{braces} \"escaped\""; }
.unused-only { color: red; }
.rozdział, .unused-partial { letter-spacing: 0.02em; }
.commented-only { display: none; }
body:not(.dynamic-flag) { opacity: 1; }
[class^="dyn-"] { color: blue; }
@media (min-width: 600px) {
  .unused-media { margin: 2em; }
}
@media (max-width: 600px) {
  .unused-small { padding: 1em; }
  .rozdział { font-size: 1.1em; }
}"#,
            ),
            false,
        ),
    ];

    let stats = remove_unused_css(&mut entries).unwrap();
    assert_eq!(stats.stylesheets_removed, 0);
    assert_eq!(stats.rules_removed, 6);

    let css = String::from_utf8_lossy(&entries.iter().find(|e| e.0 == "OEBPS/main.css").unwrap().1);
    assert!(css.contains("@font-face"));
    assert!(css.contains("@page"));
    assert!(css.contains("* { box-sizing: border-box; }"));
    assert!(css.contains("html, body"));
    assert!(css.contains(":root"));
    assert!(css.contains("p { margin: 0; }"));
    assert!(css.contains(".rozdział { font-weight: bold; }"));
    assert!(css.contains("#intro::before"));
    assert!(css.contains(r#"content: "{braces} \"escaped\"""#));
    assert!(css.contains("body:not(.dynamic-flag)"));
    assert!(css.contains(r#"[class^="dyn-"]"#));
    assert!(!css.contains(".unused-only"));
    assert!(!css.contains(".unused-partial"));
    assert!(css.contains(".rozdział { letter-spacing: 0.02em; }"));
    assert!(!css.contains(".commented-only"));
    assert!(!css.contains("min-width: 600px"));
    assert!(css.contains("max-width: 600px"));
    assert!(!css.contains(".unused-small"));

    let xhtml =
        String::from_utf8_lossy(&entries.iter().find(|e| e.0 == "OEBPS/ch1.xhtml").unwrap().1);
    assert!(xhtml.contains(".inline-used"));
    assert!(!xhtml.contains(".inline-dead"));
}

#[test]
fn remove_unused_css_fails_closed_on_scripts_and_unresolvable_links() {
    let mut with_script = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><script>console.log('x')</script></head><body><p>Hi</p></body></html>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/orphan.css".into(),
            br#".dead { color: red; }"#.to_vec(),
            false,
        ),
    ];
    let s1 = remove_unused_css(&mut with_script).unwrap();
    assert_eq!(s1.rules_removed, 0);
    assert_eq!(s1.stylesheets_removed, 0);
    assert!(with_script.iter().any(|e| e.0 == "OEBPS/orphan.css"));

    let mut with_js = vec![
        (
            "OEBPS/app.js".into(),
            b"document.body.className='dead';".to_vec(),
            false,
        ),
        (
            "OEBPS/orphan.css".into(),
            br#".dead { color: red; }"#.to_vec(),
            false,
        ),
    ];
    let s2 = remove_unused_css(&mut with_js).unwrap();
    assert_eq!(s2.rules_removed, 0);
    assert_eq!(s2.stylesheets_removed, 0);

    let mut with_bad_link = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><link rel="stylesheet" href="/abs/unknown.css"/></head><body><p>Hi</p></body></html>"#.to_vec(),
            false,
        ),
        (
            "OEBPS/orphan.css".into(),
            br#".dead { color: red; }"#.to_vec(),
            false,
        ),
    ];
    let s3 = remove_unused_css(&mut with_bad_link).unwrap();
    assert_eq!(s3.stylesheets_removed, 0);
    assert!(with_bad_link.iter().any(|e| e.0 == "OEBPS/orphan.css"));
    assert_eq!(s3.rules_removed, 1);
}

#[test]
fn remove_unused_css_handles_crlf_stylesheets_and_media_queries() {
    let mut entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            b"<html>\r\n<head>\r\n<link rel=\"stylesheet\" href=\"main.css\"/>\r\n</head>\r\n<body><p class=\"live\">Hi</p></body>\r\n</html>".to_vec(),
            false,
        ),
        (
            "OEBPS/main.css".into(),
            b".live { color: #000; }\r\n.dead { color: #f00; }\r\n@media screen {\r\n  .live { margin: 0; }\r\n  .dead-media { padding: 4px; }\r\n}\r\n".to_vec(),
            false,
        ),
    ];
    let stats = remove_unused_css(&mut entries).unwrap();
    assert_eq!(stats.stylesheets_removed, 0);
    assert_eq!(stats.rules_removed, 2);
    let css = String::from_utf8_lossy(&entries[1].1);
    assert!(css.contains(".live"));
    assert!(!css.contains(".dead"));
    assert!(!css.contains(".dead-media"));
}

#[test]
fn remove_unused_css_fails_closed_on_non_utf8_stylesheet() {
    let mut entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><link rel="stylesheet" href="good.css"/></head><body><p class="keep">Hi</p></body></html>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/good.css".into(),
            br#".keep { color: #000; }"#.to_vec(),
            false,
        ),
        (
            "OEBPS/dead.css".into(),
            br#".dead { color: red; }"#.to_vec(),
            false,
        ),
        ("OEBPS/bad.css".into(), vec![0xFF, 0xFE, 0x00, 0x80], false),
    ];

    let stats = remove_unused_css(&mut entries).unwrap();
    assert_eq!(stats.stylesheets_removed, 0);
    assert!(entries.iter().any(|e| e.0 == "OEBPS/dead.css"));
    assert!(entries.iter().any(|e| e.0 == "OEBPS/bad.css"));
    assert!(entries.iter().any(|e| e.0 == "OEBPS/good.css"));
}

#[test]
fn fonts_and_layout_handle_css_comments_and_escaped_quotes_safely() {
    let mut font_entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="f1" href="Fonts/Tricky.ttf" media-type="font/ttf"/><item id="s1" href="main.css" media-type="text/css"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OPS/Fonts/Tricky.ttf".into(), vec![1, 2, 3, 4], false),
        (
            "OPS/main.css".into(),
            br#"@font-face { /* } */ font-family: "TrickyFont"; src: url("Fonts/Tricky.ttf"); }
.badge::before { content: "\"}"; font-family: "TrickyFont", serif; color: #222; }
.keep { line-height: 1.5; }"#
                .to_vec(),
            false,
        ),
    ];

    assert_eq!(remove_embedded_fonts(&mut font_entries).unwrap(), 1);
    let css = String::from_utf8_lossy(
        &font_entries
            .iter()
            .find(|e| e.0 == "OPS/main.css")
            .unwrap()
            .1,
    );
    assert!(!css.contains("@font-face"));
    assert!(!css.contains("TrickyFont"));
    assert!(css.contains(r#"content: "\"}";"#));
    assert!(css.contains("font-family: serif;"));
    assert!(css.contains(".keep { line-height: 1.5; }"));

    let layout_css = r#".note::before { /* } */ content: "\"}"; display: flex; color: #111; } .ok { margin: 0; }"#;
    let (cleaned, removed) = strip_unsupported_layout_css(layout_css, false);
    assert_eq!(removed, 1);
    assert!(!cleaned.contains("display: flex"));
    assert!(cleaned.contains(r#"content: "\"}""#));
    assert!(cleaned.contains("color: #111"));
    assert!(cleaned.contains(".ok { margin: 0; }"));
}

#[test]
fn remove_unused_css_handles_svg_style_empty_supports_and_import_cycles() {
    let mut entries = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest>
  <item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
  <item id="g1" href="fig.svg" media-type="image/svg+xml"/>
  <item id="s_a" href="a.css" media-type="text/css"/>
  <item id="s_b" href="b.css" media-type="text/css"/>
</manifest></package>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><link rel="stylesheet" href="a.css"/></head><body><p class="used-a">A</p></body></html>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/fig.svg".into(),
            br#"<svg xmlns="http://www.w3.org/2000/svg"><style>.svg-used { fill: #000; } .svg-dead { fill: #f00; }</style><rect class="svg-used"/></svg>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/a.css".into(),
            br#"@import "b.css";
.used-a { color: #111; }
@supports (display: grid) {
  .only-dead { display: grid; }
}"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/b.css".into(),
            br#"@import url("a.css");
.dead-b { color: #222; }"#
                .to_vec(),
            false,
        ),
    ];

    let stats = remove_unused_css(&mut entries).unwrap();
    assert_eq!(stats.stylesheets_removed, 0);
    assert_eq!(stats.rules_removed, 3);
    assert!(entries.iter().any(|e| e.0 == "OEBPS/a.css"));
    assert!(entries.iter().any(|e| e.0 == "OEBPS/b.css"));

    let svg = String::from_utf8_lossy(&entries.iter().find(|e| e.0 == "OEBPS/fig.svg").unwrap().1);
    assert!(svg.contains(".svg-used"));
    assert!(!svg.contains(".svg-dead"));

    let css_a = String::from_utf8_lossy(&entries.iter().find(|e| e.0 == "OEBPS/a.css").unwrap().1);
    assert!(css_a.contains(".used-a"));
    assert!(!css_a.contains("@supports"));
    assert!(!css_a.contains(".only-dead"));

    let css_b = String::from_utf8_lossy(&entries.iter().find(|e| e.0 == "OEBPS/b.css").unwrap().1);
    assert!(!css_b.contains(".dead-b"));
}

#[test]
fn css_cleanup_edge_cases_braces_comments_important_raw_html_and_non_utf8() {
    // Escaped/quoted brace inside property value must not break layout rule stripping
    let css = r#".box { content: "{"; position: fixed; color: #111; }"#;
    let (stripped, removed) = strip_unsupported_layout_css(css, false);
    assert_eq!(removed, 1);
    assert!(!stripped.contains("position: fixed"));
    assert!(stripped.contains(r#"content: "{""#));
    assert!(stripped.contains("color: #111"));

    // Raw HTML blocks (<script>, comments) must not be mutated when stripping meta viewport / style
    let mut layout_entries = vec![(
        "OEBPS/ch1.xhtml".into(),
        br#"<html><head><!-- <meta name="viewport" content="width=800"> --><meta name="viewport" content="width=800"></head><body><script>var h = '<p style="position:fixed">keep</p>';</script><p style="position: fixed; color: red;">ok</p></body></html>"#
            .to_vec(),
        false,
    )];
    let layout_removed = drop_unsupported_layout(&mut layout_entries);
    assert_eq!(layout_removed, 2);
    let html_out = String::from_utf8(layout_entries[0].1.clone()).unwrap();
    assert!(html_out.contains(r#"<!-- <meta name="viewport" content="width=800"> -->"#));
    assert!(html_out.contains(r#"var h = '<p style="position:fixed">keep</p>';"#));
    assert!(html_out.contains(r#"style="color: red;""#));

    // Embedded font cleanup ignores commented @font-face, ignores quoted content strings,
    // and preserves trailing !important on font-family declarations
    let mut font_entries = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="f1" href="Fonts/TrickyFont.ttf" media-type="font/ttf"/><item id="c1" href="main.css" media-type="text/css"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/Fonts/TrickyFont.ttf".into(), vec![0, 1, 2, 3], false),
        (
            "OEBPS/main.css".into(),
            br#"/* @font-face { font-family: "KeepComment"; src: url("x.ttf"); } */
@font-face { font-family: "TrickyFont"; src: url("Fonts/TrickyFont.ttf"); }
p { content: "font-family: TrickyFont, serif"; font-family: TrickyFont, Georgia, serif !important; }"#
                .to_vec(),
            false,
        ),
    ];
    let fonts_removed = remove_embedded_fonts(&mut font_entries).unwrap();
    assert_eq!(fonts_removed, 1);
    let font_css = String::from_utf8(font_entries[1].1.clone()).unwrap();
    assert!(font_css.contains(r#"/* @font-face { font-family: "KeepComment""#));
    assert!(!font_css.contains(r#"src: url("Fonts/TrickyFont.ttf")"#));
    assert!(font_css.contains(r#"content: "font-family: TrickyFont, serif""#));
    assert!(font_css.contains("font-family: Georgia, serif !important;"));

    // Commented <script> must NOT block unused CSS pruning, and quoted '>' inside attrs must work
    let mut unused_entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><style>.used { color: #000; } .dead { color: #999; }</style></head><body><!-- <script> --><div title="a > b" class="used">ok</div></body></html>"#
                .to_vec(),
            false,
        ),
    ];
    let unused_stats = remove_unused_css(&mut unused_entries).unwrap();
    assert_eq!(unused_stats.rules_removed, 1);
    let unused_html = String::from_utf8(unused_entries[0].1.clone()).unwrap();
    assert!(unused_html.contains(".used"));
    assert!(!unused_html.contains(".dead"));

    // Non-UTF-8 markup entry must fail closed even when there are no external .css files
    let mut non_utf8_entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><style>.used { color: #000; } .maybe { color: #999; }</style></head><body><p class="used">hi</p></body></html>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/bad.xhtml".into(), vec![0xFF, 0xFE, 0x80], false),
    ];
    let fail_closed_stats = remove_unused_css(&mut non_utf8_entries).unwrap();
    assert_eq!(fail_closed_stats.stylesheets_removed, 0);
    assert_eq!(fail_closed_stats.rules_removed, 0);
}

#[test]
fn attribute_regexes_ignore_hyphenated_prefixes_in_unused_and_layout() {
    let mut unused_entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><link data-rel="stylesheet" href="unlinked.css"/><link rel="stylesheet" data-href="fake.css" href="real.css"/></head><body><p class="keep">Hi</p></body></html>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/real.css".into(),
            br#".keep { color: #000; }"#.to_vec(),
            false,
        ),
        (
            "OEBPS/fake.css".into(),
            br#".keep { color: red; }"#.to_vec(),
            false,
        ),
        (
            "OEBPS/unlinked.css".into(),
            br#".keep { color: blue; }"#.to_vec(),
            false,
        ),
    ];
    let stats = remove_unused_css(&mut unused_entries).unwrap();
    assert_eq!(stats.stylesheets_removed, 2);
    assert!(unused_entries.iter().any(|e| e.0 == "OEBPS/real.css"));
    assert!(!unused_entries.iter().any(|e| e.0 == "OEBPS/fake.css"));
    assert!(!unused_entries.iter().any(|e| e.0 == "OEBPS/unlinked.css"));

    let mut layout_entries = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><meta data-property="rendition:layout">pre-paginated</meta><meta property="rendition:layout">pre-paginated</meta></metadata></package>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><meta data-name="viewport" content="width=800"/><meta name="viewport" data-content="width=800"/><meta name="viewport" content="initial-scale=1,max-width=800"/><meta name="viewport" content="width=800"/></head><body><p>Ok</p></body></html>"#
                .to_vec(),
            false,
        ),
    ];
    let removed = drop_unsupported_layout(&mut layout_entries);
    assert_eq!(removed, 2);
    let opf = String::from_utf8(layout_entries[0].1.clone()).unwrap();
    assert!(opf.contains(r#"<meta data-property="rendition:layout">pre-paginated</meta>"#));
    assert!(opf.contains(r#"<meta property="rendition:layout">reflowable</meta>"#));
    let html = String::from_utf8(layout_entries[1].1.clone()).unwrap();
    assert!(html.contains(r#"<meta data-name="viewport" content="width=800"/>"#));
    assert!(html.contains(r#"<meta name="viewport" data-content="width=800"/>"#));
    assert!(html.contains(r#"<meta name="viewport" content="initial-scale=1,max-width=800"/>"#));
    assert!(!html.contains(r#"<meta name="viewport" content="width=800"/>"#));
}

#[test]
fn css_cleanup_respects_comments_in_style_fonts_and_layout() {
    // Commented <style> block must stay untouched while active <style> is pruned.
    let mut unused_entries = vec![(
        "OEBPS/ch1.xhtml".into(),
        br#"<html><head><!-- <style>.keep-cmt { color: blue; }</style> --><style>.used { color: #000; } .dead { color: #f00; }</style></head><body><p class="used">hi</p></body></html>"#
            .to_vec(),
        false,
    )];
    let s = remove_unused_css(&mut unused_entries).unwrap();
    assert_eq!(s.rules_removed, 1);
    let html_out = String::from_utf8(unused_entries[0].1.clone()).unwrap();
    assert!(html_out.contains(".keep-cmt"), "{html_out}");
    assert!(!html_out.contains(".dead"), "{html_out}");

    // Trailing CSS comment after !important must preserve !important on font-family.
    let mut font_entries = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="f1" href="Fonts/Custom.ttf" media-type="font/ttf"/><item id="s1" href="main.css" media-type="text/css"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/Fonts/Custom.ttf".into(), vec![1, 2, 3], false),
        (
            "OEBPS/main.css".into(),
            br#"@font-face { font-family: "Custom"; src: url("Fonts/Custom.ttf"); } p { font-family: "Custom", serif !important /* keep */; }"#
                .to_vec(),
            false,
        ),
    ];
    assert_eq!(remove_embedded_fonts(&mut font_entries).unwrap(), 1);
    let css_out = String::from_utf8(font_entries[1].1.clone()).unwrap();
    assert!(
        css_out.contains("font-family: serif !important;"),
        "{css_out}"
    );

    // Commented rendition:layout in OPF must stay untouched.
    let mut layout_entries = vec![(
        "OEBPS/package.opf".into(),
        br#"<package><metadata><!-- <meta property="rendition:layout">pre-paginated</meta> --><meta property="rendition:layout">pre-paginated</meta></metadata></package>"#
            .to_vec(),
        false,
    )];
    assert_eq!(drop_unsupported_layout(&mut layout_entries), 1);
    let opf_out = String::from_utf8(layout_entries[0].1.clone()).unwrap();
    assert!(opf_out.contains(r#"<!-- <meta property="rendition:layout">pre-paginated</meta> -->"#));
    assert!(opf_out.contains(r#"<meta property="rendition:layout">reflowable</meta>"#));
}

#[test]
fn css_cleanup_round4_self_closing_style_untouched_font_family_and_cipher_uri() {
    // R4-03: self-closing <style/> must not prevent pruning a subsequent <style> block.
    let mut style_entries = vec![(
        "OEBPS/ch1.xhtml".into(),
        br#"<html><head><style/><style>.used { color: #000; } .dead { color: #999; }</style></head><body><p class="used">ok</p></body></html>"#
            .to_vec(),
        false,
    )];
    let css_stats = remove_unused_css(&mut style_entries).unwrap();
    assert_eq!(css_stats.rules_removed, 1);
    let html_out = String::from_utf8(style_entries[0].1.clone()).unwrap();
    assert!(html_out.contains(".used"));
    assert!(!html_out.contains(".dead"));

    // R4-08 & R4-09: untouched font-family stays byte-identical (comments preserved),
    // and CipherReference data-URI="..." does not trigger font encryption removal.
    let orig_font_family = "p { font-family: Georgia, /* keep comment */ serif !important; }";
    let mut font_entries = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="f1" href="Fonts/BookFont.ttf" media-type="font/ttf"/><item id="s1" href="main.css" media-type="text/css"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        (
            "META-INF/encryption.xml".into(),
            br#"<encryption><EncryptedData><CipherData><CipherReference data-URI="../OEBPS/Fonts/BookFont.ttf" URI="../OEBPS/other.dat"/></CipherData></EncryptedData></encryption>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/Fonts/BookFont.ttf".into(), vec![1, 2, 3], false),
        (
            "OEBPS/main.css".into(),
            format!(
                r#"@font-face {{ font-family: "BookFont"; src: url("Fonts/BookFont.ttf"); }} {orig_font_family}"#
            )
            .into_bytes(),
            false,
        ),
    ];
    assert_eq!(remove_embedded_fonts(&mut font_entries).unwrap(), 1);
    assert!(font_entries
        .iter()
        .any(|e| e.0 == "META-INF/encryption.xml"));
    let css_out = String::from_utf8(
        font_entries
            .iter()
            .find(|e| e.0 == "OEBPS/main.css")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(css_out.contains(orig_font_family), "{css_out}");
}

#[test]
fn css_cleanup_round5_short_style_quote_aware_link_fonts_and_cdata() {
    // R5-03 & R5-22a: short <style> block (<6 bytes) must find its own closing tag,
    // and quoted "<script>" inside an attribute must not trigger script fail-closed skip.
    let mut style_entries = vec![(
        "OEBPS/ch1.xhtml".into(),
        br#"<html><head><style>a{}</style><style>.used { color: #000; } .dead { color: #999; }</style></head><body><p class="used" title="&lt;script&gt;">ok</p><p title="<script>">ok2</p></body></html>"#
            .to_vec(),
        false,
    )];
    let css_stats = remove_unused_css(&mut style_entries).unwrap();
    assert_eq!(css_stats.rules_removed, 1);
    let html_out = String::from_utf8(style_entries[0].1.clone()).unwrap();
    assert!(html_out.contains("<style>a{}</style>"), "{html_out}");
    assert!(html_out.contains(".used"), "{html_out}");
    assert!(!html_out.contains(".dead"), "{html_out}");

    // R5-13: quote-aware <link> parsing and XML entity decoding keep styles/a&b.css referenced.
    let mut link_entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><link rel="stylesheet" data-note="a > b" href="styles/a&amp;b.css"/></head><body><p class="keep">ok</p></body></html>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/styles/a&b.css".into(),
            br#".keep { color: #111; } .drop { color: #888; }"#.to_vec(),
            false,
        ),
    ];
    let link_stats = remove_unused_css(&mut link_entries).unwrap();
    assert_eq!(link_stats.rules_removed, 1);
    let linked_css = String::from_utf8(link_entries[1].1.clone()).unwrap();
    assert!(linked_css.contains(".keep"), "{linked_css}");
    assert!(!linked_css.contains(".drop"), "{linked_css}");

    // R5-17: external/data @font-face rules stay intact; comment-only encryption.xml is removed.
    let mut font_entries = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="f1" href="Fonts/Local.ttf" media-type="font/ttf"/><item id="s1" href="main.css" media-type="text/css"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        (
            "META-INF/encryption.xml".into(),
            br#"<encryption><!-- EncryptedData --><EncryptedData><CipherData><CipherReference URI="../OEBPS/Fonts/Local.ttf"/></CipherData></EncryptedData></encryption>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/Fonts/Local.ttf".into(), vec![1, 2, 3], false),
        (
            "OEBPS/main.css".into(),
            br#"@font-face { font-family: "Local"; src: url("Fonts/Local.ttf"); } @font-face { font-family: "Remote"; src: url("https://example.com/r.woff2"); } @font-face { font-family: "Inline"; src: url("data:font/woff2;base64,AAAA"); }"#
                .to_vec(),
            false,
        ),
    ];
    assert_eq!(remove_embedded_fonts(&mut font_entries).unwrap(), 1);
    assert!(
        !font_entries
            .iter()
            .any(|e| e.0 == "META-INF/encryption.xml"),
        "encryption.xml with only a comment mentioning EncryptedData must be removed"
    );
    let css_out = String::from_utf8(
        font_entries
            .iter()
            .find(|e| e.0 == "OEBPS/main.css")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(!css_out.contains("Fonts/Local.ttf"), "{css_out}");
    assert!(css_out.contains("https://example.com/r.woff2"), "{css_out}");
    assert!(css_out.contains("data:font/woff2;base64,AAAA"), "{css_out}");

    // R5-17: non-UTF-8 encryption.xml returns Err instead of lossily mutating bytes.
    let mut bad_enc = vec![
        ("OEBPS/Fonts/Local.ttf".into(), vec![1, 2, 3], false),
        (
            "META-INF/encryption.xml".into(),
            vec![0xFF, 0xFE, 0x00],
            false,
        ),
    ];
    assert!(remove_embedded_fonts(&mut bad_enc).is_err());

    // R5-22b: CDATA sections containing rendition:layout must not be rewritten.
    let mut layout_entries = vec![(
        "OEBPS/package.opf".into(),
        br#"<package><metadata><![CDATA[<meta property="rendition:layout">pre-paginated</meta>]]><meta property="rendition:layout">pre-paginated</meta></metadata></package>"#
            .to_vec(),
        false,
    )];
    assert_eq!(drop_unsupported_layout(&mut layout_entries), 1);
    let opf_out = String::from_utf8(layout_entries[0].1.clone()).unwrap();
    assert!(
        opf_out.contains(r#"<![CDATA[<meta property="rendition:layout">pre-paginated</meta>]]>"#),
        "{opf_out}"
    );
    assert!(
        opf_out.contains(r#"<meta property="rendition:layout">reflowable</meta>"#),
        "{opf_out}"
    );
}

#[test]
fn css_cleanup_round6_style_attr_cdata_import_comment_and_local_font() {
    // R6-03: quote-aware style attr parsing must not rewrite style="..." inside another attribute value.
    let mut attr_entries = vec![(
        "OEBPS/ch1.xhtml".into(),
        br#"<html><body><p title='x style="position:fixed"' style="position: fixed; color: #111;">ok</p></body></html>"#
            .to_vec(),
        false,
    )];
    let removed_layout = drop_unsupported_layout(&mut attr_entries);
    assert_eq!(removed_layout, 1);
    let attr_html = String::from_utf8(attr_entries[0].1.clone()).unwrap();
    assert!(
        attr_html.contains(r#"title='x style="position:fixed"'"#),
        "{attr_html}"
    );
    assert!(attr_html.contains(r#"style="color: #111;""#), "{attr_html}");

    // R6-05 & R6-08a & R6-10: CDATA containing '<!--', quoted @import, and '<script>' inside <style>
    // must not suppress unused CSS pruning.
    let mut unused_entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><style>.a::before { content: "<script>"; } .dead { color: red; }</style><![CDATA[ <!-- ]]><link rel="stylesheet" href="live.css"/></head><body><p class="a">hi</p></body></html>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/live.css".into(),
            br#".a::before { content: '@import "https://example.com/missing.css";'; color: #000; }"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/orphan.css".into(),
            br#".orphan { color: blue; }"#.to_vec(),
            false,
        ),
    ];
    let unused_stats = remove_unused_css(&mut unused_entries).unwrap();
    assert_eq!(unused_stats.stylesheets_removed, 1);
    assert_eq!(unused_stats.rules_removed, 1);
    assert!(unused_entries.iter().any(|e| e.0 == "OEBPS/live.css"));
    assert!(!unused_entries.iter().any(|e| e.0 == "OEBPS/orphan.css"));
    let unused_html = String::from_utf8(unused_entries[0].1.clone()).unwrap();
    assert!(!unused_html.contains(".dead"), "{unused_html}");

    // R6-09: comment between value and !important must still drop fixed positioning.
    let (stripped, count) = strip_unsupported_layout_css(
        ".nav { position: fixed /* note */ !important; color: #000; }",
        false,
    );
    assert_eq!(count, 1);
    assert!(!stripped.contains("position: fixed"), "{stripped}");
    assert!(stripped.contains("color: #000"), "{stripped}");

    // R6-15: local()-only @font-face must be preserved when embedded fonts are removed.
    let mut font_entries = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="f1" href="Fonts/Emb.ttf" media-type="font/ttf"/><item id="s1" href="main.css" media-type="text/css"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/Fonts/Emb.ttf".into(), vec![1, 2, 3], false),
        (
            "OEBPS/main.css".into(),
            br#"@font-face { font-family: "Emb"; src: url("Fonts/Emb.ttf"); } @font-face { font-family: "Sys"; src: local("Georgia"); }"#
                .to_vec(),
            false,
        ),
    ];
    assert_eq!(remove_embedded_fonts(&mut font_entries).unwrap(), 1);
    let css_out = String::from_utf8(font_entries[1].1.clone()).unwrap();
    assert!(!css_out.contains("Fonts/Emb.ttf"), "{css_out}");
    assert!(css_out.contains(r#"local("Georgia")"#), "{css_out}");
}

#[test]
fn css_cleanup_round7_xml_stylesheet_quoted_attrs_css_parens_and_position_cascade() {
    // RS-09: <?xml-stylesheet?> with '?' inside href query string must still keep theme.css,
    // quoted class/id inside other attributes must not suppress pruning, and ';' / '{' inside
    // CSS url(...) / [...] must not corrupt unused rule pruning.
    let mut entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<?xml version="1.0"?><?xml-stylesheet type="text/css" href="theme.css?v=1"?><html xmlns="http://www.w3.org/1999/xhtml"><body><p title='class="dead" id="ghost"' class="live">hi</p></body></html>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/theme.css".into(),
            br#".live { background: url("data:image/svg+xml;charset=utf8,<svg/>"); color: #111; } .dead[data-x="{"] { color: red; }"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/orphan.css".into(),
            br#".unused { color: blue; }"#.to_vec(),
            false,
        ),
    ];
    let stats = remove_unused_css(&mut entries).unwrap();
    assert_eq!(stats.stylesheets_removed, 1);
    assert_eq!(stats.rules_removed, 1);
    assert!(entries.iter().any(|e| e.0 == "OEBPS/theme.css"));
    assert!(!entries.iter().any(|e| e.0 == "OEBPS/orphan.css"));
    let theme_css = String::from_utf8(
        entries
            .iter()
            .find(|e| e.0 == "OEBPS/theme.css")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(theme_css.contains(".live"), "{theme_css}");
    assert!(
        theme_css.contains("data:image/svg+xml;charset=utf8"),
        "{theme_css}"
    );
    assert!(!theme_css.contains(".dead"), "{theme_css}");

    // RS-14: final effective position after cascade & !important governs offset/z-index pruning.
    let (overridden_rel, count1) = strip_unsupported_layout_css(
        ".badge { position: fixed; position: relative; top: 4px; z-index: 2; color: #222; }",
        false,
    );
    assert_eq!(count1, 1);
    assert!(
        !overridden_rel.contains("position: fixed"),
        "{overridden_rel}"
    );
    assert!(
        overridden_rel.contains("position: relative"),
        "{overridden_rel}"
    );
    assert!(overridden_rel.contains("top: 4px"), "{overridden_rel}");
    assert!(overridden_rel.contains("z-index: 2"), "{overridden_rel}");

    let (important_fixed, count2) = strip_unsupported_layout_css(
        ".pin { position: fixed !important; position: relative; top: 4px; color: #222; }",
        false,
    );
    // Count is declarations removed: position:fixed !important plus top.
    assert_eq!(count2, 2);
    assert!(
        !important_fixed.contains("position: fixed"),
        "{important_fixed}"
    );
    assert!(!important_fixed.contains("top: 4px"), "{important_fixed}");
    assert!(
        important_fixed.contains("position: relative"),
        "{important_fixed}"
    );
    assert!(important_fixed.contains("color: #222"), "{important_fixed}");
}

#[test]
fn css_layout_top_level_at_rules_preserved_when_rules_stripped() {
    let css = r#"@charset "UTF-8";
@import url("fonts.css");
.flex-box { display: flex; }
.normal { color: red; }
"#;
    let (cleaned, removed) = strip_unsupported_layout_css(css, false);
    assert_eq!(removed, 1);
    assert!(cleaned.contains(r#"@charset "UTF-8";"#), "{cleaned}");
    assert!(
        cleaned.contains(r#"@import url("fonts.css");"#),
        "{cleaned}"
    );
    assert!(cleaned.contains("color: red;"), "{cleaned}");
    assert!(!cleaned.contains("display: flex"), "{cleaned}");
}

#[test]
fn css_layout_clean_declaration_handles_comments_in_property_names() {
    let css = ".box { /* comment */ display: flex; color: green; }";
    let (cleaned, removed) = strip_unsupported_layout_css(css, false);
    assert_eq!(removed, 1);
    assert!(!cleaned.contains("display: flex"), "{cleaned}");
    assert!(cleaned.contains("color: green;"), "{cleaned}");
}

#[test]
fn css_layout_rendition_layout_handles_namespaced_opf_meta() {
    let mut entries = vec![(
        "OEBPS/content.opf".into(),
        br#"<package xmlns:opf="http://www.idpf.org/2007/opf"><metadata>
  <opf:meta property="rendition:layout">pre-paginated</opf:meta>
</metadata></package>"#
            .to_vec(),
        false,
    )];
    let removed = drop_unsupported_layout(&mut entries);
    assert_eq!(removed, 1);
    let opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(opf.contains("reflowable"), "{opf}");
    assert!(!opf.contains("pre-paginated"), "{opf}");
}

#[test]
fn remove_unused_css_follows_imports_without_whitespace_before_quote() {
    let mut entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><link rel="stylesheet" href="main.css"/></head><body><p class="a">Hi</p></body></html>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/main.css".into(),
            br#"@import"live.css";
@import'live2.css';
.a { color: #000; }"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/live.css".into(),
            br#".a { margin: 0; }"#.to_vec(),
            false,
        ),
        (
            "OEBPS/live2.css".into(),
            br#".a { padding: 0; }"#.to_vec(),
            false,
        ),
    ];
    let stats = remove_unused_css(&mut entries).unwrap();
    assert_eq!(stats.stylesheets_removed, 0);
    assert!(entries.iter().any(|e| e.0 == "OEBPS/live.css"));
    assert!(entries.iter().any(|e| e.0 == "OEBPS/live2.css"));
}

#[test]
fn remove_embedded_fonts_preserves_generic_and_kept_families_and_handles_comment_before_colon() {
    let mut entries = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="f1" href="Fonts/Dead.ttf" media-type="font/ttf"/><item id="s1" href="main.css" media-type="text/css"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/Fonts/Dead.ttf".into(), vec![1, 2, 3], false),
        (
            "OEBPS/main.css".into(),
            br#"@font-face { font-family: "serif"; src: url("Fonts/Dead.ttf"); }
@font-face { font-family: "Shared"; src: url("Fonts/Dead.ttf"); }
@font-face { font-family: "Shared"; src: local("Georgia"); }
@font-face { font-family: "DropMe"; src: url("Fonts/Dead.ttf"); }
p { font-family: "Shared", serif; }
span { font-family/*c*/: "DropMe", sans-serif; }"#
                .to_vec(),
            false,
        ),
    ];
    assert_eq!(remove_embedded_fonts(&mut entries).unwrap(), 1);
    let css = String::from_utf8(
        entries
            .iter()
            .find(|e| e.0 == "OEBPS/main.css")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(css.contains(r#"local("Georgia")"#), "{css}");
    assert!(css.contains(r#"font-family: "Shared", serif;"#), "{css}");
    assert!(!css.contains("DropMe"), "{css}");
    assert!(css.contains("sans-serif;"), "{css}");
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

#[test]
fn strip_css_comments_handles_strings_escapes_utf8_and_adjacent_tokens() {
    assert_eq!(strip_css_comments("a/*c*/b"), "a b");
    assert_eq!(
        strip_css_comments("/*one*//*two*/p{color:red}"),
        "  p{color:red}"
    );
    assert_eq!(
        strip_css_comments("p::before { content: \"/* keep */\"; }"),
        "p::before { content: \"/* keep */\"; }"
    );
    assert_eq!(
        strip_css_comments("p::after { content: 'a\\'' + \"\\\"/* keep */\\\"\"; }"),
        "p::after { content: 'a\\'' + \"\\\"/* keep */\\\"\"; }"
    );
    assert_eq!(
        strip_css_comments("/* ąćęłńóśźż */ .klasa { content: \"łódź /* nie */\"; }"),
        "  .klasa { content: \"łódź /* nie */\"; }"
    );
    // Unclosed quote preserves tail without panicking.
    let unclosed_quote = "p { content: \"/* open";
    assert_eq!(strip_css_comments(unclosed_quote), unclosed_quote);
    // Unclosed comment preserves tail without panicking.
    let unclosed_comment = "p { color: black; } /* trailing";
    assert_eq!(strip_css_comments(unclosed_comment), unclosed_comment);
}

#[test]
fn aud02_aud20_deep_css_nesting_and_xml_stylesheet_preservation() {
    let mut deep_css = String::new();
    for _ in 0..150 {
        deep_css.push_str("@media screen { ");
    }
    deep_css.push_str(".flex { display: flex; }");
    for _ in 0..150 {
        deep_css.push('}');
    }
    let (layout_out, _) = strip_unsupported_layout_css(&deep_css, false);
    assert!(layout_out.contains(".flex { display: flex; }"));

    let mut deep_entries = vec![
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><head><link rel="stylesheet" href="deep.css"/></head><body><p class="keep">ok</p></body></html>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/deep.css".into(), deep_css.into_bytes(), false),
    ];
    let _ = remove_unused_css(&mut deep_entries).unwrap();
    assert!(deep_entries.iter().any(|e| e.0 == "OEBPS/deep.css"));

    // Plain .xml document with <?xml-stylesheet?> must keep its referenced CSS alive.
    let mut xml_entries = vec![
        (
            "OEBPS/toc.xml".into(),
            br#"<?xml version="1.0"?><?xml-stylesheet type="text/css" href="styles/book.css"?><book><item class="live">1</item></book>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/styles/book.css".into(),
            br#".live { color: #000; }"#.to_vec(),
            false,
        ),
        (
            "OEBPS/styles/orphan.css".into(),
            br#".dead { color: #999; }"#.to_vec(),
            false,
        ),
    ];
    let stats = remove_unused_css(&mut xml_entries).unwrap();
    assert_eq!(stats.stylesheets_removed, 1);
    assert!(xml_entries.iter().any(|e| e.0 == "OEBPS/styles/book.css"));
    assert!(!xml_entries.iter().any(|e| e.0 == "OEBPS/styles/orphan.css"));
}

#[test]
fn rev05_unbalanced_brace_fails_closed_and_comment_only_media_dropped() {
    let unbalanced = ".ok { display: flex; } @media screen { .broken { display: flex; color: red;";
    let (out, removed) = strip_unsupported_layout_css(unbalanced, false);
    assert_eq!(removed, 1);
    assert!(
        out.contains(".broken { display: flex; color: red;"),
        "{out}"
    );

    let comment_only_media = "@media screen { /* keep-comment */ .flex { display: flex; } }";
    let (media_out, media_removed) = strip_unsupported_layout_css(comment_only_media, false);
    assert_eq!(media_removed, 1);
    assert!(!media_out.contains("@media"), "{media_out}");
}

#[test]
fn rev06_encryption_xml_preserves_doctype_before_encrypted_data() {
    let enc_xml = concat!(
        r#"<?xml version="1.0" encoding="UTF-8"?>"#,
        r#"<!DOCTYPE encryption [<!ELEMENT encryption ANY>]>"#,
        r#"<encryption xmlns="urn:oasis:names:tc:opendocument:xmlns:container">"#,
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
    assert!(
        cleaned.contains("<!DOCTYPE encryption [<!ELEMENT encryption ANY>]>"),
        "{cleaned}"
    );
    assert!(!cleaned.contains("OEBPS/fonts/a.woff2"), "{cleaned}");
    assert!(cleaned.contains("OEBPS/secret.bin"), "{cleaned}");
}
