use eframe::egui::{Color32, FontFamily, FontId};
use nuflow_epub_optimizer::{
    app::{
        build_log_layout_job, display_file_name, format_compact_log_lines, format_full_log,
        format_summary_log_line, load_app_icon_data, log_line_color, made_with_layout_job, App,
        LogKind, LogLine, ABOUT_HEART_COLOR,
    },
    i18n, types,
};

#[test]
fn bundled_unicode_font_and_polish_gui_paths() {
    let bitter_bytes = include_bytes!("../assets/BitterPro-Regular.ttf");
    assert!(bitter_bytes.len() > 100_000);
    let bitter_bold_bytes = include_bytes!("../assets/BitterPro-Bold.ttf");
    assert!(bitter_bold_bytes.len() > 100_000);
    let sans_bytes = include_bytes!("../assets/DejaVuSans.ttf");
    assert!(sans_bytes.len() > 100_000);
    let font_license = include_str!("../assets/FONT-LICENSE.txt");
    assert!(font_license.contains("Bitter Pro"));
    assert!(font_license.contains("SIL Open Font License"));

    let mut app = App::default();
    let tmp = tempfile::tempdir().unwrap();
    let polish_dir = tmp.path().join("Książki_ąęłńóśźż");
    std::fs::create_dir_all(&polish_dir).unwrap();
    let polish_file = polish_dir.join("Zażółć_gęślą_jaźń.epub");
    std::fs::write(&polish_file, b"").unwrap();
    app.add(vec![polish_dir]);
    assert_eq!(app.files, vec![polish_file]);

    for idx in 1..=6 {
        let book = tmp.path().join(format!("book_{idx}.epub"));
        std::fs::write(&book, b"").unwrap();
        app.add(vec![book]);
    }
    assert_eq!(app.files.len(), 7);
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
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::En), None, None);
    assert!(matches!(
        &app.settings_status,
        Some((false, msg)) if msg.contains("240–4,320") && msg.contains("320–7,680")
    ));
    assert!(!cfg_path.exists());

    app.settings_width = "800".into();
    app.settings_height = "9000".into();
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::En), None, None);
    assert!(matches!(
        &app.settings_status,
        Some((false, msg)) if msg.contains("320–7,680")
    ));
    assert!(!cfg_path.exists());

    app.settings_width = "1024".into();
    app.settings_height = "1448".into();
    app.settings_lang = i18n::Language::Pl;
    app.settings_theme = types::AppTheme::Dark;
    app.settings_app_icon = types::AppIconChoice::LineArtSquircle;
    app.apply_and_save_settings(
        Some(&cfg_path),
        Some(i18n::Language::Pl),
        Some(types::AppTheme::Dark),
        Some(types::AppIconChoice::LineArtSquircle),
    );
    assert!(matches!(&app.settings_status, Some((true, _))));
    assert_eq!(app.default_width, 1024);
    assert_eq!(app.default_height, 1448);
    assert_eq!(app.lang, i18n::Language::Pl);
    assert_eq!(app.theme, types::AppTheme::Dark);
    assert_eq!(app.app_icon, types::AppIconChoice::LineArtSquircle);
    assert_eq!(app.width, "1024");
    assert_eq!(app.height, "1448");
    assert_eq!(
        types::load_saved_prefs_from(&cfg_path),
        types::AppPrefs {
            default_width: 1024,
            default_height: 1448,
            language: Some(i18n::Language::Pl),
            theme: Some(types::AppTheme::Dark),
            app_icon: Some(types::AppIconChoice::LineArtSquircle),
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
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::Fr), None, None);
    assert!(matches!(&app.settings_status, Some((true, _))));

    app.settings_width = "9999".into();
    app.settings_height = "100".into();
    app.settings_lang = i18n::Language::De;
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::De), None, None);
    assert!(matches!(&app.settings_status, Some((false, _))));
    assert_eq!(app.default_width, 960);
    assert_eq!(app.default_height, 1400);
    assert_eq!(app.lang, i18n::Language::Fr);
}

