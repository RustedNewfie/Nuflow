use nuflow_epub_optimizer::{
    i18n::Language,
    types::{
        default_settings_path, load_saved_prefs_from, resolve_settings_path, save_prefs_to,
        validate_dimensions, AppPrefs, AppTheme, OutputFormat, Settings, Stats,
        DIMENSION_RANGE_INFO,
    },
};
use std::{ffi::OsStr, path::Path};

#[test]
fn dimension_bounds_accept_valid_and_reject_out_of_range() {
    assert_eq!(validate_dimensions("240", "320"), Ok((240, 320)));
    assert_eq!(validate_dimensions("800", "1280"), Ok((800, 1280)));
    assert_eq!(validate_dimensions("4320", "7680"), Ok((4320, 7680)));
    assert_eq!(validate_dimensions(" 1072 ", " 1448 "), Ok((1072, 1448)));
    assert!(DIMENSION_RANGE_INFO.contains("240"));

    for (w, h) in [
        ("239", "1280"),
        ("0", "1280"),
        ("-10", "1280"),
        ("4321", "1280"),
        ("800", "319"),
        ("800", "0"),
        ("800", "7681"),
        ("200", "300"),
        ("5000", "8000"),
        ("", "1280"),
        ("abc", "1280"),
    ] {
        let err = validate_dimensions(w, h).unwrap_err();
        assert!(err.contains("240"), "missing min width info: {err}");
        assert!(err.contains("4,320"), "missing max width info: {err}");
        assert!(err.contains("320"), "missing min height info: {err}");
        assert!(err.contains("7,680"), "missing max height info: {err}");
    }
}

#[test]
fn saved_prefs_persist_dimensions_and_language_and_reject_invalid_values() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("prefs").join("settings.cfg");
    let pl_tr = Language::Pl.tr();

    assert_eq!(load_saved_prefs_from(&cfg_path), AppPrefs::default());

    let err_low_w =
        save_prefs_to(&cfg_path, "239", "1280", Some(Language::Pl), None, pl_tr).unwrap_err();
    assert!(err_low_w.contains("240–4,320"));
    assert!(!cfg_path.exists());

    let err_high_h =
        save_prefs_to(&cfg_path, "800", "7681", Some(Language::Pl), None, pl_tr).unwrap_err();
    assert!(err_high_h.contains("320–7,680"));
    assert!(!cfg_path.exists());

    let saved = save_prefs_to(
        &cfg_path,
        "1072",
        "1448",
        Some(Language::Pl),
        Some(AppTheme::Dark),
        pl_tr,
    )
    .unwrap();
    assert_eq!(
        saved,
        AppPrefs {
            default_width: 1072,
            default_height: 1448,
            language: Some(Language::Pl),
            theme: Some(AppTheme::Dark),
        }
    );
    assert_eq!(load_saved_prefs_from(&cfg_path), saved);

    // Corrupted or out-of-range dimensions and unknown/legacy options must fall back safely
    std::fs::write(
        &cfg_path,
        "default_width=100\ndefault_height=9000\nlanguage=zz\ntheme=invalid\napp_icon=nope\n",
    )
    .unwrap();
    assert_eq!(load_saved_prefs_from(&cfg_path), AppPrefs::default());
}

