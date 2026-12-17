use nuflow_epub_optimizer::{
    i18n::Language,
    types::{
        load_saved_prefs_from, save_prefs_to, validate_dimensions, AppIconChoice, AppPrefs,
        AppTheme, DIMENSION_RANGE_INFO,
    },
};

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

    assert_eq!(AppIconChoice::default(), AppIconChoice::LineArtSquircle);
    assert_eq!(load_saved_prefs_from(&cfg_path), AppPrefs::default());

    let err_low_w = save_prefs_to(
        &cfg_path,
        "239",
        "1280",
        Some(Language::Pl),
        None,
        None,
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
        None,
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
        Some(AppIconChoice::MinimalSilhouette),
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
            app_icon: Some(AppIconChoice::MinimalSilhouette),
        }
    );
    assert_eq!(load_saved_prefs_from(&cfg_path), saved);

    // Corrupted or out-of-range dimensions and unknown options must fall back safely
    std::fs::write(
        &cfg_path,
        "default_width=100\ndefault_height=9000\nlanguage=zz\ntheme=invalid\napp_icon=nope\n",
    )
    .unwrap();
    assert_eq!(load_saved_prefs_from(&cfg_path), AppPrefs::default());
}