#[test]
fn bundled_lucide_png_icons_and_license() {
    let lucide_license = include_str!("../assets/LUCIDE-LICENSE.txt");
    assert!(lucide_license.contains("Lucide"));
    assert!(lucide_license.contains("ISC License"));

    let icons: &[(&str, &[u8])] = &[
        (
            "ebook_converter",
            include_bytes!("../assets/icons/ebook_converter.png"),
        ),
        ("book", include_bytes!("../assets/icons/book.png")),
        ("settings", include_bytes!("../assets/icons/settings.png")),
        ("about", include_bytes!("../assets/icons/about.png")),
        ("add_files", include_bytes!("../assets/icons/add_files.png")),
        ("clear", include_bytes!("../assets/icons/clear.png")),
        (
            "image_converter",
            include_bytes!("../assets/icons/image_converter.png"),
        ),
        (
            "image_resizer",
            include_bytes!("../assets/icons/image_resizer.png"),
        ),
        ("fonts", include_bytes!("../assets/icons/fonts.png")),
        ("layout", include_bytes!("../assets/icons/layout.png")),
        ("clean", include_bytes!("../assets/icons/clean.png")),
        ("folder", include_bytes!("../assets/icons/folder.png")),
        ("preview", include_bytes!("../assets/icons/preview.png")),
        ("compress", include_bytes!("../assets/icons/compress.png")),
        ("translate", include_bytes!("../assets/icons/translate.png")),
        ("sliders", include_bytes!("../assets/icons/sliders.png")),
        ("sparkles", include_bytes!("../assets/icons/sparkles.png")),
    ];

    for (name, bytes) in icons {
        let rgba = image::load_from_memory(bytes)
            .unwrap_or_else(|e| panic!("failed to decode {name}: {e}"))
            .to_rgba8();
        assert_eq!(rgba.dimensions(), (64, 64), "{name} should be 64x64");
        let opaque_pixels = rgba.pixels().filter(|px| px[3] > 0).count();
        assert!(opaque_pixels > 150, "{name} has too few visible pixels");
    }
}

#[test]
fn bundled_eink_app_icons_and_option1_default() {
    assert_eq!(
        types::AppIconChoice::default(),
        types::AppIconChoice::LineArtSquircle
    );

    let default_bytes = include_bytes!("../assets/icon.png");
    assert_eq!(
        default_bytes.as_slice(),
        types::AppIconChoice::LineArtSquircle.png_bytes()
    );

    for choice in types::AppIconChoice::ALL {
        let img = image::load_from_memory(choice.png_bytes())
            .expect("bundled app icon option must decode");
        assert_eq!(img.width(), 512);
        assert_eq!(img.height(), 512);
    }

    let light = nuflow_epub_optimizer::app::eink_visuals(types::AppTheme::Light);
    assert_eq!(light.override_text_color, None);
    assert_ne!(light.selection.bg_fill, light.selection.stroke.color);
    assert_ne!(
        light.widgets.hovered.weak_bg_fill,
        light.widgets.hovered.fg_stroke.color
    );
    assert_ne!(light.widgets.hovered.fg_stroke.color, light.panel_fill);
    assert_ne!(light.widgets.active.fg_stroke.color, light.panel_fill);
    assert_ne!(light.widgets.inactive.bg_fill, light.panel_fill);

    let dark = nuflow_epub_optimizer::app::eink_visuals(types::AppTheme::Dark);
    assert_eq!(dark.override_text_color, None);
    assert_ne!(dark.selection.bg_fill, dark.selection.stroke.color);
    assert_ne!(
        dark.widgets.hovered.weak_bg_fill,
        dark.widgets.hovered.fg_stroke.color
    );
    assert_ne!(dark.widgets.hovered.fg_stroke.color, dark.panel_fill);
    assert_ne!(dark.widgets.active.fg_stroke.color, dark.panel_fill);
    assert_ne!(dark.widgets.inactive.bg_fill, dark.panel_fill);

    let dmg_bg = image::load_from_memory(include_bytes!("../assets/dmg_background.png"))
        .expect("bundled E-Ink DMG background must decode");
    assert_eq!(dmg_bg.width(), 660);
    assert_eq!(dmg_bg.height(), 440);

    let font_id = eframe::egui::FontId::new(13.0, eframe::egui::FontFamily::Proportional);
    for lang in i18n::Language::ALL {
        let tr = lang.tr();
        let job = nuflow_epub_optimizer::app::made_with_layout_job(
            tr.label_made_with,
            font_id.clone(),
            light.text_color(),
        );
        assert_eq!(job.text, tr.label_made_with);
        assert!(
            job.sections
                .iter()
                .any(|s| s.format.color == nuflow_epub_optimizer::app::ABOUT_HEART_COLOR),
            "About heart should be red for {lang:?}"
        );
    }
}