#[test]
fn output_format_metadata_and_path_matching() {
    assert_eq!(OutputFormat::Webp.extension(), "webp");
    assert_eq!(OutputFormat::Webp.mime_type(), "image/webp");
    assert_eq!(OutputFormat::Webp.label(), "WebP");
    assert_eq!(OutputFormat::Webp.output_suffix(), "webp");

    assert_eq!(OutputFormat::Jpeg.extension(), "jpg");
    assert_eq!(OutputFormat::Jpeg.mime_type(), "image/jpeg");
    assert_eq!(OutputFormat::Jpeg.label(), "JPEG");
    assert_eq!(OutputFormat::Jpeg.output_suffix(), "jpeg");

    assert_eq!(OutputFormat::Png.extension(), "png");
    assert_eq!(OutputFormat::Png.mime_type(), "image/png");
    assert_eq!(OutputFormat::Png.label(), "PNG");
    assert_eq!(OutputFormat::Png.output_suffix(), "png");

    assert!(OutputFormat::Webp.matches_path("OEBPS/IMG/Cover.WEBP"));
    assert!(!OutputFormat::Webp.matches_path("OEBPS/img/cover.jpg"));
    assert!(OutputFormat::Jpeg.matches_path("photo.jpg"));
    assert!(OutputFormat::Jpeg.matches_path("photo.JPEG"));
    assert!(!OutputFormat::Jpeg.matches_path("photo.png"));
    assert!(OutputFormat::Png.matches_path("diagram.PNG"));
    assert!(!OutputFormat::Png.matches_path("diagram.svg"));
    assert!(!OutputFormat::Png.matches_path("no_extension"));
}

#[test]
fn app_theme_keys_and_localized_labels() {
    assert_eq!(AppTheme::from_key("light"), Some(AppTheme::Light));
    assert_eq!(AppTheme::from_key(" paper "), Some(AppTheme::Light));
    assert_eq!(AppTheme::from_key("WHITE"), Some(AppTheme::Light));
    assert_eq!(AppTheme::from_key("dark"), Some(AppTheme::Dark));
    assert_eq!(AppTheme::from_key("inverted"), Some(AppTheme::Dark));
    assert_eq!(AppTheme::from_key("Black"), Some(AppTheme::Dark));
    assert_eq!(AppTheme::from_key("sepia"), None);
    assert!(!AppTheme::Light.is_dark());
    assert!(AppTheme::Dark.is_dark());
    assert_eq!(AppTheme::Light.as_str(), "light");
    assert_eq!(AppTheme::Dark.as_str(), "dark");

    for lang in [
        Language::En,
        Language::Pl,
        Language::De,
        Language::Fr,
        Language::Es,
        Language::Uk,
    ] {
        assert_ne!(AppTheme::Light.label(lang), AppTheme::Dark.label(lang));
    }
}

#[test]
fn stats_reporting_settings_defaults_and_partial_prefs_fallback() {
    let defaults = Settings::default();
    assert_eq!(defaults.format, OutputFormat::Webp);
    assert!(!defaults.lossless);
    assert!((defaults.quality - 80.0_f32).abs() < f32::EPSILON);
    assert_eq!(defaults.limits, Some((800, 1280)));
    assert!(defaults.remove_fonts);
    assert!(!defaults.drop_layout);
    assert!(!defaults.repair);
    assert!(!defaults.clean);
    assert!(!defaults.duplicates);
    assert!(!defaults.unused);
    assert!(!defaults.grayscale);

    let mut stats = Stats::default();
    assert_eq!(stats.report(), "No selected text issues found");
    assert_eq!(stats.report_with_empty("Brak problemów"), "Brak problemów");

    stats.details.insert("U+00AD soft hyphen".into(), 3);
    stats
        .details
        .insert("HTML: missing entity semicolon".into(), 2);
    assert_eq!(
        stats.report(),
        "  HTML: missing entity semicolon: 2\n  U+00AD soft hyphen: 3"
    );

    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("partial.cfg");
    std::fs::write(
        &cfg_path,
        "# comment line\nignored_key=value\ndefault_width = 1024\ntheme = dark\napp_icon = woodcut_halftone\nlanguage = de\n",
    )
    .unwrap();
    assert_eq!(
        load_saved_prefs_from(&cfg_path),
        AppPrefs {
            default_width: 800,
            default_height: 1280,
            language: Some(Language::De),
            theme: Some(AppTheme::Dark),
        }
    );

    if let Some(settings_path) = default_settings_path() {
        assert_eq!(
            settings_path.file_name().and_then(|s| s.to_str()),
            Some("settings.cfg")
        );
    }
}

