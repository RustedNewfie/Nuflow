mod common;

use common::tiny_png;
use nuflow_epub_optimizer::{
    is_os_artifact, optimize, reconcile_manifest, relative, remove_opf_items, remove_os_artifacts,
    resolve, rewrite, types::OutputFormat,
};
use std::collections::{HashMap, HashSet};

#[test]
fn unicode_and_percent_encoded_paths() {
    assert_eq!(
        resolve(
            "OPS/text/a.xhtml",
            "../images/Za%C5%BC%C3%B3%C5%82%C4%87.jpg"
        ),
        Some("OPS/images/Zażółć.jpg".into())
    );
}

#[test]
fn polish_filenames_and_directories_resolution_and_roundtrip() {
    let dir_and_file = "OEBPS/Obrazy żółć/okładka_ąćęłńóśźż_ĄĆĘŁŃÓŚŹŻ.png";
    let rel = relative("OEBPS/Rozdziały ąż/tekst.xhtml", dir_and_file);
    assert_eq!(
        resolve("OEBPS/Rozdziały ąż/tekst.xhtml", &rel),
        Some(dir_and_file.into())
    );
    assert_eq!(
        resolve(
            "OEBPS/Rozdziały ąż/tekst.xhtml",
            "../Obrazy żółć/okładka_ąćęłńóśźż_ĄĆĘŁŃÓŚŹŻ.png"
        ),
        Some(dir_and_file.into())
    );

    for (base, raw_rel, target) in [
        (
            "OEBPS/Глава 1/текст.xhtml",
            "../Картинки/обложка.png",
            "OEBPS/Картинки/обложка.png",
        ),
        (
            "OEBPS/章/本文.xhtml",
            "../画像/表紙_日本語.png",
            "OEBPS/画像/表紙_日本語.png",
        ),
        ("OEBPS/فصل/نص.xhtml", "../صور/غلاف.png", "OEBPS/صور/غلاف.png"),
        (
            "OEBPS/Κεφάλαιο/κείμενο.xhtml",
            "../Εικόνες/εξώφυλλο.png",
            "OEBPS/Εικόνες/εξώφυλλο.png",
        ),
    ] {
        let rel_uri = relative(base, target);
        assert_eq!(resolve(base, &rel_uri), Some(target.into()));
        assert_eq!(resolve(base, raw_rel), Some(target.into()));
    }
}

#[test]
fn relative_and_fragments() {
    let m = HashMap::from([("OPS/images/a.jpg".into(), "OPS/pictures/b.webp".into())]);
    assert_eq!(
        rewrite(
            "OPS/text/ch.xhtml",
            r#"<img src="../images/a.jpg#frag"/>"#,
            &m
        ),
        r#"<img src="../pictures/b.webp#frag"/>"#
    );
}

#[test]
fn identical_basename_different_directories() {
    let m = HashMap::from([("OPS/images/a.jpg".into(), "OPS/images/a.webp".into())]);
    assert_eq!(
        rewrite(
            "OPS/ch.xhtml",
            r#"<img src="images/a.jpg"/><img src="other/a.jpg"/>"#,
            &m
        ),
        r#"<img src="images/a.webp"/><img src="other/a.jpg"/>"#
    );
}

#[test]
fn css_url() {
    let m = HashMap::from([("OPS/images/a.jpg".into(), "OPS/images/a.webp".into())]);
    assert_eq!(
        rewrite(
            "OPS/styles/main.css",
            "x{background:url('../images/a.jpg')}",
            &m
        ),
        "x{background:url('../images/a.webp')}"
    );
}

#[test]
fn duplicate_rewrites_and_removes_exact_manifest_item_and_all_refs() {
    let mut e = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="i1" href="images/a.webp" media-type="image/webp"/><item id="i2" href="other/b.webp" media-type="image/webp"/></manifest></package>"#.to_vec(),
            false,
        ),
        (
            "OPS/ch.xhtml".into(),
            br#"<img src="other/b.webp"/>"#.to_vec(),
            false,
        ),
        (
            "OPS/styles/book.css".into(),
            br#".bg { background: url('../other/b.webp'); }"#.to_vec(),
            false,
        ),
        ("OPS/images/a.webp".into(), vec![1, 2], false),
        ("OPS/other/b.webp".into(), vec![1, 2], false),
    ];
    let (d, u) = optimize(&mut e, OutputFormat::Webp, true, false).unwrap();
    assert_eq!((d, u), (1, 0));
    assert!(e.iter().any(|x| x.0 == "OPS/images/a.webp"));
    assert!(!e.iter().any(|x| x.0 == "OPS/other/b.webp"));
    let ch = String::from_utf8_lossy(&e[1].1);
    assert!(ch.contains("images/a.webp"));
    assert!(!ch.contains("other/b.webp"));
    let css = String::from_utf8_lossy(&e[2].1);
    assert!(css.contains("../images/a.webp"));
    assert!(!css.contains("other/b.webp"));
    let opf = String::from_utf8_lossy(&e[0].1);
    assert!(!opf.contains("other/b.webp"));
}

#[test]
fn unused_preserves_epub3_cover_epub2_meta_cover_and_guide_cover() {
    let mut e = vec![
        (
            "OPS/package.opf".into(),
            br#"<package>
  <metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><meta name="cover" content="legacy_cov"/></metadata>
  <manifest>
    <item id="u1" href="images/used.webp"/>
    <item id="u2" href="images/unused.webp"/>
    <item id="cov" href="images/front.webp" properties="cover-image"/>
    <item id="legacy_cov" href="images/title_art.webp"/>
    <item id="guide_cov" href="images/jacket.webp"/>
  </manifest>
  <guide><reference type="cover" href="images/jacket.webp"/></guide>
</package>"#
                .to_vec(),
            false,
        ),
        (
            "OPS/ch.xhtml".into(),
            br#"<img src="images/used.webp"/>"#.to_vec(),
            false,
        ),
        ("OPS/images/used.webp".into(), vec![1], false),
        ("OPS/images/unused.webp".into(), vec![2], false),
        ("OPS/images/front.webp".into(), vec![3], false),
        ("OPS/images/title_art.webp".into(), vec![4], false),
        ("OPS/images/jacket.webp".into(), vec![5], false),
    ];
    let (_, u) = optimize(&mut e, OutputFormat::Webp, false, true).unwrap();
    assert_eq!(u, 1);
    assert!(!e.iter().any(|x| x.0 == "OPS/images/unused.webp"));
    assert!(e.iter().any(|x| x.0 == "OPS/images/used.webp"));
    assert!(e.iter().any(|x| x.0 == "OPS/images/front.webp"));
    assert!(e.iter().any(|x| x.0 == "OPS/images/title_art.webp"));
    assert!(e.iter().any(|x| x.0 == "OPS/images/jacket.webp"));
}

#[test]
fn missing_and_duplicate_webp_manifest_items() {
    let mut e = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="a" href="images/a.webp" media-type="image/jpeg"/><item id="b" href="images/a.webp" media-type="image/webp"/></manifest></package>"#.to_vec(),
            false,
        ),
        ("OPS/images/a.webp".into(), vec![1], false),
        ("OPS/images/b.webp".into(), vec![2], false),
    ];
    reconcile_manifest(&mut e, OutputFormat::Webp).unwrap();
    let text = String::from_utf8(e[0].1.clone()).unwrap();
    assert_eq!(text.matches("href=\"images/a.webp\"").count(), 1);
    assert!(text.contains("href=\"images/b.webp\""));
    assert!(text.contains("media-type=\"image/webp\""));
    assert!(!text.contains("image/jpeg"));
}

