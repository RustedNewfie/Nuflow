use nuflow_epub_optimizer::{
    i18n::Language,
    types::{
        default_settings_path, load_saved_prefs_from, match_reader_preset, resolve_settings_path,
        save_prefs_to, validate_dimensions, AppPrefs, AppTheme, OutputFormat, Settings, Stats,
        DEFAULT_MAX_HEIGHT, DEFAULT_MAX_WIDTH, DIMENSION_RANGE_INFO, EINK_PRESETS,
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

    let err_low_w = save_prefs_to(
        &cfg_path,
        "239",
        "1280",
        Some(Language::Pl),
        None,
        true,
        pl_tr,
    )
    .unwrap_err();
    assert!(err_low_w.contains("240–4,320"));
    assert!(!cfg_path.exists());

    let err_high_h = save_prefs_to(
        &cfg_path,
        "800",
        "7681",
        Some(Language::Pl),
        None,
        true,
        pl_tr,
    )
    .unwrap_err();
    assert!(err_high_h.contains("320–7,680"));
    assert!(!cfg_path.exists());

    let saved = save_prefs_to(
        &cfg_path,
        "1072",
        "1448",
        Some(Language::Pl),
        Some(AppTheme::Dark),
        false,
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
            append_format_suffix: false,
        }
    );
    assert_eq!(load_saved_prefs_from(&cfg_path), saved);

    // Corrupted or out-of-range dimensions and unknown/legacy options must fall back safely
    std::fs::write(
        &cfg_path,
        "default_width=100\ndefault_height=9000\nlanguage=zz\ntheme=invalid\nappend_format_suffix=invalid\napp_icon=nope\n",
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
    assert_eq!(OutputFormat::default(), OutputFormat::Jpeg);
    assert_eq!(defaults.format, OutputFormat::Jpeg);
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
    assert!(defaults.append_format_suffix);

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
            language: None,
            theme: Some(AppTheme::Dark),
            append_format_suffix: true,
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
        "default_width=1024\r\ndefault_height=1448\r\nlanguage=pl\r\nlanguage_explicit=true\r\ntheme=dark\r\n",
    )
    .unwrap();
    assert_eq!(
        load_saved_prefs_from(&cfg_path),
        AppPrefs {
            default_width: 1024,
            default_height: 1448,
            language: Some(Language::Pl),
            theme: Some(AppTheme::Dark),
            append_format_suffix: true,
        }
    );
}

#[test]
fn eink_reader_presets_are_valid_unique_and_match_dimensions() {
    use std::collections::HashSet;
    assert!(EINK_PRESETS.len() >= 20);
    let mut ids = HashSet::new();
    let mut dims = HashSet::new();
    let mut total_members = 0usize;
    for preset in EINK_PRESETS {
        assert!(ids.insert(preset.id), "duplicate preset id {}", preset.id);
        assert!(
            dims.insert((preset.width, preset.height)),
            "duplicate preset dimensions {}x{}",
            preset.width,
            preset.height
        );
        assert!(!preset.devices.trim().is_empty(), "{}", preset.id);
        assert!(!preset.members.is_empty(), "{} has no members", preset.id);
        total_members += preset.members.len();
        assert!(
            validate_dimensions(&preset.width.to_string(), &preset.height.to_string()).is_ok(),
            "preset {} out of allowed bounds",
            preset.id
        );
        let label_en = preset.display_label(Language::En);
        assert!(label_en.contains(&preset.width.to_string()));
        assert!(label_en.contains(&preset.height.to_string()));
        let hover = preset.hover_text(Language::En);
        for member in preset.members {
            assert!(!member.trim().is_empty(), "empty member in {}", preset.id);
            assert!(
                hover.contains(member),
                "hover_text for {} missing member {}",
                preset.id,
                member
            );
        }
    }
    assert!(
        total_members >= 70,
        "expected >= 70 grouped reader entries, got {total_members}"
    );

    let default_preset = match_reader_preset(
        &DEFAULT_MAX_WIDTH.to_string(),
        &DEFAULT_MAX_HEIGHT.to_string(),
    )
    .expect("default dimensions should match a preset");
    assert_eq!(default_preset.id, "default");
    assert!(default_preset
        .display_label(Language::Pl)
        .contains(Language::Pl.preset_default_name()));

    assert_eq!(
        match_reader_preset(" 1264 ", " 1680 ").map(|p| p.id),
        Some("7_300")
    );
    assert_eq!(
        match_reader_preset("480", "800").map(|p| p.id),
        Some("cp_480x800")
    );
    assert_eq!(
        match_reader_preset("528", "792").map(|p| p.id),
        Some("cp_528x792")
    );
    assert_eq!(
        match_reader_preset("552", "768").map(|p| p.id),
        Some("cp_552x768")
    );
    assert_eq!(
        match_reader_preset("684", "1216").map(|p| p.id),
        Some("cp_684x1216")
    );
    assert_eq!(
        match_reader_preset("824", "1648").map(|p| p.id),
        Some("phone_824x1648")
    );
    assert_eq!(
        match_reader_preset("1920", "2560").map(|p| p.id),
        Some("10_7_300")
    );
    assert_eq!(
        match_reader_preset("2400", "3200").map(|p| p.id),
        Some("13_3_300")
    );
    assert_eq!(Language::En.preset_custom(), "User defined");
    assert_eq!(Language::Pl.preset_custom(), "User defined");
    assert_eq!(match_reader_preset("999", "1234"), None);
    assert_eq!(match_reader_preset("abc", "1280"), None);
}

