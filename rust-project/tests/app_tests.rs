use nuflow_epub_optimizer::{app::App, i18n, types};

#[test]
fn bundled_unicode_font_and_polish_gui_paths() {
    let font_bytes = include_bytes!("../assets/DejaVuSans.ttf");
    assert!(font_bytes.len() > 100_000);
    let mut app = App::default();
    let tmp = tempfile::tempdir().unwrap();
    let polish_dir = tmp.path().join("Książki_ąęłńóśźż");
    std::fs::create_dir_all(&polish_dir).unwrap();
    let polish_file = polish_dir.join("Zażółć_gęślą_jaźń.epub");
    std::fs::write(&polish_file, b"").unwrap();
    app.add(vec![polish_dir]);
    assert_eq!(app.files, vec![polish_file]);
}

#[test]
fn settings_window_validates_bounds_and_persists_defaults_and_language() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("settings.cfg");

    let mut app = App::default();
    app.open_settings();
    app.settings_lang = i18n::Language::En;
    app.lang = i18n::Language::En;

    app.settings_width = "200".into();
    app.settings_height = "1280".into();
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::En));
    assert!(matches!(
        &app.settings_status,
        Some((false, msg)) if msg.contains("240–4,320") && msg.contains("320–7,680")
    ));
    assert!(!cfg_path.exists());

    app.settings_width = "800".into();
    app.settings_height = "9000".into();
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::En));
    assert!(matches!(
        &app.settings_status,
        Some((false, msg)) if msg.contains("320–7,680")
    ));
    assert!(!cfg_path.exists());

    app.settings_width = "1024".into();
    app.settings_height = "1448".into();
    app.settings_lang = i18n::Language::Pl;
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::Pl));
    assert!(matches!(&app.settings_status, Some((true, _))));
    assert_eq!(app.default_width, 1024);
    assert_eq!(app.default_height, 1448);
    assert_eq!(app.lang, i18n::Language::Pl);
    assert_eq!(app.width, "1024");
    assert_eq!(app.height, "1448");
    assert_eq!(
        types::load_saved_prefs_from(&cfg_path),
        types::AppPrefs {
            default_width: 1024,
            default_height: 1448,
            language: Some(i18n::Language::Pl),
        }
    );
}

#[test]
fn add_scans_folders_non_recursively_skips_non_epubs_and_deduplicates() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("library");
    let nested = root.join("sub");
    std::fs::create_dir_all(&nested).unwrap();

    let top_epub = root.join("top.epub");
    let txt_file = root.join("notes.txt");
    let nested_epub = nested.join("deep.epub");
    std::fs::write(&top_epub, b"").unwrap();
    std::fs::write(&txt_file, b"ignore").unwrap();
    std::fs::write(&nested_epub, b"").unwrap();

    let mut app = App::default();
    app.add(vec![root.clone(), txt_file, top_epub.clone()]);
    assert_eq!(app.files, vec![top_epub]);
}

#[test]
fn invalid_settings_save_preserves_prior_defaults_and_language() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("settings.cfg");

    let mut app = App::default();
    app.open_settings();
    app.settings_width = "960".into();
    app.settings_height = "1400".into();
    app.settings_lang = i18n::Language::Fr;
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::Fr));
    assert!(matches!(&app.settings_status, Some((true, _))));

    app.settings_width = "9999".into();
    app.settings_height = "100".into();
    app.settings_lang = i18n::Language::De;
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::De));
    assert!(matches!(&app.settings_status, Some((false, _))));
    assert_eq!(app.default_width, 960);
    assert_eq!(app.default_height, 1400);
    assert_eq!(app.lang, i18n::Language::Fr);
}

#[test]
fn bundled_arcticons_png_icons_and_license() {
    let license = include_str!("../assets/ARCTICONS-LICENSE.txt");
    assert!(license.contains("Arcticons"));
    assert!(license.contains("CC BY-SA 4.0"));

    let icons: &[(&str, &[u8])] = &[
        ("ebook_converter", include_bytes!("../assets/icons/ebook_converter.png")),
        ("book", include_bytes!("../assets/icons/book.png")),
        ("settings", include_bytes!("../assets/icons/settings.png")),
        ("about", include_bytes!("../assets/icons/about.png")),
        ("add_files", include_bytes!("../assets/icons/add_files.png")),
        ("clear", include_bytes!("../assets/icons/clear.png")),
        ("image_converter", include_bytes!("../assets/icons/image_converter.png")),
        ("image_resizer", include_bytes!("../assets/icons/image_resizer.png")),
        ("fonts", include_bytes!("../assets/icons/fonts.png")),
        ("layout", include_bytes!("../assets/icons/layout.png")),
        ("clean", include_bytes!("../assets/icons/clean.png")),
        ("folder", include_bytes!("../assets/icons/folder.png")),
        ("preview", include_bytes!("../assets/icons/preview.png")),
        ("compress", include_bytes!("../assets/icons/compress.png")),
        ("translate", include_bytes!("../assets/icons/translate.png")),
    ];

    for (name, bytes) in icons {
        let rgba = image::load_from_memory(bytes)
            .unwrap_or_else(|e| panic!("failed to decode {name}: {e}"))
            .to_rgba8();
        assert_eq!(rgba.dimensions(), (64, 64), "{name} should be 64x64");
        let opaque_pixels = rgba.pixels().filter(|px| px[3] > 0).count();
        assert!(opaque_pixels > 200, "{name} has too few visible pixels");
    }
}