#[test]
fn open_settings_discards_unsaved_edits_and_reset_save_preserves_auto_language() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("settings.cfg");

    let mut app = App::default();
    app.apply_and_save_settings(
        Some(&cfg_path),
        Some(i18n::Language::Es),
        Some(types::AppTheme::Dark),
        Some(types::AppIconChoice::WoodcutHalftone),
    );
    assert_eq!(app.lang, i18n::Language::Es);
    assert_eq!(app.theme, types::AppTheme::Dark);
    assert_eq!(app.app_icon, types::AppIconChoice::WoodcutHalftone);

    // Simulate unsaved user edits before re-opening Settings
    app.settings_width = "1234".into();
    app.settings_height = "2345".into();
    app.settings_lang = i18n::Language::It;
    app.settings_theme = types::AppTheme::Light;
    app.settings_app_icon = types::AppIconChoice::MinimalSilhouette;
    app.settings_status = Some((false, "stale error".into()));

    app.open_settings();
    assert_eq!(app.settings_width, app.default_width.to_string());
    assert_eq!(app.settings_height, app.default_height.to_string());
    assert_eq!(app.settings_lang, i18n::Language::Es);
    assert_eq!(app.settings_theme, types::AppTheme::Dark);
    assert_eq!(app.settings_app_icon, types::AppIconChoice::WoodcutHalftone);
    assert!(app.settings_status.is_none());

    // Passing lang_override = None simulates Reset Defaults (auto language on reload)
    app.settings_width = types::DEFAULT_MAX_WIDTH.to_string();
    app.settings_height = types::DEFAULT_MAX_HEIGHT.to_string();
    app.apply_and_save_settings(
        Some(&cfg_path),
        None,
        Some(types::AppTheme::Light),
        Some(types::AppIconChoice::MinimalSilhouette),
    );
    assert!(matches!(&app.settings_status, Some((true, _))));
    let reloaded = types::load_saved_prefs_from(&cfg_path);
    assert_eq!(reloaded.language, None);
    assert_eq!(reloaded.theme, Some(types::AppTheme::Light));
    assert_eq!(
        reloaded.app_icon,
        Some(types::AppIconChoice::MinimalSilhouette)
    );
}

#[test]
fn add_accepts_uppercase_epub_ignores_missing_and_preserves_queue_order() {
    let tmp = tempfile::tempdir().unwrap();
    let first = tmp.path().join("alpha.EPUB");
    let second = tmp.path().join("beta.epub");
    let missing = tmp.path().join("ghost.epub");
    std::fs::write(&first, b"").unwrap();
    std::fs::write(&second, b"").unwrap();

    let mut app = App::default();
    app.add(vec![first.clone(), missing, second.clone(), first.clone()]);
    assert_eq!(app.files, vec![first, second]);
}