#[test]
fn save_prefs_to_is_atomic_and_preserves_existing_file_on_invalid_input() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("settings.cfg");
    let tr = Language::En.tr();

    save_prefs_to(
        &cfg_path,
        "1024",
        "1448",
        Some(Language::En),
        Some(AppTheme::Dark),
        false,
        tr,
    )
    .unwrap();
    let initial_bytes = std::fs::read(&cfg_path).unwrap();

    // Invalid input must fail without modifying or removing the existing file
    assert!(save_prefs_to(
        &cfg_path,
        "100",
        "1448",
        Some(Language::Pl),
        Some(AppTheme::Light),
        true,
        tr,
    )
    .is_err());
    assert_eq!(std::fs::read(&cfg_path).unwrap(), initial_bytes);

    // Valid overwrite replaces content atomically and leaves no temp files behind
    save_prefs_to(
        &cfg_path,
        "1264",
        "1680",
        Some(Language::Pl),
        Some(AppTheme::Light),
        true,
        tr,
    )
    .unwrap();
    let reloaded = load_saved_prefs_from(&cfg_path);
    assert_eq!(reloaded.default_width, 1264);
    assert_eq!(reloaded.default_height, 1680);
    assert_eq!(reloaded.language, Some(Language::Pl));
    assert_eq!(reloaded.theme, Some(AppTheme::Light));
    assert!(reloaded.append_format_suffix);

    let file_names: Vec<String> = std::fs::read_dir(tmp.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(file_names, vec!["settings.cfg".to_string()]);
}

#[test]
fn collision_key_folds_case_and_unicode_normalization() {
    use nuflow_epub_optimizer::types::collision_key;

    assert_eq!(collision_key("Book.epub"), collision_key("book.EPUB"));
    assert_eq!(
        collision_key("OEBPS/Foo.JPG"),
        collision_key("oebps/foo.jpg")
    );
    // NFC vs NFD spellings of the same name must collide.
    assert_eq!(
        collision_key("café.epub"),
        collision_key("cafe\u{301}.epub")
    );
    assert_eq!(
        collision_key("ŻÓŁĆ.epub"),
        collision_key("z\u{307}o\u{301}łc\u{301}.epub")
    );
    assert_eq!(collision_key("straße.epub"), collision_key("STRASSE.epub"));
    // Genuinely different names must not collide.
    assert_ne!(collision_key("cafe.epub"), collision_key("café.epub"));
    assert_ne!(collision_key("book.epub"), collision_key("books.epub"));
}