#[test]
fn resolve_settings_path_macos_windows_and_linux_fallbacks() {
    let mac = resolve_settings_path(
        "macos",
        Some(OsStr::new("/Users/ada")),
        None,
        None,
        None,
        None,
    )
    .unwrap();
    assert_eq!(
        mac,
        Path::new("/Users/ada")
            .join("Library")
            .join("Application Support")
            .join("io.github.rustednewfie.nuflow-epub-optimizer")
            .join("settings.cfg")
    );
    assert_eq!(
        resolve_settings_path("macos", Some(OsStr::new("   ")), None, None, None, None),
        None
    );

    let win_appdata = resolve_settings_path(
        "windows",
        None,
        Some(OsStr::new("C:\\Users\\Ada\\AppData\\Roaming")),
        Some(OsStr::new("C:\\Users\\Ada\\AppData\\Local")),
        Some(OsStr::new("C:\\Users\\Ada")),
        None,
    )
    .unwrap();
    assert_eq!(
        win_appdata,
        Path::new("C:\\Users\\Ada\\AppData\\Roaming")
            .join("io.github.rustednewfie.nuflow-epub-optimizer")
            .join("settings.cfg")
    );

    let win_local = resolve_settings_path(
        "windows",
        None,
        Some(OsStr::new("")),
        Some(OsStr::new("C:\\Users\\Ada\\AppData\\Local")),
        Some(OsStr::new("C:\\Users\\Ada")),
        None,
    )
    .unwrap();
    assert_eq!(
        win_local,
        Path::new("C:\\Users\\Ada\\AppData\\Local")
            .join("io.github.rustednewfie.nuflow-epub-optimizer")
            .join("settings.cfg")
    );

    let win_profile = resolve_settings_path(
        "windows",
        None,
        None,
        Some(OsStr::new("  ")),
        Some(OsStr::new("C:\\Users\\Ada")),
        None,
    )
    .unwrap();
    assert_eq!(
        win_profile,
        Path::new("C:\\Users\\Ada")
            .join("AppData")
            .join("Roaming")
            .join("io.github.rustednewfie.nuflow-epub-optimizer")
            .join("settings.cfg")
    );
    assert_eq!(
        resolve_settings_path(
            "windows",
            Some(OsStr::new("/home/ada")),
            None,
            None,
            None,
            None
        ),
        None
    );

    let linux_xdg = resolve_settings_path(
        "linux",
        Some(OsStr::new("/home/ada")),
        None,
        None,
        None,
        Some(OsStr::new("/custom/xdg")),
    )
    .unwrap();
    assert_eq!(
        linux_xdg,
        Path::new("/custom/xdg")
            .join("nuflow-epub-optimizer")
            .join("settings.cfg")
    );

    // Relative XDG_CONFIG_HOME must be ignored per XDG spec in favor of $HOME/.config
    let linux_home = resolve_settings_path(
        "linux",
        Some(OsStr::new("/home/ada")),
        None,
        None,
        None,
        Some(OsStr::new("relative/config")),
    )
    .unwrap();
    assert_eq!(
        linux_home,
        Path::new("/home/ada")
            .join(".config")
            .join("nuflow-epub-optimizer")
            .join("settings.cfg")
    );
    assert_eq!(
        resolve_settings_path("linux", None, None, None, None, None),
        None
    );
}

#[test]
fn settings_crlf_and_remove_unused_css_default_false() {
    assert!(!Settings::default().remove_unused_css);
    assert!(validate_dimensions("   ", "1280").is_err());
    assert!(validate_dimensions("800", "   ").is_err());

    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("crlf.cfg");
    std::fs::write(
        &cfg_path,
        "default_width=1024\r\ndefault_height=1448\r\nlanguage=pl\r\ntheme=dark\r\n",
    )
    .unwrap();
    assert_eq!(
        load_saved_prefs_from(&cfg_path),
        AppPrefs {
            default_width: 1024,
            default_height: 1448,
            language: Some(Language::Pl),
            theme: Some(AppTheme::Dark),
        }
    );
}
