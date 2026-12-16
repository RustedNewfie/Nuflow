use nuflow_epub_optimizer::{
    html_cleanup::{strip_img_alt, transform_html},
    types::Settings,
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
        categories: [true; 5],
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
        categories: [true; 5],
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
        categories: [false, true, false, false, false],
        ..Default::default()
    };
    let (out, counts) = transform_html(input, settings);
    assert_eq!(out, "<p>softhyphen  ﬁle\u{200B}a\u{00A0}b&nbsp end</p>");
    assert_eq!(counts.len(), 1);
    assert_eq!(counts.get("U+00AD soft hyphen"), Some(&1));
}