#[test]
fn collision_key_greek_cyrillic_and_prefs_size_cap() {
    use nuflow_epub_optimizer::types::collision_key;

    assert_eq!(
        collision_key("Άλφα.epub"),
        collision_key("α\u{301}λφα.epub")
    );
    assert_eq!(
        collision_key("Ёлка.epub"),
        collision_key("е\u{308}лка.epub")
    );
    assert_eq!(collision_key("й.epub"), collision_key("и\u{306}.epub"));

    let tmp = tempfile::tempdir().unwrap();
    let oversized = tmp.path().join("settings.cfg");
    let big = format!(
        "default_width=1000\ndefault_height=1400\n# {}",
        "x".repeat(70_000)
    );
    std::fs::write(&oversized, big).unwrap();
    let loaded = load_saved_prefs_from(&oversized);
    assert_eq!(loaded, AppPrefs::default());
}

#[test]
fn collision_key_vietnamese_multi_mark_and_canonical_ordering() {
    use nuflow_epub_optimizer::types::collision_key;

    assert_eq!(
        collision_key("Tiếng_Việt.epub"),
        collision_key("Tie\u{302}\u{301}ng_Vie\u{323}\u{302}t.epub")
    );
    assert_eq!(
        collision_key("Tiếng_Việt.epub"),
        collision_key("Tie\u{302}\u{301}ng_Vie\u{302}\u{323}t.epub")
    );
    assert_eq!(
        collision_key("Ở_Nhà.epub"),
        collision_key("o\u{309}\u{31b}_nha\u{300}.epub")
    );
    assert_eq!(
        collision_key("Thượng.epub"),
        collision_key("thu\u{31b}o\u{323}\u{31b}ng.epub")
    );
}

#[test]
fn legacy_saved_language_without_explicit_marker_is_auto_detected() {
    // Pre-0.13 versions persisted the auto-detected language on every Save, so
    // a wrong detection (French on Polish macOS) stuck forever. A bare legacy
    // `language=` must not override OS auto-detection.
    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("settings.cfg");
    std::fs::write(
        &cfg_path,
        "default_width=1200\ndefault_height=1800\nlanguage=fr\nappend_format_suffix=false\n",
    )
    .unwrap();
    let prefs = load_saved_prefs_from(&cfg_path);
    assert_eq!(prefs.language, None);
    assert_eq!(prefs.default_width, 1200);
    assert!(!prefs.append_format_suffix);

    // An explicitly picked language is honoured and round-trips.
    std::fs::write(
        &cfg_path,
        "default_width=1200\ndefault_height=1800\nlanguage=fr\nlanguage_explicit=true\n",
    )
    .unwrap();
    assert_eq!(
        load_saved_prefs_from(&cfg_path).language,
        Some(Language::Fr)
    );

    // Saving with no explicit pick writes no language at all (auto-detection).
    let saved = save_prefs_to(
        &cfg_path,
        "1200",
        "1800",
        None,
        None,
        true,
        Language::En.tr(),
    )
    .unwrap();
    assert_eq!(saved.language, None);
    let body = std::fs::read_to_string(&cfg_path).unwrap();
    assert!(!body.contains("language="), "{body}");
    assert_eq!(load_saved_prefs_from(&cfg_path).language, None);
}

#[test]
fn invalid_language_explicit_falls_back_to_auto() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("settings.cfg");
    std::fs::write(
        &cfg_path,
        "default_width=1024\ndefault_height=1448\nlanguage=fr\nlanguage_explicit=maybe\n",
    )
    .unwrap();
    let prefs = load_saved_prefs_from(&cfg_path);
    assert_eq!(prefs.language, None);
    assert_eq!(prefs.default_width, 1024);
    assert_eq!(prefs.default_height, 1448);
}

#[test]
fn nf2_09_error_source_chaining_and_checked_settings() {
    use nuflow_epub_optimizer::errors::{ErrorCode, NuflowError};
    use std::error::Error as _;

    let io = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "nope");
    let err = NuflowError::with_source(ErrorCode::Io, "saving", io);
    assert_eq!(err.code, ErrorCode::Io);
    assert!(err.source().is_some());
    assert!(format!("{}", err.source().unwrap()).contains("nope"));

    assert!(Settings::default().checked().is_ok());
    let bad = Settings {
        format: OutputFormat::Jpeg,
        lossless: true,
        ..Default::default()
    };
    assert!(bad.checked().is_err());
}

