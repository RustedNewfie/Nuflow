//! Property-based tests (`proptest!`) for href resolution, Unicode collision
//! keys, and idempotent image alt cleanup (NF-12, R2-20).
use nuflow_epub_optimizer::{
    clean_img_alt, relative, resolve, strip_css_comments, strip_unsupported_layout_css,
    transform_html,
    types::{collision_key, CleanCategories, Settings},
};
use proptest::prelude::*;

fn path_segment() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_-]{1,12}".prop_map(|s| s)
}

fn archive_path() -> impl Strategy<Value = String> {
    prop::collection::vec(path_segment(), 1..5).prop_map(|segs| segs.join("/"))
}

proptest! {
    /// NF-12: relative() then resolve() round-trips archive paths.
    #[test]
    fn href_relative_resolve_roundtrip(base in archive_path(), target in archive_path()) {
        let base_file = format!("{base}/doc.xhtml");
        let target_file = format!("{target}/img.png");
        let rel = relative(&base_file, &target_file);
        prop_assert_eq!(resolve(&base_file, &rel), Some(target_file));
    }

    /// NF-12: resolve never escapes the archive root.
    #[test]
    fn href_resolve_never_escapes(
        base in archive_path(),
        ups in 0usize..8,
        tail in archive_path(),
    ) {
        let base_file = format!("{base}/doc.xhtml");
        let uri = format!("{}{tail}", "../".repeat(ups));
        if let Some(resolved) = resolve(&base_file, &uri) {
            prop_assert!(!resolved.starts_with(".."));
            prop_assert!(!resolved.contains("/../"));
        }
    }

    /// NF-12: collision_key is idempotent and case-insensitive.
    #[test]
    fn collision_key_idempotent_and_case_folded(name in "[a-zA-Z0-9_./-]{1,40}") {
        let key = collision_key(&name);
        prop_assert_eq!(collision_key(&key), key.clone());
        prop_assert_eq!(collision_key(&name.to_uppercase()), key);
    }

    /// NF-12: alt cleanup is idempotent.
    #[test]
    fn alt_cleanup_idempotent(
        alt in "[a-zA-Z0-9 ._-]{0,30}",
        strip_all in any::<bool>(),
    ) {
        let html = format!(r#"<p><img src="a.png" alt="{alt}"/></p>"#);
        let (once, _) = clean_img_alt(&html, strip_all);
        let (twice, removed) = clean_img_alt(&once, strip_all);
        prop_assert_eq!(once, twice);
        prop_assert_eq!(removed, 0);
    }

    /// R2-20: Unicode collision_key folds Polish, Greek, Cyrillic, and Latin NFC/NFD pairs identically.
    #[test]
    fn collision_key_unicode_nfc_nfd_and_case_folded(
        pair in prop::sample::select(vec![
            ("é", "e\u{301}"),
            ("Łódź", "Ło\u{301}dz\u{301}"),
            ("straße", "STRASSE"),
            ("ΚΌΣΜΟΣ", "κόσμος"),
            ("ό", "ο\u{301}"),
            ("ёлка", "е\u{308}лка"),
            ("й", "и\u{306}"),
        ]),
        suffix in "[a-zA-Z0-9ąćęłńóśźżΑ-Ωα-ωА-Яа-я]{0,8}",
    ) {
        let a = format!("{}{suffix}.epub", pair.0);
        let b = format!("{}{suffix}.epub", pair.1);
        let ka = collision_key(&a);
        let kb = collision_key(&b);
        prop_assert_eq!(ka.clone(), kb);
        prop_assert_eq!(collision_key(&ka), ka);
    }

    /// strip_css_comments is idempotent across arbitrary CSS tokens, comments, quotes, and UTF-8.
    #[test]
    fn strip_css_comments_idempotent(
        css in r#"[a-zA-Z0-9ąćęłńóśźż{}:;.,/*"'\\ \n]{0,60}"#,
    ) {
        let once = strip_css_comments(&css);
        let twice = strip_css_comments(&once);
        prop_assert_eq!(once, twice);
    }

    /// strip_unsupported_layout_css never panics and is idempotent across arbitrary CSS input.
    #[test]
    fn strip_unsupported_layout_css_idempotent(
        css in r#"[a-zA-Z0-9.:;{}/*"' \n-]{0,80}"#,
    ) {
        let (once, _) = strip_unsupported_layout_css(&css, false);
        let (twice, removed_again) = strip_unsupported_layout_css(&once, false);
        prop_assert_eq!(once, twice);
        prop_assert_eq!(removed_again, 0);
    }

    /// transform_html with text cleanup enabled is idempotent on simple XHTML/raw-text fragments.
    #[test]
    fn transform_html_clean_idempotent(
        body in r#"[a-zA-Z0-9 <>/="':;.-]{0,60}"#,
    ) {
        let settings = Settings {
            clean: true,
            categories: CleanCategories::ALL,
            ..Default::default()
        };
        let html = format!("<p>{body}</p><textarea>{body}</textarea><xmp>{body}</xmp>");
        let (once, _) = transform_html(&html, settings);
        let (twice, _) = transform_html(&once, settings);
        prop_assert_eq!(once, twice);
    }
}
