use nuflow_epub_optimizer::{
    clean_img_alt, is_html_file, strip_img_alt, transform_html, types::Settings,
};

#[test]
fn strip_img_alt_double_quoted_cover_png() {
    let input =
        r#"<img src="Images/cover.webp" alt="cover.png" style="width:100%" class="cov" id="c1" />"#;
    let (out, count) = strip_img_alt(input);
    assert_eq!(count, 1);
    assert_eq!(
        out,
        r#"<img src="Images/cover.webp" style="width:100%" class="cov" id="c1" />"#
    );
}

#[test]
fn strip_img_alt_single_quoted_jpg() {
    let input = r#"<img id="p1" alt='image.jpg' src="Images/photo.webp" class="hero"/>"#;
    let (out, count) = strip_img_alt(input);
    assert_eq!(count, 1);
    assert_eq!(
        out,
        r#"<img id="p1" src="Images/photo.webp" class="hero"/>"#
    );
}

#[test]
fn strip_img_alt_empty() {
    let input = r#"<img src="Images/icon.webp" alt="" style="height:1em"/>"#;
    let (out, count) = strip_img_alt(input);
    assert_eq!(count, 1);
    assert_eq!(out, r#"<img src="Images/icon.webp" style="height:1em"/>"#);
}

#[test]
fn strip_img_alt_preserves_images_without_alt_and_data_alt() {
    let input =
        r#"<img src="Images/plain.webp" data-alt="keep-me" class="img" id="i2" style="border:0"/>"#;
    let (out, count) = strip_img_alt(input);
    assert_eq!(count, 0);
    assert_eq!(out, input);
}

#[test]
fn strip_img_alt_multiple_images_in_one_xhtml_document() {
    let input = r#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml">
<body>
  <img src="Images/cover.webp" alt="cover.png" class="cover" />
  <p>Tekst książki</p>
  <img id="p2" alt='image.jpg' src="Images/fig1.webp" style="max-width:100%"/>
  <img src="Images/fig2.webp" alt=""/>
  <img src="Images/fig3.webp" class="no-alt"/>
</body>
</html>"#;
    let expected = r#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml">
<body>
  <img src="Images/cover.webp" class="cover" />
  <p>Tekst książki</p>
  <img id="p2" src="Images/fig1.webp" style="max-width:100%"/>
  <img src="Images/fig2.webp"/>
  <img src="Images/fig3.webp" class="no-alt"/>
</body>
</html>"#;
    let (out, count) = strip_img_alt(input);
    assert_eq!(count, 3);
    assert_eq!(out, expected);
}

#[test]
fn strip_img_alt_polish_filenames_multiline_and_script_comments() {
    let input = concat!(
        "<!-- <img src=\"commented.webp\" alt=\"keep-comment.png\"/> -->",
        "<script>var s = '<img src=\"js.webp\" alt=\"keep-js.png\"/>';</script>",
        "<img\n  src=\"Obrazy Żółć/zażółć_gęślą_jaźń.webp\"\n  alt=\"zażółć_gęślą_jaźń.png\"\n  id=\"pl1\" class=\"ilustracja\" style=\"margin:0\" />",
        "<IMG ALT=\"CAPS > arrow\" src=\"Obrazy/ą_ć_ę_ł_ń_ó_ś_ź_ż.webp\"/>"
    );
    let expected = concat!(
        "<!-- <img src=\"commented.webp\" alt=\"keep-comment.png\"/> -->",
        "<script>var s = '<img src=\"js.webp\" alt=\"keep-js.png\"/>';</script>",
        "<img\n  src=\"Obrazy Żółć/zażółć_gęślą_jaźń.webp\"\n  id=\"pl1\" class=\"ilustracja\" style=\"margin:0\" />",
        "<IMG src=\"Obrazy/ą_ć_ę_ł_ń_ó_ś_ź_ż.webp\"/>"
    );
    let (out, count) = strip_img_alt(input);
    assert_eq!(count, 2);
    assert_eq!(out, expected);
}

#[test]
fn transform_html_cleans_text_but_preserves_pre_blocks() {
    let input = "<p>ﬁle&nbsp  test\u{200B}</p><pre>ﬁle  keep</pre>";
    let settings = Settings {
        repair: true,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let (out, counts) = transform_html(input, settings);
    assert_eq!(out, "<p>file&nbsp; test</p><pre>ﬁle  keep</pre>");
    assert_eq!(counts.get("HTML: missing entity semicolon"), Some(&1));
    assert_eq!(counts.get("U+200B zero-width space"), Some(&1));
}

#[test]
fn transform_html_tracks_nested_protected_tags_and_self_closing_scripts() {
    let input =
        "<script src=\"app.js\" /><pre><code>a  b\u{200B}</code>  keep&nbsp  c</pre><p>ﬁx  d&nbsp </p>";
    let settings = Settings {
        repair: true,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let (out, counts) = transform_html(input, settings);
    assert_eq!(
        out,
        "<script src=\"app.js\" /><pre><code>a  b\u{200B}</code>  keep&nbsp  c</pre><p>fix d&nbsp; </p>"
    );
    assert_eq!(counts.get("HTML: missing entity semicolon"), Some(&1));
    assert_eq!(counts.get("Repeated spaces/tabs"), Some(&1));
}

#[test]
fn transform_html_respects_individual_category_toggles() {
    let input = "<p>soft\u{00AD}hyphen  ﬁle\u{200B}a\u{00A0}b&nbsp end</p>";
    let settings = Settings {
        repair: false,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories {
            soft_hyphen: true,
            ..nuflow_epub_optimizer::types::CleanCategories::NONE
        },
        ..Default::default()
    };
    let (out, counts) = transform_html(input, settings);
    assert_eq!(out, "<p>softhyphen  ﬁle\u{200B}a\u{00A0}b&nbsp end</p>");
    assert_eq!(counts.len(), 1);
    assert_eq!(counts.get("U+00AD soft hyphen"), Some(&1));
}

#[test]
fn is_html_file_and_strip_img_alt_edge_cases() {
    for p in ["ch1.xhtml", "index.HTML", "note.htm", "OEBPS/sec.XHtml"] {
        assert!(is_html_file(p), "expected HTML: {p}");
    }
    for p in ["package.opf", "styles.css", "diagram.svg", "data.xml"] {
        assert!(!is_html_file(p), "expected non-HTML: {p}");
    }

    let input = concat!(
        "<![CDATA[<img src=\"cdata.webp\" alt=\"keep-cdata\"/>]]>",
        "<style>/* <img src=\"css.webp\" alt=\"keep-css\"/> */</style>",
        "<svg><image href=\"vector.png\" alt=\"keep-image-tag\"/></svg>",
        "<img alt=\"only\">",
        "<img src=\"a.webp\" alt=unquoted alt class=\"hero\"/>"
    );
    let expected = concat!(
        "<![CDATA[<img src=\"cdata.webp\" alt=\"keep-cdata\"/>]]>",
        "<style>/* <img src=\"css.webp\" alt=\"keep-css\"/> */</style>",
        "<svg><image href=\"vector.png\" alt=\"keep-image-tag\"/></svg>",
        "<img>",
        "<img src=\"a.webp\" class=\"hero\"/>"
    );
    let (out, count) = strip_img_alt(input);
    assert_eq!(count, 3);
    assert_eq!(out, expected);
}

#[test]
fn transform_html_repairs_all_six_entities_and_preserves_tag_attributes() {
    let input = "<a href=\"ch2.xhtml?x=1&amp=2&nbsp=3\">A &amp B &lt C &gt D &quot \" &apos ' &nbsp</a>&copy &amp;";
    let settings = Settings {
        repair: true,
        clean: false,
        ..Default::default()
    };
    let (out, counts) = transform_html(input, settings);
    assert_eq!(
        out,
        "<a href=\"ch2.xhtml?x=1&amp=2&nbsp=3\">A &amp; B &lt; C &gt; D &quot; \" &apos; ' &nbsp;</a>&copy &amp;"
    );
    assert_eq!(counts.get("HTML: missing entity semicolon"), Some(&6));
}

#[test]
fn transform_html_preserves_script_and_style_blocks_without_tag_prefix_confusion() {
    let input = concat!(
        "<style>p::before { content: \"ﬁle  &nbsp\"; }</style>",
        "<script>var x = \"ﬁx  &amp\u{200B}\";</script>",
        "<preface>ﬁx  test</preface>",
        "<scripted>a\t\tb</scripted>"
    );
    let settings = Settings {
        repair: true,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let (out, counts) = transform_html(input, settings);
    assert_eq!(
        out,
        concat!(
            "<style>p::before { content: \"ﬁle  &nbsp\"; }</style>",
            "<script>var x = \"ﬁx  &amp\u{200B}\";</script>",
            "<preface>fix test</preface>",
            "<scripted>a b</scripted>"
        )
    );
    assert_eq!(counts.get("Ligature ﬁ → fi"), Some(&1));
    assert_eq!(counts.get("Repeated spaces/tabs"), Some(&2));
}

#[test]
fn transform_html_cleans_all_invisibles_ligatures_tabs_and_nbsp() {
    let input = "<p>\u{200B}\u{200C}\u{200D}\u{2060}\u{FEFF}ﬁ ﬂ ﬀ ﬃ ﬄ ﬅ ﬆ  \t \u{00A0}ok</p>";
    let settings = Settings {
        repair: false,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let (out, counts) = transform_html(input, settings);
    assert_eq!(out, "<p>fi fl ff ffi ffl st st  ok</p>");
    assert_eq!(counts.get("U+200B zero-width space"), Some(&1));
    assert_eq!(counts.get("U+200C zero-width non-joiner"), Some(&1));
    assert_eq!(counts.get("U+200D zero-width joiner"), Some(&1));
    assert_eq!(counts.get("U+2060 word joiner"), Some(&1));
    assert_eq!(counts.get("U+FEFF BOM"), Some(&1));
    assert_eq!(counts.get("Ligature ﬁ → fi"), Some(&1));
    assert_eq!(counts.get("Ligature ﬂ → fl"), Some(&1));
    assert_eq!(counts.get("Ligature ﬀ → ff"), Some(&1));
    assert_eq!(counts.get("Ligature ﬃ → ffi"), Some(&1));
    assert_eq!(counts.get("Ligature ﬄ → ffl"), Some(&1));
    assert_eq!(counts.get("Ligature ﬅ → st"), Some(&1));
    assert_eq!(counts.get("Ligature ﬆ → st"), Some(&1));
    assert_eq!(counts.get("Repeated spaces/tabs"), Some(&1));
    assert_eq!(counts.get("U+00A0 non-breaking space"), Some(&1));
}

#[test]
fn strip_img_alt_and_transform_html_handle_windows_crlf_endings() {
    let input = "<html>\r\n<body>\r\n<img\r\n  src=\"cover.png\"\r\n  alt=\"stale.png\"\r\n/>\r\n<p>A&nbsp ﬁne  line</p>\r\n<pre>keep  ﬁ\r\nline</pre>\r\n</body>\r\n</html>";
    let (no_alt, removed) = strip_img_alt(input);
    assert_eq!(removed, 1);
    assert!(!no_alt.contains("alt="));
    assert!(no_alt.contains("src=\"cover.png\""));

    let settings = Settings {
        repair: true,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let (out, counts) = transform_html(&no_alt, settings);
    assert!(out.contains("<p>A&nbsp; fine line</p>"));
    assert!(out.contains("<pre>keep  ﬁ\r\nline</pre>"));
    assert_eq!(counts.get("HTML: missing entity semicolon"), Some(&1));
    assert_eq!(counts.get("Ligature ﬁ → fi"), Some(&1));
}

#[test]
fn transform_html_ignores_comments_cdata_script_angles_and_quoted_gt() {
    let input = concat!(
        r#"<html><body>"#,
        r#"<!-- <pre>keep  raw</pre> --><p>a  b</p>"#,
        r#"<![CDATA[<pre>cdata  raw</pre>]]><p>c  d</p>"#,
        r#"<script>if (a < b && c > d) { var s = "</script>"; var t = "x  y"; }</script>"#,
        r#"<p>1 < 2  3</p>"#,
        r#"<span title="a > b">e  f</span>"#,
        r#"</body></html>"#,
    );
    let settings = Settings {
        repair: true,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let (out, _counts) = transform_html(input, settings);
    assert!(out.contains(r#"<!-- <pre>keep  raw</pre> --><p>a b</p>"#));
    assert!(out.contains(r#"<![CDATA[<pre>cdata  raw</pre>]]><p>c d</p>"#));
    assert!(out.contains(
        r#"<script>if (a < b && c > d) { var s = "</script>"; var t = "x  y"; }</script>"#
    ));
    assert!(out.contains(r#"<p>1 < 2 3</p>"#));
    assert!(out.contains(r#"<span title="a > b">e f</span>"#));
}

#[test]
fn strip_img_alt_preserves_self_closing_slash_with_unquoted_alt() {
    let (out1, c1) = strip_img_alt(r#"<img src="a.webp" alt=foo/>"#);
    assert_eq!((out1.as_str(), c1), (r#"<img src="a.webp"/>"#, 1));

    let (out2, c2) = strip_img_alt(r#"<img alt=foo/>"#);
    assert_eq!((out2.as_str(), c2), (r#"<img/>"#, 1));

    let (out3, c3) = strip_img_alt(r#"<img src=images/a.png alt=foo/>"#);
    assert_eq!((out3.as_str(), c3), (r#"<img src=images/a.png/>"#, 1));

    let (out4, c4) = strip_img_alt(r#"<img src="a.webp" alt=foo/ >"#);
    assert_eq!((out4.as_str(), c4), (r#"<img src="a.webp"/ >"#, 1));
}

#[test]
fn strip_img_alt_handles_self_closing_script_and_style_tags() {
    let input = concat!(
        r#"<script src="app.js" />"#,
        r#"<img src="a.webp" alt="stale.png"/>"#,
        r#"<script>var x = '<img src="b.webp" alt="keep-js"/>';</script>"#,
        r#"<style/>"#,
        r#"<img src="c.webp" alt="stale2.png"/>"#,
        r#"<style>.a { content: '<img alt="keep-css"/>'; }</style>"#,
    );
    let expected = concat!(
        r#"<script src="app.js" />"#,
        r#"<img src="a.webp"/>"#,
        r#"<script>var x = '<img src="b.webp" alt="keep-js"/>';</script>"#,
        r#"<style/>"#,
        r#"<img src="c.webp"/>"#,
        r#"<style>.a { content: '<img alt="keep-css"/>'; }</style>"#,
    );
    let (out, count) = strip_img_alt(input);
    assert_eq!(count, 2);
    assert_eq!(out, expected);
}

#[test]
fn clean_img_alt_decodes_full_percent_encoded_filenames_safely() {
    let html = concat!(
        r#"<img src="img/za%C5%BC%C3%B3%C5%82%C4%87%20g%C4%99%C5%9Bl%C4%85.jpg" alt="zażółć gęślą"/>"#,
        r#"<img src="img/photo%20name.png" alt="photo name.png"/>"#,
        "<img src=\"img/bad%aé.png\" alt=\"Descriptive caption\"/>",
    );
    let (out, removed) = nuflow_epub_optimizer::clean_img_alt(html, false);
    assert_eq!(removed, 2, "{out}");
    assert!(out.contains(r#"alt="Descriptive caption""#), "{out}");
    assert!(!out.contains(r#"alt="zażółć gęślą""#), "{out}");
    assert!(!out.contains(r#"alt="photo name.png""#), "{out}");
}

#[test]
fn html_cleanup_handles_backticks_urls_and_consecutive_entities() {
    // Backtick inside <style> must not swallow closing </style>, and unclosed backtick
    // inside <script> must fall back so trailing <img> is still cleaned.
    let input = concat!(
        r#"<style>/* ` */ .a { color: #000; }</style>"#,
        r#"<img src="a.webp" alt="a.webp"/>"#,
        r#"<script>const s = `unclosed</script>"#,
        r#"<img src="b.webp" alt="b.webp"/>"#,
    );
    let (stripped, removed) = strip_img_alt(input);
    assert_eq!(removed, 2, "{stripped}");
    assert!(!stripped.contains(r#"alt="a.webp""#));
    assert!(!stripped.contains(r#"alt="b.webp""#));

    // URL query parameters must stay untouched while consecutive entities both repair.
    let settings = nuflow_epub_optimizer::types::Settings {
        repair: true,
        clean: false,
        ..Default::default()
    };
    let (repaired, details) = nuflow_epub_optimizer::transform_html(
        r#"<p>https://example.com/?a=1&lt=2&amp=3 and &amp&amp end</p>"#,
        settings,
    );
    assert!(
        repaired.contains("https://example.com/?a=1&lt=2&amp=3"),
        "{repaired}"
    );
    assert!(repaired.contains("and &amp;&amp; end"), "{repaired}");
    assert_eq!(details.get("HTML: missing entity semicolon"), Some(&2));
}

#[test]
fn repair_missing_entities_handles_non_ascii_after_h_prefix_without_panicking() {
    let settings = Settings {
        repair: true,
        clean: false,
        ..Default::default()
    };
    let input = "<p>hxxxxxé hxxxxxxé HTTP://example.com/?a=1&lt=2 and &amp end</p>";
    let (repaired, details) = transform_html(input, settings);
    assert!(repaired.contains("hxxxxxé hxxxxxxé"), "{repaired}");
    assert!(
        repaired.contains("HTTP://example.com/?a=1&lt=2"),
        "{repaired}"
    );
    assert!(repaired.contains("and &amp; end"), "{repaired}");
    assert_eq!(details.get("HTML: missing entity semicolon"), Some(&1));
}

#[test]
fn html_cleanup_decodes_alt_entities_handles_backslash_newline_and_space_collapse() {
    // Entity-encoded nbsp/filename alt values are treated as meaningless while real captions stay.
    let img_html = concat!(
        r#"<img src="img/a.webp" alt="&nbsp; &#160; &#xA0;"/>"#,
        r#"<img src="img/a&amp;b.webp" alt="a&amp;b.webp"/>"#,
        r#"<img src="img/fig.webp" alt="Diagram &amp; Chart"/>"#,
    );
    let (cleaned_imgs, removed_alts) = nuflow_epub_optimizer::clean_img_alt(img_html, false);
    assert_eq!(removed_alts, 2, "{cleaned_imgs}");
    assert!(
        cleaned_imgs.contains(r#"alt="Diagram &amp; Chart""#),
        "{cleaned_imgs}"
    );

    // Trailing backslash before newline in an unterminated JS/CSS quote must not swallow the next line.
    let multiline_script =
        "<script>var x = 'unterminated\\\n</script><img src=\"x.webp\" alt=\"x.webp\"/>";
    let (after_script, removed_script_img) = strip_img_alt(multiline_script);
    assert_eq!(removed_script_img, 1, "{after_script}");
    assert!(!after_script.contains(r#"alt="x.webp""#), "{after_script}");

    // Invisible char between single spaces merges into repeated space collapse; single tab stays intact.
    let settings = Settings {
        repair: false,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let (text_out, counts) = transform_html("<p>a \u{200B} b\tc</p>", settings);
    assert_eq!(text_out, "<p>a b\tc</p>");
    assert_eq!(counts.get("U+200B zero-width space"), Some(&1));
    assert_eq!(counts.get("Repeated spaces/tabs"), Some(&1));
}

#[test]
fn html_cleanup_unclosed_pre_or_code_does_not_swallow_subsequent_blocks() {
    let settings = Settings {
        repair: false,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let input = "<p><code>raw code</p><p>Chapter 2: a \u{200B} b</p>";
    let (out, counts) = transform_html(input, settings);
    assert!(out.contains("a b"), "{out}");
    assert_eq!(counts.get("U+200B zero-width space"), Some(&1));
}

#[test]
fn html_cleanup_clean_img_alt_breaks_on_unclosed_tag_without_dos() {
    let mut input = String::from(r#"<img src="test.jpg" alt="test.jpg"/> <img src="unclosed"#);
    for _ in 0..100 {
        input.push('<');
    }
    let (out, removed) = clean_img_alt(&input, true);
    assert_eq!(removed, 1);
    assert!(!out.contains(r#"alt="test.jpg""#));
}

#[test]
fn html_cleanup_preserves_descriptive_alt_with_extension_and_protects_form_code_tags() {
    let html = concat!(
        r#"<img src="a.jpg" alt="Screenshot of example.jpg"/>"#,
        r#"<img src="b.jpg" alt="IMG_001.jpg"/>"#,
    );
    let (cleaned, removed) = clean_img_alt(html, false);
    assert_eq!(removed, 1, "{cleaned}");
    assert!(
        cleaned.contains(r#"alt="Screenshot of example.jpg""#),
        "{cleaned}"
    );
    assert!(!cleaned.contains(r#"alt="IMG_001.jpg""#), "{cleaned}");

    let settings = Settings {
        repair: false,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let input = concat!(
        "<textarea>a  \u{00AD}b</textarea>",
        "<kbd>a  b</kbd>",
        "<samp>a\u{200B}b</samp>",
        "<var>a  b</var>",
        "<xmp>a  \u{00AD}b</xmp>",
        "<p>outside  \u{200B}text</p>",
    );
    let (out, _) = transform_html(input, settings);
    assert!(out.contains("<textarea>a  \u{00AD}b</textarea>"), "{out}");
    assert!(out.contains("<kbd>a  b</kbd>"), "{out}");
    assert!(out.contains("<samp>a\u{200B}b</samp>"), "{out}");
    assert!(out.contains("<var>a  b</var>"), "{out}");
    assert!(out.contains("<xmp>a  \u{00AD}b</xmp>"), "{out}");
    assert!(out.contains("<p>outside text</p>"), "{out}");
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
fn r11_protected_stack_and_pi_skipping() {
    let settings = Settings {
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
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
fn aud19_empty_unquoted_alt_and_entity_identifier_boundaries() {
    // Malformed empty unquoted `alt=` before another attribute must only drop `alt=`, keeping `src` and `width`.
    let (stripped, removed) = strip_img_alt(r#"<img alt= src="a.jpg" width="10"/>"#);
    assert_eq!(removed, 1, "{stripped}");
    assert_eq!(stripped, r#"<img src="a.jpg" width="10"/>"#);

    let (cleaned, cleaned_count) = clean_img_alt(r#"<img alt= src="a.jpg" class="pic"/>"#, false);
    assert_eq!(cleaned_count, 1, "{cleaned}");
    assert_eq!(cleaned, r#"<img src="a.jpg" class="pic"/>"#);

    // Case-insensitive entity repair preserves `&amp_foo` underscore identifiers and skips valid uppercase `&AMP`.
    let settings = Settings {
        repair: true,
        clean: false,
        ..Default::default()
    };
    let (repaired, counts) = transform_html("<p>A &AMP B &amp_foo C</p>", settings);
    assert_eq!(repaired, "<p>A &amp; B &amp_foo C</p>");
    assert_eq!(counts.get("HTML: missing entity semicolon"), Some(&1));
}

#[test]
fn rev04_textarea_and_xmp_skip_raw_text_with_tags_and_bare_lt() {
    let settings = Settings {
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        ..Default::default()
    };
    let html = concat!(
        "<pre><textarea><section>a  \u{00AD}b</section></textarea>still  \u{200B}protected</pre>",
        "<xmp><section>c  d</section> 1 < 2</xmp>",
        "<p>after\u{200B}  text</p>",
    );
    let (out, _) = transform_html(html, settings);
    assert!(
        out.contains(
            "<textarea><section>a  \u{00AD}b</section></textarea>still  \u{200B}protected"
        ),
        "{out}"
    );
    assert!(
        out.contains("<xmp><section>c  d</section> 1 < 2</xmp>"),
        "{out}"
    );
    assert!(out.contains("<p>after text</p>"), "{out}");
}