#[test]
fn nf2_14_prefs_preserve_unknown_keys_and_warn_duplicates() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = tmp.path().join("settings.cfg");
    std::fs::write(
        &cfg,
        "default_width=1024\ndefault_width=1152\ndefault_height=1448\nfuture_key=hello\n",
    )
    .unwrap();
    let prefs = load_saved_prefs_from(&cfg);
    assert_eq!(prefs.default_width, 1152, "duplicate: last wins");

    save_prefs_to(&cfg, "1024", "1448", None, None, true, Language::En.tr()).unwrap();
    let body = std::fs::read_to_string(&cfg).unwrap();
    assert!(body.contains("version=1"), "version key written: {body}");
    assert!(
        body.contains("future_key=hello"),
        "unknown key preserved across save: {body}"
    );
    // Round-trip again: still preserved, no duplication.
    save_prefs_to(&cfg, "1024", "1448", None, None, true, Language::En.tr()).unwrap();
    let body = std::fs::read_to_string(&cfg).unwrap();
    assert_eq!(body.matches("future_key").count(), 1);
}

#[test]
fn nf14_settings_validation_and_categories() {
    use nuflow_epub_optimizer::{
        errors::{error_code, ErrorCode},
        types::CleanCategories,
    };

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
fn error_code_all_unique_display_and_non_nuflow_error() {
    use nuflow_epub_optimizer::errors::{error_code, ErrorCode, NuflowError};
    use std::{collections::HashSet, error::Error as _};

    assert_eq!(ErrorCode::ALL.len(), 13);
    let mut seen = HashSet::new();
    for code in ErrorCode::ALL {
        let s = code.as_str();
        assert!(!s.is_empty(), "empty as_str for {code:?}");
        assert!(seen.insert(s), "duplicate ErrorCode::as_str: {s}");
        let err = NuflowError::new(code, "detail");
        assert_eq!(err.to_string(), format!("[{s}] detail"));
        assert!(err.source().is_none());
        let wrapped = anyhow::Error::new(err);
        assert_eq!(error_code(&wrapped), Some(code));
    }

    // Confirm ErrorCode::Internal and plain anyhow errors behave cleanly.
    assert_eq!(ErrorCode::Internal.as_str(), "internal_error");
    assert_eq!(error_code(&anyhow::anyhow!("plain error")), None);
}

#[test]
fn clean_categories_get_mut_and_validate_dimensions_localized() {
    use nuflow_epub_optimizer::types::{validate_dimensions_localized, CleanCategories};

    let mut cats = CleanCategories::default();
    for i in 0..5 {
        *cats.get_mut(i).unwrap() = i % 2 == 0;
    }
    assert!(cats.get_mut(5).is_none());
    assert_eq!(cats.as_array(), [true, false, true, false, true]);

    let en = Language::En.tr();
    let pl = Language::Pl.tr();
    assert_eq!(
        validate_dimensions_localized("  800  ", " 1280 ", pl),
        Ok((800, 1280))
    );
    assert_eq!(
        validate_dimensions_localized("100", "1280", pl),
        Err(pl.err_width_range.to_string())
    );
    assert_eq!(
        validate_dimensions_localized("800", "99999", pl),
        Err(pl.err_height_range.to_string())
    );
    assert_eq!(
        validate_dimensions_localized("bad", "bad", pl),
        Err(pl.err_both_range.to_string())
    );
    assert_ne!(
        validate_dimensions_localized("100", "1280", pl),
        validate_dimensions_localized("100", "1280", en)
    );
}

#[test]
fn aud11_duplicate_unknown_prefs_keep_last_value_on_roundtrip() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = tmp.path().join("settings.cfg");
    std::fs::write(
        &cfg,
        "future_key=first\ndefault_width=1024\nfuture_key=second\ndefault_height=1448\n",
    )
    .unwrap();
    save_prefs_to(&cfg, "1024", "1448", None, None, true, Language::En.tr()).unwrap();
    let body = std::fs::read_to_string(&cfg).unwrap();
    assert!(!body.contains("future_key=first"), "{body}");
    assert!(body.contains("future_key=second"), "{body}");
    assert_eq!(body.matches("future_key=").count(), 1, "{body}");
}