#[test]
fn made_with_layout_job_colors_only_heart_section_and_load_app_icon_data_decodes_all() {
    let font_id = FontId::new(13.0, FontFamily::Proportional);
    let text_color = Color32::BLACK;

    let job_middle = made_with_layout_job("Made with ❤️ by RustedNewfie", font_id.clone(), text_color);
    assert_eq!(job_middle.sections.len(), 3);
    assert_eq!(job_middle.sections[0].format.color, text_color);
    assert_eq!(job_middle.sections[1].format.color, ABOUT_HEART_COLOR);
    assert_eq!(
        &job_middle.text[job_middle.sections[1].byte_range.clone()],
        "\u{2764}\u{FE0F}"
    );
    assert_eq!(job_middle.sections[2].format.color, text_color);

    let job_start = made_with_layout_job("♥ RustedNewfie", font_id.clone(), text_color);
    assert_eq!(job_start.sections.len(), 2);
    assert_eq!(job_start.sections[0].format.color, ABOUT_HEART_COLOR);
    assert_eq!(job_start.sections[1].format.color, text_color);

    let job_end = made_with_layout_job("RustedNewfie ❤", font_id.clone(), text_color);
    assert_eq!(job_end.sections.len(), 2);
    assert_eq!(job_end.sections[0].format.color, text_color);
    assert_eq!(job_end.sections[1].format.color, ABOUT_HEART_COLOR);

    let job_plain = made_with_layout_job("Plain text", font_id, text_color);
    assert_eq!(job_plain.sections.len(), 1);
    assert_eq!(job_plain.sections[0].format.color, text_color);

    for choice in types::AppIconChoice::ALL {
        let icon = load_app_icon_data(choice);
        assert_eq!((icon.width, icon.height), (512, 512));
        assert_eq!(icon.rgba.len(), 512 * 512 * 4);
    }
}

#[test]
fn compact_console_log_uses_filename_omits_zeros_and_matches_copyable_layout() {
    let nested = std::path::Path::new(
        "/Users/luniewsk/Library/CloudStorage/OneDrive-Nokia/Documents/test-source/Lewis C. S. - Opowieści z Narnii 06 - Siostrzeniec Czarodzieja.epub",
    );
    assert_eq!(
        display_file_name(nested),
        "Lewis C. S. - Opowieści z Narnii 06 - Siostrzeniec Czarodzieja.epub"
    );

    let mut stats = types::Stats {
        images: 23,
        resized: 19,
        alt_stripped: 23,
        ..Default::default()
    };

    let pl_lines = format_compact_log_lines(
        nested,
        Some(10_080_000),
        Some(2_590_000),
        &stats,
        types::OutputFormat::Webp,
        i18n::Language::Pl.tr(),
    );
    assert_eq!(pl_lines.len(), 1);
    assert_eq!(pl_lines[0].kind, LogKind::Success);
    assert!(pl_lines[0].text.starts_with("✓ Lewis C. S. - Opowieści z Narnii 06"));
    assert!(!pl_lines[0].text.contains("/Users/"));
    assert!(!pl_lines[0].text.contains("test-source/"));
    assert!(pl_lines[0].text.contains("10.08→2.59 MB (+74.3%)"));
    assert_eq!(
        pl_lines[0]
            .bold_range
            .as_ref()
            .map(|r| &pl_lines[0].text[r.clone()]),
        Some("10.08→2.59 MB (+74.3%)")
    );
    assert!(pl_lines[0].text.contains("23 obrazów (WebP)"));
    assert!(pl_lines[0].text.contains("19 przeskalowanych"));
    assert!(pl_lines[0].text.contains("23 usuniętych alt"));
    assert!(!pl_lines[0].text.contains("0 usuniętych"));
    assert!(!pl_lines[0].text.contains("Raport obrazów"));
    assert!(!pl_lines[0].text.contains("Nie znaleziono"));

    // Non-zero optional counts + details emit a single compact details line
    stats.duplicates = 2;
    stats.repair_issues = 4;
    stats.details.insert("unclosed &nbsp".into(), 4);
    let out_path = std::path::Path::new("/tmp/out/book_webp.epub");
    let en_lines = format_compact_log_lines(
        out_path,
        Some(2_000_000),
        Some(1_000_000),
        &stats,
        types::OutputFormat::Webp,
        i18n::Language::En.tr(),
    );
    assert_eq!(en_lines.len(), 2);
    assert!(en_lines[0].text.starts_with("✓ book_webp.epub:"));
    assert!(!en_lines[0].text.contains("/tmp/out"));
    assert!(en_lines[0].text.contains("2 duplicates removed"));
    assert!(en_lines[0].text.contains("4 entities repaired"));
    assert_eq!(en_lines[1].kind, LogKind::Info);
    assert_eq!(en_lines[1].text, "  unclosed &nbsp: 4");
    assert_eq!(en_lines[1].bold_range, None);

    // LayoutJob text must stay byte-identical to format_full_log so selection/copy offsets align
    let mut mixed = en_lines;
    mixed.push(LogLine {
        kind: LogKind::Error,
        text: "✗ Failed bad.epub: invalid ZIP".into(),
        bold_range: None,
    });
    let full = format_full_log(&mixed);
    let font_id = FontId::new(12.0, FontFamily::Proportional);
    let job_light = build_log_layout_job(&mixed, font_id.clone(), 600.0, false);
    assert_eq!(job_light.text, full);
    // Line 0 splits into prefix, bold size/savings, and trailing metrics
    assert_eq!(job_light.sections[0].format.font_id, font_id);
    assert_eq!(
        job_light.sections[1].format.font_id,
        FontId::new(12.0, FontFamily::Name("BitterBold".into()))
    );
    assert_eq!(
        &job_light.text[job_light.sections[1].byte_range.clone()],
        "2.00→1.00 MB (+50.0%)"
    );
    assert_eq!(
        job_light.sections[1].format.color,
        log_line_color(LogKind::Success, false)
    );
    assert_eq!(
        job_light.sections.last().unwrap().format.color,
        log_line_color(LogKind::Error, false)
    );

    let job_dark = build_log_layout_job(&mixed, font_id, 600.0, true);
    assert_eq!(job_dark.text, full);
    assert_eq!(
        job_dark.sections[0].format.color,
        log_line_color(LogKind::Success, true)
    );
    assert_eq!(
        job_dark.sections[4].format.color,
        log_line_color(LogKind::Info, true)
    );

    for lang in i18n::Language::ALL {
        assert!(!lang.copy_log_label().trim().is_empty());
        assert!(!lang.copied_log_label().trim().is_empty());
        assert_ne!(lang.copy_log_label(), lang.copied_log_label());
    }
}