#[test]
fn reconcile_manifest_jpeg_and_png_mime_types_and_polish_paths() {
    for (fmt, ext, mime) in [
        (OutputFormat::Jpeg, "jpg", "image/jpeg"),
        (OutputFormat::Png, "png", "image/png"),
    ] {
        let mut e = vec![
            (
                "OPS/package.opf".into(),
                format!(
                    r#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="a" href="Obrazy/ok%C5%82adka.{ext}" media-type="image/gif"/><item id="dup" href="Obrazy/ok%C5%82adka.{ext}" media-type="{mime}"/><item id="stale" href="Obrazy/deleted.{ext}" media-type="{mime}"/></manifest></package>"#
                )
                .into_bytes(),
                false,
            ),
            (format!("OPS/Obrazy/okładka.{ext}"), vec![1, 2], false),
            (format!("OPS/Obrazy/żółć.{ext}"), vec![3, 4], false),
        ];
        reconcile_manifest(&mut e, fmt).unwrap();
        let text = String::from_utf8(e[0].1.clone()).unwrap();
        assert_eq!(
            text.matches("ok%C5%82adka").count(),
            1,
            "duplicate OPF item should be removed"
        );
        assert!(
            !text.contains("deleted"),
            "missing disk image item should be removed"
        );
        assert!(text.contains("%C5%BC%C3%B3%C5%82%C4%87"));
        assert!(text.contains(&format!("media-type=\"{mime}\"")));
        assert!(!text.contains("image/gif"));
    }
}

#[test]
fn rewrites_and_protects_unquoted_css_url_import_srcset_and_svg_xlink() {
    let map = HashMap::from([
        ("OPS/images/bg.png".into(), "OPS/images/bg.webp".into()),
        ("OPS/images/hero.png".into(), "OPS/images/hero.webp".into()),
        ("OPS/styles/base.css".into(), "OPS/styles/theme.css".into()),
    ]);

    let css_out = rewrite(
        "OPS/styles/main.css",
        "@import '../styles/base.css'; .card { background: url(../images/bg.png); }",
        &map,
    );
    assert_eq!(
        css_out,
        "@import 'theme.css'; .card { background: url(../images/bg.webp); }"
    );

    let xhtml_out = rewrite(
        "OPS/text/ch1.xhtml",
        r#"<img srcset="../images/hero.png 1x, ../images/hero.png 2x"/><svg><image xlink:href="../images/bg.png"/></svg>"#,
        &map,
    );
    assert_eq!(
        xhtml_out,
        r#"<img srcset="../images/hero.webp 1x, ../images/hero.webp 2x"/><svg><image xlink:href="../images/bg.webp"/></svg>"#
    );

    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="text/ch1.xhtml" media-type="application/xhtml+xml"/><item id="s1" href="styles/main.css" media-type="text/css"/><item id="i1" href="images/bg.webp" media-type="image/webp"/><item id="i2" href="images/dead.webp" media-type="image/webp"/></manifest></package>"#.to_vec(),
            false,
        ),
        (
            "OPS/styles/main.css".into(),
            br#".card { background: url(../images/bg.webp); }"#.to_vec(),
            false,
        ),
        (
            "OPS/text/ch1.xhtml".into(),
            br#"<html><body><p>Hi</p></body></html>"#.to_vec(),
            false,
        ),
        ("OPS/images/bg.webp".into(), vec![1, 2], false),
        ("OPS/images/dead.webp".into(), vec![3, 4], false),
    ];
    let (_, unused) = optimize(&mut entries, OutputFormat::Webp, false, true).unwrap();
    assert_eq!(unused, 1);
    assert!(entries.iter().any(|e| e.0 == "OPS/images/bg.webp"));
    assert!(!entries.iter().any(|e| e.0 == "OPS/images/dead.webp"));
}

#[test]
fn reconcile_manifest_keeps_cover_referenced_duplicate_id() {
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><meta name="cover" content="cov_2"/></metadata><manifest><item id="cov_1" href="images/cover.webp" media-type="image/jpeg"/><item id="cov_2" href="images/cover.webp" media-type="image/jpeg"/></manifest></package>"#.to_vec(),
            false,
        ),
        ("OPS/images/cover.webp".into(), vec![7, 8], false),
    ];
    reconcile_manifest(&mut entries, OutputFormat::Webp).unwrap();
    let opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(!opf.contains("id=\"cov_1\""));
    assert!(opf.contains("id=\"cov_2\""));
    assert!(opf.contains("media-type=\"image/webp\""));
}

#[test]
fn resolve_rejects_external_escaping_and_malformed_uris() {
    for bad in [
        "",
        "https://example.com/a.png",
        "mailto:test@example.com",
        "data:image/png;base64,AAA",
        "//cdn.example.com/a.png",
        "/root/a.png",
        "#section1",
        "images\\a.png",
        "../../../outside.png",
        "images/broken%2",
        "images/bad%ZZ.png",
        "../..",
    ] {
        assert_eq!(resolve("OPS/text/ch1.xhtml", bad), None, "uri={bad}");
    }
    // Traversal escaping root from 1-level deep and 0-level (root) base paths
    assert_eq!(resolve("OPS/ch1.xhtml", "../../outside.png"), None);
    assert_eq!(resolve("ch1.xhtml", "../outside.png"), None);
    assert_eq!(resolve("ch1.xhtml", ".."), None);

    // Traversal ascending exactly to archive root is allowed when targeting root files
    assert_eq!(
        resolve("OPS/text/ch1.xhtml", "../../outside.png"),
        Some("outside.png".into())
    );
    assert_eq!(
        resolve("OPS/text/ch1.xhtml", "../img/pic.png?size=2#top"),
        Some("OPS/img/pic.png".into())
    );
}

#[test]
fn rewrite_preserves_query_plus_fragment_and_additional_attribute_types() {
    let map = HashMap::from([
        ("OPS/images/a.jpg".into(), "OPS/images/a.webp".into()),
        ("OPS/styles/base.css".into(), "OPS/styles/new.css".into()),
        ("OPS/art/fig.png".into(), "OPS/art/fig.webp".into()),
    ]);

    let css = rewrite(
        "OPS/styles/main.css",
        "@import \"base.css\"; .hero { background: url(\"../images/a.jpg?v=2#crop\"); }",
        &map,
    );
    assert_eq!(
        css,
        "@import \"new.css\"; .hero { background: url(\"../images/a.webp?v=2#crop\"); }"
    );

    let xhtml = rewrite(
        "OPS/text/ch1.xhtml",
        r#"<video poster="../images/a.jpg?t=1#f"/><object data="../art/fig.png"/><svg><image href="../art/fig.png"/></svg>"#,
        &map,
    );
    assert_eq!(
        xhtml,
        r#"<video poster="../images/a.webp?t=1#f"/><object data="../art/fig.webp"/><svg><image href="../art/fig.webp"/></svg>"#
    );
}

#[test]
fn optimize_fails_closed_on_scripts_unresolved_cover_and_protects_nav_and_undeclared() {
    // 1. Dynamic .js entry sets uncertain = true -> keeps both duplicates and unused images
    let mut with_script = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch.xhtml"/><item id="i1" href="img/a.webp"/><item id="i2" href="img/b.webp"/><item id="u1" href="img/unused.webp"/></manifest></package>"#.to_vec(),
            false,
        ),
        ("OPS/ch.xhtml".into(), br#"<html><img src="img/a.webp"/></html>"#.to_vec(), false),
        ("OPS/app.js".into(), b"console.log('img/unused.webp');".to_vec(), false),
        ("OPS/img/a.webp".into(), vec![1, 2], false),
        ("OPS/img/b.webp".into(), vec![1, 2], false),
        ("OPS/img/unused.webp".into(), vec![9, 9], false),
    ];
    assert_eq!(
        optimize(&mut with_script, OutputFormat::Webp, true, true).unwrap(),
        (0, 0)
    );
    assert!(with_script.iter().any(|e| e.0 == "OPS/img/b.webp"));
    assert!(with_script.iter().any(|e| e.0 == "OPS/img/unused.webp"));

    // 2. Unresolved EPUB2 <meta name="cover" content="missing"/> fails closed
    let mut bad_cover_meta = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><meta name="cover" content="missing"/></metadata><manifest><item id="u1" href="img/orphan.webp"/></manifest></package>"#.to_vec(),
            false,
        ),
        ("OPS/img/orphan.webp".into(), vec![3, 4], false),
    ];
    assert_eq!(
        optimize(&mut bad_cover_meta, OutputFormat::Webp, false, true).unwrap(),
        (0, 0)
    );
    assert!(bad_cover_meta.iter().any(|e| e.0 == "OPS/img/orphan.webp"));

    // 3. `nav` item, `cover`-named asset, and undeclared file are never pruned; genuine declared orphan IS pruned
    let mut protected_book = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest>
  <item id="nav" href="images/nav_icon.webp" properties="nav"/>
  <item id="cov_name" href="images/my_cover_alt.webp"/>
  <item id="dead" href="images/orphan.webp"/>
</manifest></package>"#
                .to_vec(),
            false,
        ),
        (
            "OPS/ch.xhtml".into(),
            br#"<html><p>Text</p></html>"#.to_vec(),
            false,
        ),
        ("OPS/images/nav_icon.webp".into(), vec![1], false),
        ("OPS/images/my_cover_alt.webp".into(), vec![2], false),
        ("OPS/images/undeclared.webp".into(), vec![3], false),
        ("OPS/images/orphan.webp".into(), vec![4], false),
    ];
    assert_eq!(
        optimize(&mut protected_book, OutputFormat::Webp, false, true).unwrap(),
        (0, 1)
    );
    assert!(protected_book
        .iter()
        .any(|e| e.0 == "OPS/images/nav_icon.webp"));
    assert!(protected_book
        .iter()
        .any(|e| e.0 == "OPS/images/my_cover_alt.webp"));
    assert!(protected_book
        .iter()
        .any(|e| e.0 == "OPS/images/undeclared.webp"));
    assert!(!protected_book
        .iter()
        .any(|e| e.0 == "OPS/images/orphan.webp"));
}

#[test]
fn reconcile_manifest_multi_rendition_toc_preference_and_id_collision_avoidance() {
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="img_added_0" href="images/existing.webp" media-type="image/webp"></item><item id="ncx_1" href="images/toc.webp" media-type="image/png"/><item id="ncx_2" href="images/toc.webp" media-type="image/png"/></manifest><spine toc="ncx_2"/></package>"#.to_vec(),
            false,
        ),
        (
            "OPS/alt.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="a_cov" href="images/existing.webp" media-type="image/webp"/></manifest><spine/></package>"#.to_vec(),
            false,
        ),
        ("OPS/images/existing.webp".into(), vec![1], false),
        ("OPS/images/toc.webp".into(), vec![2], false),
        ("OPS/images/extra.webp".into(), vec![3], false),
    ];

    reconcile_manifest(&mut entries, OutputFormat::Webp).unwrap();

    let first_opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(!first_opf.contains("id=\"ncx_1\""));
    assert!(first_opf.contains("id=\"ncx_2\""));
    assert!(first_opf.contains("id=\"img_added_1\" href=\"images/extra.webp\""));
    assert!(first_opf.contains("media-type=\"image/webp\"></item>"));

    let second_opf = String::from_utf8(entries[1].1.clone()).unwrap();
    assert!(!second_opf.contains("images/extra.webp"));
}

#[test]
fn is_os_artifact_matches_macos_and_windows_junk_case_insensitively() {
    for junk in [
        "__MACOSX/",
        "__macosx/OEBPS/._cover.png",
        "OEBPS/__MACOSX/ch1.xhtml",
        ".DS_Store",
        "OEBPS/.ds_store",
        "OEBPS/images/._cover.png",
        "._chapter1.xhtml",
        "Thumbs.db",
        "OEBPS/images/THUMBS.DB",
        "desktop.ini",
        "OEBPS/Desktop.INI",
        "OEBPS\\__MACOSX\\meta",
    ] {
        assert!(is_os_artifact(junk), "expected junk: {junk}");
    }

    for keep in [
        "mimetype",
        "META-INF/container.xml",
        "OEBPS/package.opf",
        "OEBPS/images/cover.png",
        "OEBPS/images/._",
        "OEBPS/text/thumbs.html",
        "OEBPS/text/desktop.xhtml",
        "OEBPS/text/._notes_not_really", // wait: starts with ._ and len > 2 so this IS AppleDouble
    ] {
        if keep.ends_with("._notes_not_really") {
            assert!(is_os_artifact(keep));
        } else {
            assert!(!is_os_artifact(keep), "expected keep: {keep}");
        }
    }
}

#[test]
fn remove_os_artifacts_scrubs_entries_and_stray_opf_manifest_items() {
    let mut entries = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="junk1" href="images/._cover.png" media-type="image/png"/><item id="junk2" href="../__MACOSX/ch1.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#.to_vec(),
            false,
        ),
        ("OEBPS/ch1.xhtml".into(), br#"<html><p>Ok</p></html>"#.to_vec(), false),
        ("__MACOSX/".into(), vec![], true),
        ("__MACOSX/ch1.xhtml".into(), b"appledouble".to_vec(), false),
        ("OEBPS/.DS_Store".into(), b"dsstore".to_vec(), false),
        ("OEBPS/images/._cover.png".into(), b"not a real png".to_vec(), false),
        ("OEBPS/images/Thumbs.db".into(), b"thumbs".to_vec(), false),
        ("OEBPS/desktop.ini".into(), b"desktop".to_vec(), false),
    ];

    let removed = remove_os_artifacts(&mut entries).unwrap();
    assert_eq!(removed, 6);
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().any(|e| e.0 == "OEBPS/package.opf"));
    assert!(entries.iter().any(|e| e.0 == "OEBPS/ch1.xhtml"));

    let opf = String::from_utf8_lossy(&entries[0].1);
    assert!(opf.contains("id=\"c1\""));
    assert!(!opf.contains("junk1"));
    assert!(!opf.contains("junk2"));
}