#[test]
fn format_summary_log_line_reports_conversion_efficiency_and_highlights_savings() {
    let summary = format_summary_log_line(2, 2, 17_600_000, 4_970_000);
    assert_eq!(summary.kind, LogKind::Success);
    assert_eq!(
        summary.text,
        "2 out of 2 successfully converted - Saved 12.63 MB (71.8%)"
    );
    assert_eq!(
        summary.bold_range.as_ref().map(|r| &summary.text[r.clone()]),
        Some("Saved 12.63 MB (71.8%)")
    );

    let partial = format_summary_log_line(1, 3, 5_000_000, 2_000_000);
    assert_eq!(partial.kind, LogKind::Success);
    assert_eq!(
        partial.text,
        "1 out of 3 successfully converted - Saved 3.00 MB (60.0%)"
    );

    let zero = format_summary_log_line(0, 2, 0, 0);
    assert_eq!(zero.kind, LogKind::Error);
    assert_eq!(
        zero.text,
        "0 out of 2 successfully converted - Saved 0.00 MB (0.0%)"
    );

    let font_id = FontId::new(12.0, FontFamily::Proportional);
    let job = build_log_layout_job(&[summary], font_id.clone(), 600.0, false);
    assert_eq!(job.sections.len(), 2);
    assert_eq!(job.sections[0].format.font_id, font_id);
    assert_eq!(
        job.sections[1].format.font_id,
        FontId::new(12.0, FontFamily::Name("BitterBold".into()))
    );
    assert_eq!(
        &job.text[job.sections[1].byte_range.clone()],
        "Saved 12.63 MB (71.8%)"
    );
}