#[test]
fn is_os_artifact_handles_windows_backslash_and_avoids_false_positives() {
    for junk in [
        "OEBPS\\Thumbs.db",
        "OEBPS\\images\\DESKTOP.INI",
        "__MACOSX\\OEBPS\\._cover.png",
        "OEBPS\\._chapter.xhtml",
    ] {
        assert!(is_os_artifact(junk), "expected junk: {junk}");
    }
    for keep in [
        "OEBPS/images/my_thumbs.db.png",
        "OEBPS/text/desktop.ini.xhtml",
        "OEBPS/text/ds_store_notes.xhtml",
        "OEBPS/._",
        "/",
        "\\",
        "",
    ] {
        assert!(!is_os_artifact(keep), "expected keep: {keep}");
    }
}

#[test]
fn resources_handles_uppercase_opf_and_skips_xml_comments() {
    let map = HashMap::from([("OEBPS/img/a.png".into(), "OEBPS/img/a.webp".into())]);
    let rewritten = rewrite(
        "OEBPS/ch1.xhtml",
        r#"<!-- <img src="img/a.png"/> --><img src="img/a.png"/>"#,
        &map,
    );
    assert_eq!(
        rewritten,
        r#"<!-- <img src="img/a.png"/> --><img src="img/a.webp"/>"#
    );

    let mut entries = vec![
        (
            "OEBPS/CONTENT.OPF".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language><!-- <meta name="cover" content="missing_cov"/> --></metadata><manifest><!-- <item id="old" href="img/dead.webp" media-type="image/webp"/> --><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="i_live" href="img/live.webp" media-type="image/webp"/><item id="i_dead" href="img/dead.webp" media-type="image/webp"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><body><!-- <img src="img/dead.webp"/> --><img src="img/live.webp"/></body></html>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/img/live.webp".into(), vec![1, 2], false),
        ("OEBPS/img/dead.webp".into(), vec![3, 4], false),
    ];

    let (dups, unused) = optimize(&mut entries, OutputFormat::Webp, true, true).unwrap();
    assert_eq!((dups, unused), (0, 1));
    assert!(entries.iter().any(|e| e.0 == "OEBPS/img/live.webp"));
    assert!(!entries.iter().any(|e| e.0 == "OEBPS/img/dead.webp"));

    let opf = String::from_utf8_lossy(&entries[0].1);
    assert!(
        opf.contains(r#"<!-- <item id="old" href="img/dead.webp" media-type="image/webp"/> -->"#)
    );
    assert!(!opf.contains(r#"id="i_dead""#));

    reconcile_manifest(&mut entries, OutputFormat::Webp).unwrap();
    let opf_after = String::from_utf8_lossy(&entries[0].1);
    assert!(opf_after
        .contains(r#"<!-- <item id="old" href="img/dead.webp" media-type="image/webp"/> -->"#));
    assert!(opf_after.contains(r#"id="i_live""#));
}

#[test]
fn reconcile_manifest_drops_image_item_colliding_with_later_non_image_id() {
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="dup" href="images/pic.webp" media-type="image/jpeg"/><item id="dup" href="text/ch1.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OPS/images/pic.webp".into(), vec![1, 2, 3], false),
        (
            "OPS/text/ch1.xhtml".into(),
            br#"<html><body><p>Hi</p></body></html>"#.to_vec(),
            false,
        ),
    ];

    reconcile_manifest(&mut entries, OutputFormat::Webp).unwrap();
    let opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(opf
        .contains(r#"<item id="dup" href="text/ch1.xhtml" media-type="application/xhtml+xml"/>"#));
    assert!(!opf.contains(r#"id="dup" href="images/pic.webp""#));
    assert!(
        opf.contains(r#"<item id="img_added_0" href="images/pic.webp" media-type="image/webp"/>"#)
    );
}

#[test]
fn opf_entity_decoding_and_manifest_close_tag_variants() {
    let mut entries = vec![
        (
            "OEBPS/content.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="amp" href="img/a&amp;b.webp" media-type="image/webp" properties="cover-image"/><item id="num" href="img/x&#38;y.webp" media-type="image/webp"/><!-- </manifest> --></manifest ></package>"#
                .to_vec(),
            false,
        ),
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><body><img src="img/a&amp;b.webp"/><img src="img/x&#38;y.webp"/></body></html>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/img/a&b.webp".into(), vec![1, 2, 3, 4], false),
        ("OEBPS/img/x&y.webp".into(), vec![5, 6, 7, 8], false),
        ("OEBPS/img/new.webp".into(), vec![9, 10, 11, 12], false),
    ];

    // reconcile_manifest inserts before the real </manifest >, ignoring the commented close tag
    reconcile_manifest(&mut entries, OutputFormat::Webp).unwrap();
    let opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(opf.contains(r#"<!-- </manifest> -->"#));
    let added_pos = opf.find(r#"href="img/new.webp""#).unwrap();
    let close_pos = opf.find("</manifest >").unwrap();
    assert!(added_pos < close_pos);
    assert!(added_pos > opf.find("<!-- </manifest> -->").unwrap());

    // Entity-encoded item href is decoded properly by remove_opf_items
    let removed = HashSet::from(["OEBPS/img/x&y.webp".to_string()]);
    remove_opf_items(&mut entries, &removed).unwrap();
    let opf_after = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(!opf_after.contains(r#"id="num""#));
    assert!(opf_after.contains(r#"id="amp""#));

    // Namespace-prefixed closing tag </opf:manifest> also works
    let mut pref_entries = vec![
        (
            "OEBPS/content.opf".into(),
            br#"<opf:package><opf:manifest><opf:item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></opf:manifest></opf:package>"#
                .to_vec(),
            false,
        ),
        ("OEBPS/img/p.webp".into(), vec![42, 43], false),
    ];
    reconcile_manifest(&mut pref_entries, OutputFormat::Webp).unwrap();
    let pref_opf = String::from_utf8(pref_entries[0].1.clone()).unwrap();
    assert!(pref_opf.contains(r#"href="img/p.webp""#));
    assert!(
        pref_opf.find(r#"href="img/p.webp""#).unwrap() < pref_opf.find("</opf:manifest>").unwrap()
    );
}

#[test]
fn optimize_dedup_handles_multiple_identical_and_distinct_images() {
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="i1" href="img/a.webp" media-type="image/webp"/><item id="i2" href="img/b.webp" media-type="image/webp"/><item id="i3" href="img/c.webp" media-type="image/webp"/><item id="i4" href="img/d.webp" media-type="image/webp"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        (
            "OPS/ch1.xhtml".into(),
            br#"<html><body><img src="img/a.webp"/><img src="img/b.webp"/><img src="img/c.webp"/><img src="img/d.webp"/></body></html>"#
                .to_vec(),
            false,
        ),
        ("OPS/img/a.webp".into(), vec![10, 20, 30, 40], false),
        ("OPS/img/b.webp".into(), vec![10, 20, 30, 40], false),
        // Same length as a/b, different content
        ("OPS/img/c.webp".into(), vec![10, 20, 30, 99], false),
        ("OPS/img/d.webp".into(), vec![10, 20, 30, 40], false),
    ];

    let (dups, unused) = optimize(&mut entries, OutputFormat::Webp, true, false).unwrap();
    assert_eq!((dups, unused), (2, 0));
    assert!(entries.iter().any(|e| e.0 == "OPS/img/a.webp"));
    assert!(entries.iter().any(|e| e.0 == "OPS/img/c.webp"));
    assert!(!entries.iter().any(|e| e.0 == "OPS/img/b.webp"));
    assert!(!entries.iter().any(|e| e.0 == "OPS/img/d.webp"));
    let ch = String::from_utf8(entries[1].1.clone()).unwrap();
    assert!(!ch.contains("img/b.webp"));
    assert!(!ch.contains("img/d.webp"));
    assert!(ch.contains("img/c.webp"));
}

#[test]
fn optimize_does_not_rewrite_refs_when_uncertain_or_protected_duplicate() {
    // 1. Dynamic .js entry -> neither file deletion nor reference rewrite may occur
    let mut with_js = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch.xhtml"/><item id="i1" href="img/a.webp"/><item id="i2" href="img/b.webp"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        (
            "OPS/ch.xhtml".into(),
            br#"<html><img src="img/b.webp"/></html>"#.to_vec(),
            false,
        ),
        ("OPS/app.js".into(), b"console.log(1);".to_vec(), false),
        ("OPS/img/a.webp".into(), vec![1, 2, 3], false),
        ("OPS/img/b.webp".into(), vec![1, 2, 3], false),
    ];
    assert_eq!(
        optimize(&mut with_js, OutputFormat::Webp, true, false).unwrap(),
        (0, 0)
    );
    assert!(with_js.iter().any(|e| e.0 == "OPS/img/b.webp"));
    assert!(String::from_utf8_lossy(&with_js[1].1).contains(r#"src="img/b.webp""#));

    // 2. Non-UTF-8 text file -> neither deletion nor reference rewrite in UTF-8 sibling
    let mut with_bad_utf8 = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch.xhtml"/><item id="c2" href="bad.xhtml"/><item id="i1" href="img/a.webp"/><item id="i2" href="img/b.webp"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        (
            "OPS/ch.xhtml".into(),
            br#"<html><img src="img/b.webp"/></html>"#.to_vec(),
            false,
        ),
        ("OPS/bad.xhtml".into(), vec![0xFF, 0xFE, 0x80], false),
        ("OPS/img/a.webp".into(), vec![1, 2, 3], false),
        ("OPS/img/b.webp".into(), vec![1, 2, 3], false),
    ];
    assert_eq!(
        optimize(&mut with_bad_utf8, OutputFormat::Webp, true, false).unwrap(),
        (0, 0)
    );
    assert!(with_bad_utf8.iter().any(|e| e.0 == "OPS/img/b.webp"));
    assert!(String::from_utf8_lossy(&with_bad_utf8[1].1).contains(r#"src="img/b.webp""#));

    // 3. Protected cover-image duplicate keeps its file and refs intact while unprotected z.webp dedups
    let mut with_protected = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch.xhtml"/><item id="i1" href="img/a.webp"/><item id="cov" href="img/cover.webp" properties="cover-image"/><item id="i3" href="img/z.webp"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        (
            "OPS/ch.xhtml".into(),
            br#"<html><img src="img/cover.webp"/><img src="img/z.webp"/></html>"#.to_vec(),
            false,
        ),
        ("OPS/img/a.webp".into(), vec![7, 8, 9], false),
        ("OPS/img/cover.webp".into(), vec![7, 8, 9], false),
        ("OPS/img/z.webp".into(), vec![7, 8, 9], false),
    ];
    assert_eq!(
        optimize(&mut with_protected, OutputFormat::Webp, true, false).unwrap(),
        (1, 0)
    );
    assert!(with_protected.iter().any(|e| e.0 == "OPS/img/a.webp"));
    assert!(with_protected.iter().any(|e| e.0 == "OPS/img/cover.webp"));
    assert!(!with_protected.iter().any(|e| e.0 == "OPS/img/z.webp"));
    let ch = String::from_utf8_lossy(&with_protected[1].1);
    assert!(ch.contains(r#"src="img/cover.webp""#));
    assert!(ch.contains(r#"src="img/a.webp""#));
    assert!(!ch.contains(r#"src="img/z.webp""#));
}

#[test]
fn attribute_regexes_ignore_hyphenated_prefixes_in_rewrite_and_reconcile() {
    let map = HashMap::from([("OPS/img/a.jpg".into(), "OPS/img/a.webp".into())]);
    let rewritten = rewrite(
        "OPS/ch.xhtml",
        r#"<div data-src="img/a.jpg" data-href="img/a.jpg"><img src="img/a.jpg"/><svg><image xlink:href="img/a.jpg"/></svg></div>"#,
        &map,
    );
    assert_eq!(
        rewritten,
        r#"<div data-src="img/a.jpg" data-href="img/a.jpg"><img src="img/a.webp"/><svg><image xlink:href="img/a.webp"/></svg></div>"#
    );

    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item data-id="dup" id="img1" data-media-type="text/plain" href="img/a.webp" media-type="image/jpeg"/><item id="dup" href="ch.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OPS/img/a.webp".into(), vec![1, 2], false),
        ("OPS/ch.xhtml".into(), br#"<html/>"#.to_vec(), false),
    ];
    reconcile_manifest(&mut entries, OutputFormat::Webp).unwrap();
    let opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(opf.contains(r#"id="img1""#));
    assert!(opf.contains(r#"data-id="dup""#));
    assert!(opf.contains(r#"data-media-type="text/plain""#));
    assert!(opf.contains(r#" media-type="image/webp""#));
    assert!(!opf.contains(r#"image/jpeg"#));
}

#[test]
fn remove_opf_items_handles_quoted_gt_and_rejects_non_utf8() {
    let mut entries = vec![(
        "OPS/package.opf".into(),
        br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="drop1" title="a > b" href="img/drop.webp" media-type="image/webp"/><item id="keep1" href="img/keep.webp" media-type="image/webp"/></manifest></package>"#
            .to_vec(),
        false,
    )];
    let removed = HashSet::from(["OPS/img/drop.webp".to_owned()]);
    nuflow_epub_optimizer::remove_opf_items(&mut entries, &removed).unwrap();
    let opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(!opf.contains("drop1"), "{opf}");
    assert!(opf.contains("keep1"), "{opf}");

    let mut bad_utf8 = vec![("OPS/package.opf".into(), vec![0xFF, 0xFE, 0x80], false)];
    assert!(nuflow_epub_optimizer::remove_opf_items(&mut bad_utf8, &removed).is_err());
}

#[test]
fn resources_round4_resolve_decoded_rewrite_css_comments_and_reconcile_quoted_gt() {
    // R4-04: reject percent-encoded NUL, backslash, scheme colon, and leading slash.
    for bad in [
        "img%00.png",
        "foo%5Cbar.png",
        "javascript%3Aalert(1)",
        "%2Fetc%2Fpasswd",
    ] {
        assert_eq!(
            resolve("OPS/ch1.xhtml", bad),
            None,
            "expected None for {bad}"
        );
    }

    // R4-06: rewrite() must skip CSS /* ... */ comments while updating active rules.
    let map = HashMap::from([("OPS/img/a.jpg".into(), "OPS/img/a.webp".into())]);
    let css = r#"/* background: url("img/a.jpg"); */ .hero { background: url('img/a.jpg'); } .str::before { content: "/* keep */"; }"#;
    let rewritten = rewrite("OPS/main.css", css, &map);
    assert!(
        rewritten.contains(r#"/* background: url("img/a.jpg"); */"#),
        "{rewritten}"
    );
    assert!(rewritten.contains("url('img/a.webp')"), "{rewritten}");
    assert!(
        rewritten.contains(r#"content: "/* keep */""#),
        "{rewritten}"
    );

    // R4-07: reconcile_manifest preserves quoted '>' in item attributes and matches entity-encoded cover IDs.
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><meta name="cover" content="a&amp;b"/></metadata><manifest><item id="dup" title="1 > 2" href="img/cover.webp" media-type="image/jpeg"/><item id="a&amp;b" title="x > y" href="img/cover.webp"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OPS/img/cover.webp".into(), vec![1, 2, 3], false),
    ];
    reconcile_manifest(&mut entries, OutputFormat::Webp).unwrap();
    let opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(!opf.contains(r#"id="dup""#), "{opf}");
    assert!(
        opf.contains(
            r#"<item id="a&amp;b" title="x > y" href="img/cover.webp" media-type="image/webp"/>"#
        ),
        "{opf}"
    );
}

#[test]
fn resources_round5_entities_css_strings_and_cover_meta() {
    // R5-04a: XML entity-encoded filename in XHTML attribute resolves and rewrites.
    let map = HashMap::from([("OPS/img/a&b.png".into(), "OPS/img/a&b.webp".into())]);
    let xhtml = r#"<img src="img/a&amp;b.png"/>"#;
    assert_eq!(
        rewrite("OPS/ch.xhtml", xhtml, &map),
        r#"<img src="img/a%26b.webp"/>"#
    );

    // R5-04b: CSS content: string containing url(...) must not be rewritten.
    let css_map = HashMap::from([("OPS/img/a.jpg".into(), "OPS/img/a.webp".into())]);
    let css =
        r#".note::before { content: "url('img/a.jpg')"; } .real { background: url('img/a.jpg'); }"#;
    let out = rewrite("OPS/style.css", css, &css_map);
    assert!(out.contains(r#"content: "url('img/a.jpg')""#), "{out}");
    assert!(out.contains("url('img/a.webp')"), "{out}");

    // R5-06: entity-encoded EPUB2 cover ID protects the cover image instead of triggering uncertain mode.
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><meta name="cover" content="cov&amp;1" data-note="x > y"/></metadata><manifest><item id="cov&amp;1" href="img/c.jpg" media-type="image/jpeg"/><item id="dup" href="img/d.jpg" media-type="image/jpeg"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OPS/img/c.jpg".into(), vec![9, 9, 9], false),
        ("OPS/img/d.jpg".into(), vec![9, 9, 9], false),
    ];
    let (dups, unused) = optimize(&mut entries, OutputFormat::Jpeg, true, false).unwrap();
    assert_eq!((dups, unused), (1, 0));
    assert!(entries.iter().any(|e| e.0 == "OPS/img/c.jpg"));
    assert!(!entries.iter().any(|e| e.0 == "OPS/img/d.jpg"));
}

#[test]
fn resources_round6_media_type_cdata_style_guide_and_css_entities() {
    // R6-04: media-type="text/plain" inside another attribute value must not be rewritten.
    let mut rec_entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="i1" data-note='media-type="text/plain"' href="img/a.webp" media-type="image/jpeg"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OPS/img/a.webp".into(), vec![1, 2], false),
    ];
    reconcile_manifest(&mut rec_entries, OutputFormat::Webp).unwrap();
    let opf = String::from_utf8(rec_entries[0].1.clone()).unwrap();
    assert!(
        opf.contains(r#"data-note='media-type="text/plain"'"#),
        "{opf}"
    );
    assert!(opf.contains(r#" media-type="image/webp""#), "{opf}");

    // R6-05 & R6-11: CDATA containing '<!--' before live <img> and <guide> with quoted '>'
    // must keep both live and guide-cover images intact while pruning dead.webp.
    let mut opt_entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch.xhtml"/><item id="i_live" href="img/live.webp"/><item id="i_cov" href="img/jacket.webp"/><item id="i_dead" href="img/dead.webp"/></manifest><guide><reference type="cover" title="a > b" href="img/jacket.webp"/></guide></package>"#
                .to_vec(),
            false,
        ),
        (
            "OPS/ch.xhtml".into(),
            br#"<html><body><![CDATA[ <!-- ]]><img src="img/live.webp"/></body></html>"#.to_vec(),
            false,
        ),
        ("OPS/img/live.webp".into(), vec![1, 2], false),
        ("OPS/img/jacket.webp".into(), vec![3, 4], false),
        ("OPS/img/dead.webp".into(), vec![5, 6], false),
    ];
    let (_, unused) = optimize(&mut opt_entries, OutputFormat::Webp, false, true).unwrap();
    assert_eq!(unused, 1);
    assert!(opt_entries.iter().any(|e| e.0 == "OPS/img/live.webp"));
    assert!(opt_entries.iter().any(|e| e.0 == "OPS/img/jacket.webp"));
    assert!(!opt_entries.iter().any(|e| e.0 == "OPS/img/dead.webp"));

    // R6-08b: inline <style> content string containing url(...) must not be rewritten.
    let map = HashMap::from([
        ("OPS/img/a.jpg".into(), "OPS/img/a.webp".into()),
        ("OPS/img/x&y.png".into(), "OPS/img/x&y.webp".into()),
    ]);
    let html_style = r#"<html><head><style>.x::before { content: "url('img/a.jpg')"; } .y { background: url('img/a.jpg'); }</style></head></html>"#;
    let html_out = rewrite("OPS/ch.xhtml", html_style, &map);
    assert!(
        html_out.contains(r#"content: "url('img/a.jpg')""#),
        "{html_out}"
    );
    assert!(html_out.contains("url('img/a.webp')"), "{html_out}");

    // R6-12: CSS url("img/x&amp;y.png") must not be XML-entity-decoded.
    let css_out = rewrite(
        "OPS/style.css",
        r#".z { background: url("img/x&amp;y.png"); }"#,
        &map,
    );
    assert_eq!(css_out, r#".z { background: url("img/x&amp;y.png"); }"#);
    assert_eq!(
        rewrite("OPS/ch.xhtml", r#"<img src="img/x&amp;y.png"/>"#, &map),
        r#"<img src="img/x%26y.webp"/>"#
    );
}

#[test]
fn resources_skip_script_bodies_text_nodes_and_rename_colliding_ids_in_place() {
    // RS-02 & RS-09: rewrite() must leave <script> bodies, plain text nodes, and
    // unrelated attributes containing url(...)/src=.../@import untouched while
    // updating real markup attributes and <style>/style="" CSS.
    let map = HashMap::from([
        ("OPS/img/a.jpg".into(), "OPS/img/a.webp".into()),
        ("OPS/styles/base.css".into(), "OPS/styles/new.css".into()),
    ]);
    let xhtml = concat!(
        r#"<html><head><style>.bg{background:url(img/a.jpg)}</style>"#,
        r#"<script>var s = '<img src="img/a.jpg"/>'; var u = "url(img/a.jpg)";</script>"#,
        r#"</head><body title='Example src="img/a.jpg" url(img/a.jpg)'>"#,
        r#"<p>Literal text: src="img/a.jpg" url(img/a.jpg) @import "styles/base.css";</p>"#,
        r#"<div style="background: url('img/a.jpg')"><img src="img/a.jpg"/></div>"#,
        r#"</body></html>"#,
    );
    let rewritten = rewrite("OPS/ch.xhtml", xhtml, &map);
    assert!(
        rewritten.contains(
            r#"<script>var s = '<img src="img/a.jpg"/>'; var u = "url(img/a.jpg)";</script>"#
        ),
        "{rewritten}"
    );
    assert!(
        rewritten.contains(r#"title='Example src="img/a.jpg" url(img/a.jpg)'"#),
        "{rewritten}"
    );
    assert!(
        rewritten.contains(
            r#"<p>Literal text: src="img/a.jpg" url(img/a.jpg) @import "styles/base.css";</p>"#
        ),
        "{rewritten}"
    );
    assert!(
        rewritten.contains("background:url(img/a.webp)"),
        "{rewritten}"
    );
    assert!(
        rewritten.contains(r#"style="background: url('img/a.webp')""#),
        "{rewritten}"
    );
    assert!(
        rewritten.contains(r#"<img src="img/a.webp"/>"#),
        "{rewritten}"
    );

    // RS-03: colliding non-image ID renames the image item's id in-place while
    // preserving properties="cover-image", avoiding future img_added_N IDs, and
    // keeping manifest order.
    let mut entries = vec![
        (
            "OPS/package.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="dup" href="images/cover.webp" media-type="image/jpeg" properties="cover-image"/><item id="img_added_0" href="images/fig.webp" media-type="image/webp"/><item id="dup" href="text/ch1.xhtml" media-type="application/xhtml+xml"/></manifest></package>"#
                .to_vec(),
            false,
        ),
        ("OPS/images/cover.webp".into(), vec![1, 2], false),
        ("OPS/images/fig.webp".into(), vec![3, 4], false),
        ("OPS/text/ch1.xhtml".into(), br#"<html/>"#.to_vec(), false),
    ];
    reconcile_manifest(&mut entries, OutputFormat::Webp).unwrap();
    let opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(
        opf.contains(r#"<item id="img_added_1" href="images/cover.webp" media-type="image/webp" properties="cover-image"/>"#),
        "{opf}"
    );
    assert!(
        opf.contains(r#"<item id="img_added_0" href="images/fig.webp" media-type="image/webp"/>"#),
        "{opf}"
    );
    assert!(
        opf.contains(
            r#"<item id="dup" href="text/ch1.xhtml" media-type="application/xhtml+xml"/>"#
        ),
        "{opf}"
    );
}

#[test]
fn resources_remove_opf_items_handles_non_self_closing_items_and_trailing_spans() {
    let mut entries = vec![(
        "OEBPS/content.opf".into(),
        br#"<package><manifest>
  <item id="i1" href="images/del.jpg" media-type="image/jpeg">
    <!-- optional fallback or bindings -->
  </item>
  <item id="i2" href="images/keep.jpg" media-type="image/jpeg"/>
</manifest></package>"#
            .to_vec(),
        false,
    )];
    let mut removed = HashSet::new();
    removed.insert("OEBPS/images/del.jpg".to_string());
    remove_opf_items(&mut entries, &removed).unwrap();
    let opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(!opf.contains("images/del.jpg"), "{opf}");
    assert!(!opf.contains("</item>"), "{opf}");
    assert!(opf.contains("images/keep.jpg"), "{opf}");
}

#[test]
fn resources_reconcile_manifest_non_self_closing_item_upsert_leaves_body_intact() {
    let mut entries = vec![
        (
            "OEBPS/content.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>I</dc:identifier><dc:language>en</dc:language></metadata><manifest>
  <item id="cover_img" href="images/cover.webp" media-type="image/jpeg">
    <meta name="test" content="val"/>
  </item>
</manifest></package>"#.to_vec(),
            false,
        ),
        ("OEBPS/images/cover.webp".into(), vec![1, 2, 3], false),
    ];
    reconcile_manifest(&mut entries, OutputFormat::Webp).unwrap();
    let opf = String::from_utf8(entries[0].1.clone()).unwrap();
    assert!(opf.contains(r#"media-type="image/webp""#), "{opf}");
    assert!(
        opf.contains(r#"<meta name="test" content="val"/>"#),
        "{opf}"
    );
    assert!(opf.contains(r#"</item>"#), "{opf}");
    assert!(!opf.contains("</item media-type="), "{opf}");
}

#[test]
fn resources_rewrite_markup_breaks_on_unclosed_tag_without_dos() {
    let map = HashMap::from([("OEBPS/a.jpg".into(), "OEBPS/a.webp".into())]);
    let mut text = String::from(r#"<p>Hello <img src="a.jpg"/> <div id="unclosed"#);
    for _ in 0..100 {
        text.push('<');
    }
    let res = rewrite("OEBPS/ch1.xhtml", &text, &map);
    assert!(res.contains("a.webp"), "{res}");
}

#[test]
fn rewrite_updates_imagesrcset_and_preserves_data_prefix() {
    let map = HashMap::from([
        ("OPS/img/a.jpg".into(), "OPS/img/a.webp".into()),
        ("OPS/img/b.png".into(), "OPS/img/b.webp".into()),
    ]);
    let xhtml = r#"<link rel="preload" as="image" data-imagesrcset="img/a.jpg 1x" imagesrcset="img/a.jpg 1x, img/b.png 2x"/>"#;
    assert_eq!(
        rewrite("OPS/ch1.xhtml", xhtml, &map),
        r#"<link rel="preload" as="image" data-imagesrcset="img/a.jpg 1x" imagesrcset="img/a.webp 1x, img/b.webp 2x"/>"#
    );
}

#[test]
fn reconcile_manifest_prefers_container_xml_primary_rootfile() {
    let mut entries = vec![
        (
            "META-INF/container.xml".into(),
            br#"<container version="1.0"><rootfiles><rootfile full-path="OPS/main.opf" media-type="application/oebps-package+xml"/><rootfile full-path="OPS/alt.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#
                .to_vec(),
            false,
        ),
        (
            "OPS/alt.opf".into(),
            br#"<package><metadata><dc:title>Alt</dc:title><dc:identifier>urn:alt</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="a1" href="images/existing.webp" media-type="image/webp"/></manifest><spine/></package>"#
                .to_vec(),
            false,
        ),
        (
            "OPS/main.opf".into(),
            br#"<package><metadata><dc:title>Main</dc:title><dc:identifier>urn:main</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="m1" href="images/existing.webp" media-type="image/webp"/></manifest><spine/></package>"#
                .to_vec(),
            false,
        ),
        ("OPS/images/existing.webp".into(), vec![1], false),
        ("OPS/images/extra.webp".into(), vec![2], false),
    ];

    reconcile_manifest(&mut entries, OutputFormat::Webp).unwrap();

    let alt_opf = String::from_utf8(entries[1].1.clone()).unwrap();
    let main_opf = String::from_utf8(entries[2].1.clone()).unwrap();
    assert!(!alt_opf.contains("images/extra.webp"), "{alt_opf}");
    assert!(main_opf.contains("images/extra.webp"), "{main_opf}");
}

#[test]
fn nf2_12_dedup_length_bucketing_still_finds_duplicates() {
    // Two identical PNGs (same length -> hashed) + one unique-length image
    // (skipped by bucketing) + OPF/chapter referencing them.
    let dup = tiny_png(10, 20, 30, 255);
    let mut entries: Vec<nuflow_epub_optimizer::types::Entry> = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="a" href="img/a.png" media-type="image/png"/><item id="b" href="img/b.png" media-type="image/png"/><item id="c" href="img/c.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#.to_vec(),
            false,
        ),
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><body><img src="img/a.png"/><img src="img/b.png"/><img src="img/c.png"/></body></html>"#.to_vec(),
            false,
        ),
        ("OEBPS/img/a.png".into(), dup.clone(), false),
        ("OEBPS/img/b.png".into(), dup, false),
        ("OEBPS/img/c.png".into(), tiny_png(1, 2, 3, 128), false),
    ];
    // Make c.png a different length so bucketing skips it.
    entries[4]
        .1
        .extend_from_slice(b"trailing-padding-to-change-length");
    let (duplicates, _unused) = optimize(&mut entries, OutputFormat::Png, true, false).unwrap();
    assert_eq!(duplicates, 1);
    assert!(entries.iter().any(|(n, _, _)| n == "OEBPS/img/c.png"));
}

#[test]
fn r03_inline_script_protects_unreferenced_image() {
    let opf: &[u8] = br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="im" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#;
    let mut entries = vec![
        ("OEBPS/package.opf".to_string(), opf.to_vec(), false),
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
fn aud12_aud15_aud16_scoped_opf_sections_self_closing_manifest_and_utf8_error() {
    use nuflow_epub_optimizer::errors::{error_code, ErrorCode};

    // AUD-15: <item> outside <manifest> and <meta> outside <metadata> must be ignored.
    let mut scoped = vec![
        (
            "OEBPS/package.opf".to_string(),
            concat!(
                r#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0">"#,
                r#"<metadata><item href="img/keep.png"/><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata>"#,
                r#"<manifest><meta name="cover" content="missing_outside_meta"/><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="k" href="img/keep.png" media-type="image/png"/><item id="d" href="img/dead.png" media-type="image/png"/></manifest>"#,
                r#"<spine><itemref idref="ch"/></spine>"#,
                r#"</package>"#,
            )
            .as_bytes()
            .to_vec(),
            false,
        ),
        (
            "OEBPS/ch.xhtml".to_string(),
            br#"<html><body><img src="img/keep.png"/></body></html>"#.to_vec(),
            false,
        ),
        ("OEBPS/img/keep.png".to_string(), tiny_png(1, 2, 3, 255), false),
        ("OEBPS/img/dead.png".to_string(), tiny_png(9, 8, 7, 255), false),
    ];
    let (_dups, unused) = optimize(&mut scoped, OutputFormat::Png, false, true).unwrap();
    assert_eq!(unused, 1);
    let out_opf = std::str::from_utf8(&scoped[0].1).unwrap();
    assert!(out_opf.contains(r#"<metadata><item href="img/keep.png"/>"#));
    assert!(out_opf.contains(r#"id="k""#));
    assert!(!out_opf.contains(r#"id="d""#));

    // remove_opf_items only drops matching items inside <manifest>, not outside elements.
    let mut rm_entries = vec![(
        "OEBPS/package.opf".to_string(),
        br#"<package><metadata><item id="stray" href="img/keep.png"/></metadata><manifest><item id="k" href="img/keep.png" media-type="image/png"/></manifest></package>"#.to_vec(),
        false,
    )];
    remove_opf_items(
        &mut rm_entries,
        &HashSet::from(["OEBPS/img/keep.png".into()]),
    )
    .unwrap();
    let rm_opf = std::str::from_utf8(&rm_entries[0].1).unwrap();
    assert!(rm_opf.contains(r#"id="stray""#), "{rm_opf}");
    assert!(!rm_opf.contains(r#"id="k""#), "{rm_opf}");

    // AUD-16: empty <manifest/> stays self-closing when nothing is added,
    // and <opf:manifest id="m"/> expands to open/close tags when adding items.
    let mut empty_manifest = vec![(
        "OEBPS/package.opf".to_string(),
        br#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest/></package>"#.to_vec(),
        false,
    )];
    reconcile_manifest(&mut empty_manifest, OutputFormat::Webp).unwrap();
    assert_eq!(
        std::str::from_utf8(&empty_manifest[0].1).unwrap(),
        r#"<package><metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata><manifest/></package>"#
    );

    let mut self_closing_add = vec![
        (
            "OEBPS/package.opf".to_string(),
            br#"<opf:package><opf:metadata><dc:title>T</dc:title></opf:metadata><opf:manifest id="m"/></opf:package>"#.to_vec(),
            false,
        ),
        ("OEBPS/img/added.webp".to_string(), vec![1, 2, 3], false),
    ];
    reconcile_manifest(&mut self_closing_add, OutputFormat::Webp).unwrap();
    let expanded_opf = std::str::from_utf8(&self_closing_add[0].1).unwrap();
    assert!(
        expanded_opf.contains(r#"<opf:manifest id="m">"#),
        "{expanded_opf}"
    );
    assert!(
        expanded_opf.contains(r#"href="img/added.webp""#),
        "{expanded_opf}"
    );
    assert!(expanded_opf.contains("</opf:manifest>"), "{expanded_opf}");

    // AUD-12: invalid UTF-8 OPF returns ErrorCode::UnsupportedEncoding.
    let mut bad_utf8_opf = vec![(
        "OEBPS/package.opf".to_string(),
        vec![0xFF, 0xFE, 0x80],
        false,
    )];
    let err = reconcile_manifest(&mut bad_utf8_opf, OutputFormat::Png).unwrap_err();
    assert_eq!(error_code(&err), Some(ErrorCode::UnsupportedEncoding));
}

#[test]
fn rev03_malformed_opf_manifest_fails_closed_retaining_unused_assets() {
    let malformed_opf = concat!(
        r#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0">"#,
        r#"<metadata><dc:title>T</dc:title><dc:identifier>id</dc:identifier><dc:language>en</dc:language></metadata>"#,
        r#"<manifest>"#,
        r#"<item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/>"#,
        r#"<![INVALID[bad]]>"#,
        r#"<item id="late" href="img/late.png" media-type="image/png"/>"#,
        r#"</manifest><spine><itemref idref="ch"/></spine></package>"#,
    );
    let mut entries = vec![
        (
            "OEBPS/package.opf".to_string(),
            malformed_opf.as_bytes().to_vec(),
            false,
        ),
        (
            "OEBPS/ch.xhtml".to_string(),
            br#"<html><body><p>no img tag</p></body></html>"#.to_vec(),
            false,
        ),
        (
            "OEBPS/img/keep.png".to_string(),
            tiny_png(1, 2, 3, 255),
            false,
        ),
        (
            "OEBPS/img/late.png".to_string(),
            tiny_png(4, 5, 6, 255),
            false,
        ),
    ];
    let (dups, unused) = optimize(&mut entries, OutputFormat::Png, true, true).unwrap();
    assert_eq!((dups, unused), (0, 0));
    assert!(entries.iter().any(|(n, _, _)| n == "OEBPS/img/keep.png"));
    assert!(entries.iter().any(|(n, _, _)| n == "OEBPS/img/late.png"));
}
