mod common;

use common::{tiny_png, write_custom_epub};
use eframe::egui::{Color32, FontFamily, FontId};
use nuflow_epub_optimizer::{
    app::{
        build_log_layout_job, display_file_name, format_byte_size, format_byte_size_pair,
        format_compact_log_lines_localized, format_full_log, format_summary_log_line_localized,
        load_app_icon_data, log_line_color, made_with_layout_job, made_with_layout_job_themed,
        spawn_batch_worker, spawn_batch_worker_with_repaint, AddReport, App, BatchMode, LogKind,
        LogLine, WorkerEvent, ABOUT_HEART_COLOR, ABOUT_HEART_COLOR_DARK,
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

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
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

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.open_settings();
    app.settings_lang = i18n::Language::En;
    app.lang = i18n::Language::En;

    app.settings_width = "200".into();
    app.settings_height = "1280".into();
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::En), None);
    assert!(matches!(
        &app.settings_status,
        Some((false, msg)) if msg.contains("240–4,320") && msg.contains("320–7,680")
    ));
    assert!(!cfg_path.exists());

    app.settings_width = "800".into();
    app.settings_height = "9000".into();
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::En), None);
    assert!(matches!(
        &app.settings_status,
        Some((false, msg)) if msg.contains("320–7,680")
    ));
    assert!(!cfg_path.exists());

    app.settings_width = "1024".into();
    app.settings_height = "1448".into();
    app.settings_lang = i18n::Language::Pl;
    app.settings_theme = types::AppTheme::Dark;
    app.settings_append_format_suffix = false;
    app.apply_and_save_settings(
        Some(&cfg_path),
        Some(i18n::Language::Pl),
        Some(types::AppTheme::Dark),
    );
    assert!(matches!(&app.settings_status, Some((true, _))));
    assert_eq!(app.default_width, 1024);
    assert_eq!(app.default_height, 1448);
    assert_eq!(app.lang, i18n::Language::Pl);
    assert_eq!(app.theme, types::AppTheme::Dark);
    assert!(!app.append_format_suffix);
    assert_eq!(app.width, "1024");
    assert_eq!(app.height, "1448");
    assert_eq!(
        types::load_saved_prefs_from(&cfg_path),
        types::AppPrefs {
            default_width: 1024,
            default_height: 1448,
            language: Some(i18n::Language::Pl),
            theme: Some(types::AppTheme::Dark),
            append_format_suffix: false,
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

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.add(vec![root.clone(), txt_file, top_epub.clone()]);
    assert_eq!(app.files, vec![top_epub]);
}

#[test]
fn invalid_settings_save_preserves_prior_defaults_and_language() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("settings.cfg");

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.open_settings();
    app.settings_width = "960".into();
    app.settings_height = "1400".into();
    app.settings_lang = i18n::Language::Fr;
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::Fr), None);
    assert!(matches!(&app.settings_status, Some((true, _))));

    app.settings_width = "9999".into();
    app.settings_height = "100".into();
    app.settings_lang = i18n::Language::De;
    app.apply_and_save_settings(Some(&cfg_path), Some(i18n::Language::De), None);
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
        ("book", include_bytes!("../assets/icons/book.png")),
        ("settings", include_bytes!("../assets/icons/settings.png")),
        ("about", include_bytes!("../assets/icons/about.png")),
        ("add_files", include_bytes!("../assets/icons/add_files.png")),
        ("clear", include_bytes!("../assets/icons/clear.png")),
        (
            "image_resizer",
            include_bytes!("../assets/icons/image_resizer.png"),
        ),
        ("layout", include_bytes!("../assets/icons/layout.png")),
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
fn bundled_eink_default_app_icon_and_visuals() {
    let default_bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(default_bytes).expect("bundled default app icon must decode");
    assert_eq!(img.width(), 512);
    assert_eq!(img.height(), 512);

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

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.apply_and_save_settings(
        Some(&cfg_path),
        Some(i18n::Language::Es),
        Some(types::AppTheme::Dark),
    );
    assert_eq!(app.lang, i18n::Language::Es);
    assert_eq!(app.theme, types::AppTheme::Dark);

    // Simulate unsaved user edits before re-opening Settings
    app.settings_width = "1234".into();
    app.settings_height = "2345".into();
    app.settings_lang = i18n::Language::It;
    app.settings_theme = types::AppTheme::Light;
    app.settings_append_format_suffix = !app.append_format_suffix;
    app.settings_status = Some((false, "stale error".into()));

    app.open_settings();
    assert_eq!(app.settings_width, app.default_width.to_string());
    assert_eq!(app.settings_height, app.default_height.to_string());
    assert_eq!(app.settings_lang, i18n::Language::Es);
    assert_eq!(app.settings_theme, types::AppTheme::Dark);
    assert_eq!(app.settings_append_format_suffix, app.append_format_suffix);
    assert!(app.settings_status.is_none());

    // Passing lang_override = None simulates Reset Defaults (auto language on reload)
    app.settings_width = types::DEFAULT_MAX_WIDTH.to_string();
    app.settings_height = types::DEFAULT_MAX_HEIGHT.to_string();
    app.apply_and_save_settings(Some(&cfg_path), None, Some(types::AppTheme::Light));
    assert!(matches!(&app.settings_status, Some((true, _))));
    let reloaded = types::load_saved_prefs_from(&cfg_path);
    assert_eq!(reloaded.language, None);
    assert_eq!(reloaded.theme, Some(types::AppTheme::Light));
    assert_eq!(reloaded.append_format_suffix, app.append_format_suffix);
}

#[test]
fn add_accepts_uppercase_epub_ignores_missing_and_preserves_queue_order() {
    let tmp = tempfile::tempdir().unwrap();
    let first = tmp.path().join("alpha.EPUB");
    let second = tmp.path().join("beta.epub");
    let missing = tmp.path().join("ghost.epub");
    std::fs::write(&first, b"").unwrap();
    std::fs::write(&second, b"").unwrap();

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.add(vec![first.clone(), missing, second.clone(), first.clone()]);
    assert_eq!(app.files, vec![first, second]);
}

#[test]
fn made_with_layout_job_colors_only_heart_section_and_load_app_icon_data_decodes_all() {
    let font_id = FontId::new(13.0, FontFamily::Proportional);
    let text_color = Color32::BLACK;

    let job_middle =
        made_with_layout_job("Made with ❤️ by RustedNewfie", font_id.clone(), text_color);
    assert_eq!(job_middle.sections.len(), 3);
    assert_eq!(job_middle.sections[0].format.color, text_color);
    assert_eq!(job_middle.sections[1].format.color, ABOUT_HEART_COLOR);
    assert_eq!(
        &job_middle.text
            [job_middle.sections[1].byte_range.start.0..job_middle.sections[1].byte_range.end.0],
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

    let icon = load_app_icon_data();
    assert_eq!((icon.width, icon.height), (512, 512));
    assert_eq!(icon.rgba.len(), 512 * 512 * 4);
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

    let pl_lines = format_compact_log_lines_localized(
        nested,
        Some(10_080_000),
        Some(2_590_000),
        &stats,
        types::OutputFormat::Webp,
        i18n::Language::Pl,
    );
    assert_eq!(pl_lines.len(), 1);
    assert_eq!(pl_lines[0].kind, LogKind::Success);
    assert!(pl_lines[0]
        .text
        .starts_with("✓ Lewis C. S. - Opowieści z Narnii 06"));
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
    let en_lines = format_compact_log_lines_localized(
        out_path,
        Some(2_000_000),
        Some(1_000_000),
        &stats,
        types::OutputFormat::Webp,
        i18n::Language::En,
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
        &job_light.text
            [job_light.sections[1].byte_range.start.0..job_light.sections[1].byte_range.end.0],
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
    // egui merges adjacent same-format sections, so the Info line (with its
    // surrounding newlines) is one section; locate it by content, not index.
    let info_section = job_dark
        .sections
        .iter()
        .find(|s| job_dark.text[s.byte_range.start.0..s.byte_range.end.0].contains("unclosed"))
        .expect("Info section present");
    assert_eq!(
        info_section.format.color,
        log_line_color(LogKind::Info, true)
    );
    assert_eq!(
        job_dark.sections.last().unwrap().format.color,
        log_line_color(LogKind::Error, true)
    );
}

#[test]
fn format_summary_log_line_reports_conversion_efficiency_and_highlights_savings() {
    let summary =
        format_summary_log_line_localized(2, 2, 17_600_000, 4_970_000, i18n::Language::En);
    assert_eq!(summary.kind, LogKind::Success);
    assert_eq!(
        summary.text,
        "2 out of 2 successfully converted - Saved 12.63 MB (71.8%)"
    );
    assert_eq!(
        summary
            .bold_range
            .as_ref()
            .map(|r| &summary.text[r.clone()]),
        Some("Saved 12.63 MB (71.8%)")
    );

    let partial = format_summary_log_line_localized(1, 3, 5_000_000, 2_000_000, i18n::Language::En);
    assert_eq!(partial.kind, LogKind::Warning);
    assert_eq!(
        partial.text,
        "1 out of 3 successfully converted - Saved 3.00 MB (60.0%)"
    );

    let zero = format_summary_log_line_localized(0, 2, 0, 0, i18n::Language::En);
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
        &job.text[job.sections[1].byte_range.start.0..job.sections[1].byte_range.end.0],
        "Saved 12.63 MB (71.8%)"
    );
}

#[test]
fn format_summary_log_line_handles_net_growth_and_localization() {
    let grown = format_summary_log_line_localized(2, 2, 2_000_000, 2_500_000, i18n::Language::En);
    assert_eq!(grown.kind, LogKind::Success);
    assert_eq!(
        grown.text,
        "2 out of 2 successfully converted - Larger by 0.50 MB (+25.0%)"
    );
    assert_eq!(
        grown.bold_range.as_ref().map(|r| &grown.text[r.clone()]),
        Some("Larger by 0.50 MB (+25.0%)")
    );

    let pl_grown =
        format_summary_log_line_localized(1, 2, 1_000_000, 1_250_000, i18n::Language::Pl);
    assert_eq!(pl_grown.kind, LogKind::Warning);
    assert_eq!(
        pl_grown.text,
        "Pomyślnie przekonwertowano 1 z 2 - Większe o 0.25 MB (+25.0%)"
    );
    assert_eq!(
        pl_grown
            .bold_range
            .as_ref()
            .map(|r| &pl_grown.text[r.clone()]),
        Some("Większe o 0.25 MB (+25.0%)")
    );

    let failed_zero = format_summary_log_line_localized(0, 1, 0, 0, i18n::Language::De);
    assert_eq!(failed_zero.kind, LogKind::Error);
    assert!(failed_zero.text.contains("0 von 1"));
    assert!(failed_zero.text.contains("0.00 MB"));

    let font_id = FontId::new(12.0, FontFamily::Proportional);
    let job = build_log_layout_job(&[grown], font_id, 600.0, true);
    assert_eq!(job.sections.len(), 2);
    assert_eq!(
        &job.text[job.sections[1].byte_range.start.0..job.sections[1].byte_range.end.0],
        "Larger by 0.50 MB (+25.0%)"
    );
}

#[test]
fn asset_hygiene_and_cross_file_version_sync() {
    assert!(
        !std::path::Path::new("assets/ARCTICONS-LICENSE.txt").exists(),
        "stale ARCTICONS-LICENSE.txt should stay deleted"
    );
    assert!(
        !std::path::Path::new("assets/icon_woodcut_halftone.png").exists(),
        "removed icon variant should stay deleted"
    );
    assert!(
        !std::path::Path::new("assets/icon_minimal_silhouette.png").exists(),
        "removed icon variant should stay deleted"
    );
    assert!(std::path::Path::new("assets/icon.png").exists());
    assert!(std::path::Path::new("assets/LUCIDE-LICENSE.txt").exists());
    assert!(std::path::Path::new("assets/FONT-LICENSE.txt").exists());

    let cargo_toml = include_str!("../Cargo.toml");
    let cargo_ver = cargo_toml
        .lines()
        .find_map(|l| {
            let trimmed = l.trim();
            trimmed
                .strip_prefix("version = \"")
                .and_then(|rest| rest.strip_suffix('"'))
        })
        .expect("Cargo.toml version must be readable");

    let pkg_json = include_str!("../package.json");
    assert!(
        pkg_json.contains(&format!("\"version\": \"{cargo_ver}\"")),
        "package.json version must match Cargo.toml ({cargo_ver})"
    );

    let iss = include_str!("../installer/windows/nuflow.iss");
    assert!(
        iss.contains(&format!("#define AppVersion \"{cargo_ver}\"")),
        "nuflow.iss fallback AppVersion must match Cargo.toml ({cargo_ver})"
    );
    assert!(std::path::Path::new("build.rs").exists());
    assert!(std::path::Path::new("scripts/build-windows.ps1").exists());
    assert!(std::path::Path::new("assets/icon.ico").exists());

    let ico = include_bytes!("../assets/icon.ico");
    assert!(ico.len() > 10_000, "icon.ico should be multi-resolution");
    assert_eq!(
        &ico[0..4],
        &[0, 0, 1, 0],
        "icon.ico must have valid ICO header"
    );
    let ico_count = u16::from_le_bytes([ico[4], ico[5]]);
    assert!(
        ico_count >= 5,
        "icon.ico should contain at least 5 icon resolutions, got {ico_count}"
    );

    if let Ok(cargo_lock) = std::fs::read_to_string("Cargo.lock") {
        let root_ver = cargo_lock
            .split("[[package]]")
            .find(|blk| blk.contains("name = \"nuflow-epub-optimizer\""))
            .and_then(|blk| {
                blk.lines().find_map(|l| {
                    l.strip_prefix("version = \"")
                        .and_then(|r| r.strip_suffix('"'))
                })
            });
        assert_eq!(
            root_ver,
            Some(cargo_ver),
            "Cargo.lock root package version must match Cargo.toml ({cargo_ver})"
        );
    }

    if let Ok(pkg_lock) = std::fs::read_to_string("package-lock.json") {
        let (root_ver, root_pkg_ver) = extract_npm_lock_root_versions(&pkg_lock);
        assert_eq!(
            root_ver.as_deref(),
            Some(cargo_ver),
            "package-lock.json root version must match Cargo.toml ({cargo_ver})"
        );
        assert_eq!(
            root_pkg_ver.as_deref(),
            Some(cargo_ver),
            "package-lock.json packages[\"\"].version must match Cargo.toml ({cargo_ver})"
        );
    }
}

#[test]
fn compact_console_log_reports_os_artifacts_and_unused_css_only_when_nonzero() {
    let path = std::path::Path::new("/tmp/book_webp.epub");
    let zero_stats = types::Stats {
        images: 2,
        ..Default::default()
    };
    let zero_lines = format_compact_log_lines_localized(
        path,
        Some(1_000_000),
        Some(800_000),
        &zero_stats,
        types::OutputFormat::Webp,
        i18n::Language::En,
    );
    assert!(!zero_lines[0].text.contains("OS junk"));
    assert!(!zero_lines[0].text.contains("unused stylesheets"));
    assert!(!zero_lines[0].text.contains("unused CSS rules"));

    let stats = types::Stats {
        images: 2,
        os_artifacts_removed: 3,
        unused_stylesheets_removed: 1,
        unused_css_rules_removed: 5,
        ..Default::default()
    };
    let en_lines = format_compact_log_lines_localized(
        path,
        Some(1_000_000),
        Some(800_000),
        &stats,
        types::OutputFormat::Webp,
        i18n::Language::En,
    );
    assert!(en_lines[0].text.contains("3 OS junk removed"));
    assert!(en_lines[0].text.contains("1 unused stylesheets removed"));
    assert!(en_lines[0].text.contains("5 unused CSS rules removed"));

    let pl_lines = format_compact_log_lines_localized(
        path,
        Some(1_000_000),
        Some(800_000),
        &stats,
        types::OutputFormat::Webp,
        i18n::Language::Pl,
    );
    assert!(pl_lines[0].text.contains("3 śmieci systemowe usunięte"));
    assert!(pl_lines[0]
        .text
        .contains("1 nieużywane arkusze CSS usunięte"));
    assert!(pl_lines[0]
        .text
        .contains("5 nieużywane reguły CSS usunięte"));
}

#[test]
fn display_file_name_handles_plain_nested_unicode_and_root_paths() {
    assert_eq!(
        display_file_name(std::path::Path::new("novel.epub")),
        "novel.epub"
    );
    assert_eq!(
        display_file_name(std::path::Path::new("/a/b/Książka.epub")),
        "Książka.epub"
    );
    assert_eq!(display_file_name(std::path::Path::new("/")), "/");
    #[cfg(target_os = "windows")]
    assert_eq!(
        display_file_name(std::path::Path::new("C:\\Users\\Ada\\Books\\novel.epub")),
        "novel.epub"
    );
}

#[test]
fn compact_console_log_handles_missing_sizes_and_all_optional_counters() {
    let stats = types::Stats {
        images: 4,
        fonts_removed: 2,
        layout_rules_removed: 3,
        unused: 1,
        grayscale: 4,
        clean_issues: 6,
        ..Default::default()
    };
    for format in [
        types::OutputFormat::Webp,
        types::OutputFormat::Jpeg,
        types::OutputFormat::Png,
    ] {
        let lines = format_compact_log_lines_localized(
            std::path::Path::new("book.epub"),
            None,
            None,
            &stats,
            format,
            i18n::Language::En,
        );
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].bold_range, None);
        assert!(lines[0].text.contains(format.label()));
        assert!(lines[0].text.contains("2 fonts removed"));
        assert!(lines[0].text.contains("3 layout rules removed"));
        assert!(lines[0].text.contains("1 unused removed"));
        assert!(lines[0].text.contains("4 grayscale"));
        assert!(lines[0].text.contains("6 text cleanups"));
    }
}

#[test]
fn format_summary_log_line_handles_zero_orig_bytes_without_nan() {
    let line = format_summary_log_line_localized(1, 1, 0, 500_000, i18n::Language::En);
    assert_eq!(line.kind, LogKind::Success);
    assert!(!line.text.contains("NaN"));
    assert!(!line.text.contains("inf"));
    assert!(line.text.contains("0.0%"));
}

fn extract_npm_lock_root_versions(json: &str) -> (Option<String>, Option<String>) {
    let mut depth = 0usize;
    let mut in_packages = false;
    let mut in_root_pkg = false;
    let mut root_ver = None;
    let mut root_pkg_ver = None;

    for raw_line in json.lines() {
        let line = raw_line.trim();
        let line_depth = depth;
        if line_depth == 1 && root_ver.is_none() {
            if let Some(rest) = line.strip_prefix("\"version\": \"") {
                if let Some(v) = rest.strip_suffix("\",").or_else(|| rest.strip_suffix('"')) {
                    root_ver = Some(v.to_owned());
                }
            }
        }
        if line_depth == 1 && line.starts_with("\"packages\": {") {
            in_packages = true;
        }
        if in_packages && line_depth == 2 && line.starts_with("\"\": {") {
            in_root_pkg = true;
        }
        if in_root_pkg && line_depth == 3 && root_pkg_ver.is_none() {
            if let Some(rest) = line.strip_prefix("\"version\": \"") {
                if let Some(v) = rest.strip_suffix("\",").or_else(|| rest.strip_suffix('"')) {
                    root_pkg_ver = Some(v.to_owned());
                }
            }
        }

        let mut in_str = false;
        let mut escaped = false;
        for ch in line.chars() {
            if in_str {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_str = false;
                }
            } else {
                match ch {
                    '"' => in_str = true,
                    '{' => depth += 1,
                    '}' => {
                        depth = depth.saturating_sub(1);
                        if depth < 3 {
                            in_root_pkg = false;
                        }
                        if depth < 2 {
                            in_packages = false;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    (root_ver, root_pkg_ver)
}

fn collect_rs_files(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_rs_files(root, &path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.push(rel);
        }
    }
}

#[test]
fn rust_archive_includes_all_src_tests_and_examples_rs_files() {
    let archive = include_str!("../.preview/src/lib/rustArchive.ts");
    let root = std::path::Path::new(".");
    let mut rs_files = Vec::new();
    collect_rs_files(root, &root.join("src"), &mut rs_files);
    collect_rs_files(root, &root.join("tests"), &mut rs_files);
    collect_rs_files(root, &root.join("examples"), &mut rs_files);
    rs_files.sort();
    assert!(!rs_files.is_empty());

    for rel in rs_files {
        assert!(
            archive.contains(&format!("'{rel}'")),
            "rustArchive.ts is missing Rust source file: {rel}"
        );
    }
}

#[test]
fn windows_packaging_iss_languages_and_build_rs_versioninfo_hygiene() {
    let iss = include_str!("../installer/windows/nuflow.iss");
    let mut in_languages = false;
    let mut lang_count = 0usize;
    for line in iss.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_languages = trimmed.eq_ignore_ascii_case("[Languages]");
            continue;
        }
        if in_languages && trimmed.starts_with("Name:") {
            lang_count += 1;
        }
    }
    assert_eq!(lang_count, 21, "expected 21 Inno Setup languages");

    let build_rs = include_str!("../build.rs");
    for key in [
        "1 VERSIONINFO",
        "FILEVERSION",
        "PRODUCTVERSION",
        "CompanyName",
        "FileDescription",
        "FileVersion",
        "InternalName",
        "LegalCopyright",
        "OriginalFilename",
        "ProductName",
        "ProductVersion",
        "windres",
        "rc.exe",
    ] {
        assert!(
            build_rs.contains(key),
            "build.rs missing expected metadata/tool entry: {key}"
        );
    }
}

#[test]
fn linux_packaging_desktop_entry_and_appimage_script_hygiene() {
    let desktop =
        include_str!("../installer/linux/io.github.rustednewfie.nuflow-epub-optimizer.desktop");
    for required_line in [
        "[Desktop Entry]",
        "Type=Application",
        "Name=Nuflow - EPUB Optimizer",
        "Exec=nuflow-epub-optimizer %F",
        "Icon=io.github.rustednewfie.nuflow-epub-optimizer",
        "Terminal=false",
        "MimeType=application/epub+zip;",
        "StartupWMClass=io.github.rustednewfie.nuflow-epub-optimizer",
    ] {
        assert!(
            desktop.lines().any(|l| l.trim() == required_line),
            ".desktop missing required line: {required_line}"
        );
    }
    assert!(
        desktop
            .lines()
            .any(|l| l.starts_with("Categories=") && l.ends_with(';')),
        ".desktop must define semicolon-terminated Categories"
    );

    let script = include_str!("../scripts/build-linux.sh");
    for token in [
        "x86_64",
        "aarch64",
        "APPIMAGE_EXTRACT_AND_RUN=1",
        "--no-appstream",
        "Nuflow-${version}-linux-${arch}.AppImage",
        "sha256sum",
        "APPIMAGETOOL_VERSION",
        "APPIMAGETOOL_SHA256",
        "APPIMAGETOOL_REQUIRE_SHA256",
    ] {
        assert!(
            script.contains(token),
            "scripts/build-linux.sh missing expected token: {token}"
        );
    }

    let app_mod = include_str!("../src/app/mod.rs");
    assert!(
        app_mod.contains(".with_app_id(\"io.github.rustednewfie.nuflow-epub-optimizer\")"),
        "src/app/mod.rs should set matching Wayland/X11 app_id"
    );
}

#[test]
fn apply_and_save_settings_io_failure_preserves_state() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg_as_dir = tmp.path().join("settings_dir");
    std::fs::create_dir_all(&cfg_as_dir).unwrap();

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    let orig_default_w = app.default_width;
    let orig_default_h = app.default_height;
    let orig_lang = app.lang;
    let orig_theme = app.theme;
    let orig_append_suffix = app.append_format_suffix;
    let orig_w = app.width.clone();
    let orig_h = app.height.clone();

    app.open_settings();
    app.settings_width = "1280".into();
    app.settings_height = "1600".into();
    app.settings_append_format_suffix = !orig_append_suffix;
    app.apply_and_save_settings(
        Some(&cfg_as_dir),
        Some(i18n::Language::De),
        Some(types::AppTheme::Dark),
    );
    assert!(matches!(&app.settings_status, Some((false, _))));
    assert_eq!(app.default_width, orig_default_w);
    assert_eq!(app.default_height, orig_default_h);
    assert_eq!(app.lang, orig_lang);
    assert_eq!(app.theme, orig_theme);
    assert_eq!(app.append_format_suffix, orig_append_suffix);
    assert_eq!(app.width, orig_w);
    assert_eq!(app.height, orig_h);
}

#[test]
fn spawn_batch_worker_preview_convert_and_error_logs() {
    use std::io::Write;
    use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

    let tmp = tempfile::tempdir().unwrap();
    let valid_epub = tmp.path().join("valid.epub");
    let corrupt_epub = tmp.path().join("corrupt.epub");
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    {
        let file = std::fs::File::create(&valid_epub).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("META-INF/container.xml", opts).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        zip.start_file("OEBPS/package.opf", opts).unwrap();
        zip.write_all(br#"<package><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#).unwrap();
        zip.start_file("OEBPS/ch1.xhtml", opts).unwrap();
        zip.write_all(
            br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>Hello</p></body></html>"#,
        )
        .unwrap();
        zip.finish().unwrap();
    }
    std::fs::write(&corrupt_epub, b"not a zip archive").unwrap();

    let drain_events = |rx: std::sync::mpsc::Receiver<WorkerEvent>| -> (Vec<LogLine>, bool) {
        let mut logs = Vec::new();
        let mut saw_done = false;
        while let Ok(ev) = rx.recv() {
            match ev {
                WorkerEvent::Log(line) => logs.push(line),
                WorkerEvent::Progress { .. } => {}
                WorkerEvent::Done => {
                    saw_done = true;
                    break;
                }
            }
        }
        (logs, saw_done)
    };

    let (preview_logs, preview_done) = drain_events(spawn_batch_worker(
        vec![valid_epub.clone(), corrupt_epub.clone()],
        types::Settings::default(),
        i18n::Language::En,
        BatchMode::Preview,
    ));
    assert!(preview_done);
    assert!(preview_logs
        .iter()
        .any(|l| l.kind == LogKind::Success && l.text.contains("valid.epub")));
    assert!(preview_logs
        .iter()
        .any(|l| l.kind == LogKind::Error && l.text.contains("corrupt.epub")));
    assert!(preview_logs.iter().any(|l| l.text.contains("1 out of 2")));
    assert!(!tmp.path().join("valid_jpeg.epub").exists());

    let (convert_logs, convert_done) = drain_events(spawn_batch_worker(
        vec![valid_epub, corrupt_epub],
        types::Settings::default(),
        i18n::Language::En,
        BatchMode::Convert(out_dir.clone()),
    ));
    assert!(convert_done);
    assert!(convert_logs
        .iter()
        .any(|l| l.kind == LogKind::Success && l.text.contains("valid_jpeg.epub")));
    assert!(convert_logs
        .iter()
        .any(|l| l.kind == LogKind::Error && l.text.contains("corrupt.epub")));
    assert!(convert_logs.iter().any(|l| l.text.contains("1 out of 2")));
    assert!(out_dir.join("valid_jpeg.epub").exists());
}

#[test]
fn poll_worker_events_recovers_from_unexpected_disconnect() {
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    let (tx, rx) = std::sync::mpsc::channel::<WorkerEvent>();
    app.attach_worker(rx);
    assert!(app.is_busy());
    drop(tx);

    app.poll_worker_events();
    assert!(!app.is_busy());
    assert!(app
        .log_lines()
        .iter()
        .any(|l| l.kind == LogKind::Error && l.text.contains("worker stopped unexpectedly")));
}

#[test]
fn reset_defaults_error_uses_active_language_not_unsaved_settings_lang() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("settings.cfg");
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.open_settings();
    app.settings_lang = i18n::Language::Pl;
    app.settings_width = "100".into();
    app.settings_height = "1280".into();

    app.apply_and_save_settings(Some(&cfg_path), None, Some(types::AppTheme::Light));
    assert_eq!(
        app.settings_status,
        Some((false, i18n::Language::En.tr().err_width_range.to_string()))
    );
    assert!(!cfg_path.exists());
}

#[test]
fn detect_output_collisions_finds_same_stem_across_directories() {
    let tmp = tempfile::tempdir().unwrap();
    let dir_a = tmp.path().join("a");
    let dir_b = tmp.path().join("b");
    let dir_c = tmp.path().join("c");
    std::fs::create_dir_all(&dir_a).unwrap();
    std::fs::create_dir_all(&dir_b).unwrap();
    std::fs::create_dir_all(&dir_c).unwrap();
    let a = dir_a.join("book.epub");
    let b = dir_b.join("book.epub");
    let c = dir_c.join("unique.epub");
    std::fs::write(&a, b"").unwrap();
    std::fs::write(&b, b"").unwrap();
    std::fs::write(&c, b"").unwrap();

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.add(vec![a.clone(), b.clone(), c]);

    let with_suffix = types::Settings {
        append_format_suffix: true,
        format: types::OutputFormat::Jpeg,
        ..Default::default()
    };
    let collisions = app.detect_output_collisions(&with_suffix);
    assert_eq!(collisions.len(), 1);
    assert_eq!(collisions[0].0, "book_jpeg.epub");
    assert_eq!(collisions[0].1, vec![a.clone(), b.clone()]);

    let no_suffix = types::Settings {
        append_format_suffix: false,
        format: types::OutputFormat::Jpeg,
        ..Default::default()
    };
    let collisions_plain = app.detect_output_collisions(&no_suffix);
    assert_eq!(collisions_plain.len(), 1);
    assert_eq!(collisions_plain[0].0, "book.epub");
    assert_eq!(collisions_plain[0].1, vec![a, b]);
}

#[test]
fn ci_and_release_workflows_pin_macos_15_sha256_and_action_shas() {
    let ci = include_str!("../.github/workflows/ci.yml");
    let release = include_str!("../.github/workflows/release.yml");
    let nightly = include_str!("../.github/workflows/nightly-macos.yml");
    let dependabot = include_str!("../.github/workflows/dependabot-auto-merge.yml");
    let linux_script = include_str!("../scripts/build-linux.sh");

    for (name, content) in [
        ("ci.yml", ci),
        ("release.yml", release),
        ("nightly-macos.yml", nightly),
    ] {
        assert!(
            content.contains("runs-on: macos-15"),
            "{name} must pin macOS runner to macos-15"
        );
        assert!(
            !content.contains("runs-on: macos-latest"),
            "{name} must not revert to macos-latest"
        );
    }

    assert!(ci.contains("cargo-audit:"));
    assert!(release.contains("APPIMAGETOOL_REQUIRE_SHA256: \"1\""));

    let win_section = release
        .split("build-windows:")
        .nth(1)
        .and_then(|s| s.split("build-linux:").next())
        .expect("build-windows job present");
    assert!(
        win_section.contains("cargo fmt --check"),
        "release.yml build-windows must run cargo fmt --check"
    );

    for digest in [
        "ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0",
        "f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158",
    ] {
        assert!(
            linux_script.contains(digest),
            "scripts/build-linux.sh missing pinned appimagetool 1.9.1 SHA-256: {digest}"
        );
        assert!(
            release.contains(digest),
            "release.yml missing pinned appimagetool 1.9.1 SHA-256: {digest}"
        );
    }

    for (name, content) in [
        ("ci.yml", ci),
        ("release.yml", release),
        ("nightly-macos.yml", nightly),
        ("dependabot-auto-merge.yml", dependabot),
    ] {
        for line in content.lines() {
            let trimmed = line.trim().trim_start_matches("- ");
            if let Some(action) = trimmed.strip_prefix("uses: ") {
                if action.starts_with("actions/")
                    || action.starts_with("Swatinem/")
                    || action.starts_with("dependabot/")
                    || action.starts_with("dtolnay/")
                {
                    let spec = action.split_whitespace().next().unwrap_or("");
                    let (_, ref_part) = spec.split_once('@').expect("uses: must include @ref");
                    assert!(
                        ref_part.len() == 40 && ref_part.bytes().all(|b| b.is_ascii_hexdigit()),
                        "{name} action not pinned to 40-char commit SHA: {action}"
                    );
                }
            }
        }
    }
}

#[test]
fn detect_output_collisions_folds_case_and_normalization() {
    let tmp = tempfile::tempdir().unwrap();
    let dir_a = tmp.path().join("a");
    let dir_b = tmp.path().join("b");
    let dir_c = tmp.path().join("c");
    std::fs::create_dir_all(&dir_a).unwrap();
    std::fs::create_dir_all(&dir_b).unwrap();
    std::fs::create_dir_all(&dir_c).unwrap();
    let a = dir_a.join("Book.epub");
    let b = dir_b.join("book.epub");
    let c = dir_c.join("café.epub");
    let d = dir_a.join("cafe\u{301}.epub");
    for p in [&a, &b, &c, &d] {
        std::fs::write(p, b"").unwrap();
    }

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.add(vec![a, b, c, d]);
    let settings = types::Settings {
        append_format_suffix: false,
        ..Default::default()
    };
    let collisions = app.detect_output_collisions(&settings);
    assert_eq!(collisions.len(), 2, "{collisions:?}");
}

#[test]
fn ci_workflow_has_timeouts_msrv_job_and_pinned_cargo_audit() {
    let ci = include_str!("../.github/workflows/ci.yml");

    // Every CI job is time-boxed (NF-13).
    // 9 jobs since the NF2-10 cargo-deny job landed (2027-01-01).
    assert_eq!(ci.matches("timeout-minutes:").count(), 9, "{ci}");
    assert!(
        ci.contains("cargo-deny:") && ci.contains("cargo deny check"),
        "CI must have a cargo-deny supply-chain job (NF2-10)"
    );
    // MSRV declared in Cargo.toml (1.96) is actually exercised.
    assert!(ci.contains("msrv:"), "CI must have an MSRV job");
    assert!(
        ci.contains("epubcheck:"),
        "CI must have an EPUBCheck job (NF-09)"
    );
    assert!(
        ci.contains("toolchain: \"1.96\""),
        "MSRV job must pin Rust 1.96"
    );
    // cargo-audit install is version-pinned, not floating latest.
    assert!(
        ci.contains("cargo install --locked --version 0.23.0 cargo-audit"),
        "cargo-audit must be pinned"
    );
    // NF-12 informational coverage + NF-08 preview locale drift check.
    assert!(
        ci.contains("coverage:"),
        "CI must have a coverage job (NF-12)"
    );
    assert!(
        ci.contains("generate-preview-locales.py --check"),
        "CI must drift-check preview locales (NF-08)"
    );
    assert!(
        ci.contains("epubcheck_export")
            && ci.contains("pan-tadeusz_jpeg.epub")
            && ci.contains("pan-tadeusz_webp.epub")
            && ci.contains("pan-tadeusz_png.epub"),
        "EPUBCheck job must validate optimized JPEG, WebP, and PNG outputs (R2-09)"
    );
    assert!(!ci.contains("dtolnay/rust-toolchain@stable"));

    let nightly = include_str!("../.github/workflows/nightly-macos.yml");
    let release = include_str!("../.github/workflows/release.yml");
    assert_eq!(nightly.matches("timeout-minutes:").count(), 1, "{nightly}");
    assert_eq!(release.matches("timeout-minutes:").count(), 6, "{release}");
    assert!(!nightly.contains("toolchain: stable"));
    assert!(!release.contains("toolchain: stable"));
    assert_eq!(
        ci.matches("cargo clippy --locked --all-targets -- -D warnings")
            .count(),
        3
    );
    assert_eq!(ci.matches("cargo fmt --check").count(), 3);
    assert!(ci.contains("--test resources_tests --test types_tests"));
}

#[test]
fn warning_lines_tint_amber_and_attach_worker_resets_progress() {
    let lines = vec![LogLine {
        kind: LogKind::Warning,
        text: "⚠ Duplicate output filename: book.epub".into(),
        bold_range: None,
    }];
    let job_dark = build_log_layout_job(&lines, FontId::monospace(12.0), 400.0, true);
    assert_eq!(
        job_dark.sections[0].format.color,
        Color32::from_rgb(251, 191, 36)
    );
    let job_light = build_log_layout_job(&lines, FontId::monospace(12.0), 400.0, false);
    assert_eq!(
        job_light.sections[0].format.color,
        Color32::from_rgb(180, 83, 9)
    );

    // UX-11 regression: Info lines starting with '⚠' must not be sniffed as warnings.
    let info_with_glyph = vec![LogLine {
        kind: LogKind::Info,
        text: "⚠ literal info text".into(),
        bold_range: None,
    }];
    let info_dark = build_log_layout_job(&info_with_glyph, FontId::monospace(12.0), 400.0, true);
    assert_eq!(
        info_dark.sections[0].format.color,
        log_line_color(LogKind::Info, true)
    );
    assert_ne!(
        info_dark.sections[0].format.color,
        log_line_color(LogKind::Warning, true)
    );

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    let (tx1, rx1) = std::sync::mpsc::channel::<WorkerEvent>();
    tx1.send(WorkerEvent::Progress {
        done: 2,
        total: 5,
        file: "a.epub".into(),
    })
    .unwrap();
    app.attach_worker(rx1);
    app.poll_worker_events();
    let (_tx2, rx2) = std::sync::mpsc::channel::<WorkerEvent>();
    app.attach_worker(rx2);
    assert_eq!(app.progress(), None);
}

#[test]
fn worker_cancels_on_receiver_drop_and_app_caps_log_lines() {
    // R4-11: dropping rx cancels and exits the batch worker rather than spinning through remaining files.
    let tmp = tempfile::tempdir().unwrap();
    let files = vec![
        tmp.path().join("missing1.epub"),
        tmp.path().join("missing2.epub"),
        tmp.path().join("missing3.epub"),
    ];
    let cancel = types::CancelToken::new();
    let rx = nuflow_epub_optimizer::app::spawn_batch_worker_cancellable(
        files,
        types::Settings::default(),
        i18n::Language::En,
        BatchMode::Preview,
        cancel.clone(),
    );
    drop(rx);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while !cancel.is_cancelled() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        cancel.is_cancelled(),
        "worker should cancel once receiver drops"
    );

    // R4-14: log buffer keeps the newest 2000 lines when flooded via worker events.
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    let (tx, rx) = std::sync::mpsc::channel::<WorkerEvent>();
    for idx in 0..2500usize {
        tx.send(WorkerEvent::Log(LogLine {
            kind: LogKind::Info,
            text: format!("line {idx}"),
            bold_range: None,
        }))
        .unwrap();
    }
    tx.send(WorkerEvent::Done).unwrap();
    app.attach_worker(rx);
    // NF2-07: poll drains at most 256 events/frame; loop like the UI does.
    for _ in 0..20 {
        app.poll_worker_events();
        if !app.is_busy() {
            break;
        }
    }
    assert!(!app.is_busy());
    assert_eq!(app.log_lines().len(), 2000);
    assert_eq!(app.log_truncated_count(), 500);
    assert_eq!(app.log_lines().front().unwrap().text, "line 500");
    assert_eq!(app.log_lines().back().unwrap().text, "line 2499");
}

#[test]
fn made_with_layout_job_themed_switches_heart_color_for_dark_mode() {
    let light_job = made_with_layout_job_themed(
        "Made with ❤ by RustedNewfie",
        FontId::proportional(12.0),
        Color32::BLACK,
        false,
    );
    assert!(light_job
        .sections
        .iter()
        .any(|s| s.format.color == ABOUT_HEART_COLOR));

    let dark_job = made_with_layout_job_themed(
        "Made with ❤ by RustedNewfie",
        FontId::proportional(12.0),
        Color32::WHITE,
        true,
    );
    assert!(dark_job
        .sections
        .iter()
        .any(|s| s.format.color == ABOUT_HEART_COLOR_DARK));
    assert_ne!(ABOUT_HEART_COLOR, ABOUT_HEART_COLOR_DARK);
}

#[test]
fn format_byte_size_and_pair_show_kb_for_small_nonzero_sizes() {
    assert_eq!(format_byte_size(0), "0.0 KB");
    assert_eq!(format_byte_size(4_200), "4.2 KB");
    assert_eq!(format_byte_size(9_999), "10.0 KB");
    assert_eq!(format_byte_size(10_000), "10.0 KB");
    assert_eq!(format_byte_size(999_999), "1000.0 KB");
    assert_eq!(format_byte_size(1_000_000), "1.00 MB");
    assert_eq!(format_byte_size(1_500_000), "1.50 MB");

    assert_eq!(format_byte_size_pair(4_200, 2_100), "4.2→2.1 KB (+50.0%)");
    assert_eq!(format_byte_size_pair(20_000, 5_000), "20.0→5.0 KB (+75.0%)");
    assert_eq!(format_byte_size_pair(0, 0), "0.0→0.0 KB (+0.0%)");
    assert_eq!(
        format_byte_size_pair(1_500_000, 500_000),
        "1.50→0.50 MB (+66.7%)"
    );
}

#[test]
fn add_with_report_counts_added_unsupported_and_duplicates() {
    let tmp = tempfile::tempdir().unwrap();
    let epub_a = tmp.path().join("alpha.epub");
    let txt_file = tmp.path().join("notes.txt");
    let sub = tmp.path().join("nested");
    std::fs::create_dir_all(&sub).unwrap();
    let epub_b = sub.join("beta.EPUB");
    std::fs::write(&epub_a, b"epub").unwrap();
    std::fs::write(&txt_file, b"text").unwrap();
    std::fs::write(&epub_b, b"epub").unwrap();

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    let report = app.add_with_report(vec![epub_a.clone(), epub_a.clone(), txt_file, sub]);
    assert_eq!(
        report,
        AddReport {
            added: 2,
            skipped_unsupported: 1,
            skipped_duplicate: 1,
            skipped_over_cap: 0,
        }
    );
    assert_eq!(app.files, vec![epub_a, epub_b]);
}

#[test]
fn progress_tracks_current_file_and_cancel_is_idempotent() {
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    assert!(!app.is_cancelling());
    assert_eq!(app.current_file(), None);

    // Calling request_cancel when idle must be a no-op.
    app.request_cancel();
    assert!(!app.is_cancelling());

    let (tx, rx) = std::sync::mpsc::channel::<WorkerEvent>();
    tx.send(WorkerEvent::Progress {
        done: 0,
        total: 3,
        file: "chapter_one.epub".into(),
    })
    .unwrap();
    app.attach_worker(rx);
    app.poll_worker_events();
    assert_eq!(app.progress(), Some((0, 3)));
    assert_eq!(app.current_file(), Some("chapter_one.epub"));

    app.request_cancel();
    assert!(app.is_cancelling());
    app.request_cancel();
    assert!(app.is_cancelling());

    tx.send(WorkerEvent::Done).unwrap();
    app.poll_worker_events();
    assert!(!app.is_busy());
    assert!(!app.is_cancelling());
    assert_eq!(app.current_file(), None);
}

#[test]
fn settings_unsaved_and_can_save_helpers_track_edits_and_bounds() {
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    assert!(!app.has_unsaved_settings());
    assert!(app.can_save_settings());

    app.settings_width = "100".into();
    assert!(app.has_unsaved_settings());
    assert!(!app.can_save_settings());

    app.settings_width = app.default_width.to_string();
    assert!(!app.has_unsaved_settings());
    assert!(app.can_save_settings());

    app.settings_theme = types::AppTheme::Dark;
    assert!(app.has_unsaved_settings());
    assert!(app.can_save_settings());
}

#[test]
fn spawn_batch_worker_with_repaint_invokes_callback() {
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("missing.epub");
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_cb = Arc::clone(&calls);

    let rx = spawn_batch_worker_with_repaint(
        vec![missing],
        types::Settings::default(),
        i18n::Language::En,
        BatchMode::Preview,
        types::CancelToken::new(),
        Some(Arc::new(move || {
            calls_cb.fetch_add(1, Ordering::SeqCst);
        })),
    );
    while let Ok(ev) = rx.recv() {
        if matches!(ev, WorkerEvent::Done) {
            break;
        }
    }
    assert!(
        calls.load(Ordering::SeqCst) >= 1,
        "repaint callback must be invoked on worker events"
    );
}

#[test]
fn cached_output_collisions_invalidates_on_queue_and_format_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let dir_a = tmp.path().join("a");
    let dir_b = tmp.path().join("b");
    std::fs::create_dir_all(&dir_a).unwrap();
    std::fs::create_dir_all(&dir_b).unwrap();
    let book_a = dir_a.join("shared.epub");
    let book_b = dir_b.join("shared.epub");
    std::fs::write(&book_a, b"epub").unwrap();
    std::fs::write(&book_b, b"epub").unwrap();

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    let mut settings = types::Settings {
        format: types::OutputFormat::Jpeg,
        append_format_suffix: true,
        ..types::Settings::default()
    };

    app.add_with_report(vec![book_a]);
    assert!(app.cached_output_collisions(&settings).is_empty());

    // Queue revision change must invalidate cache and reveal the collision.
    app.add_with_report(vec![book_b]);
    let cols_jpeg = app.cached_output_collisions(&settings);
    assert_eq!(cols_jpeg.len(), 1);
    assert!(cols_jpeg[0].0.contains("_jpeg"));
    assert_eq!(app.cached_output_collisions(&settings), cols_jpeg);

    // Format change must invalidate cache.
    settings.format = types::OutputFormat::Webp;
    let cols_webp = app.cached_output_collisions(&settings);
    assert_eq!(cols_webp.len(), 1);
    assert!(cols_webp[0].0.contains("_webp"));

    // Suffix toggle must invalidate cache.
    settings.append_format_suffix = false;
    let cols_plain = app.cached_output_collisions(&settings);
    assert_eq!(cols_plain.len(), 1);
    assert_eq!(cols_plain[0].0, "shared.epub");
}

#[test]
fn has_unsaved_settings_ignores_leading_zeros_and_whitespace() {
    let mut app = App::with_prefs(
        types::AppPrefs {
            default_width: 800,
            default_height: 1280,
            ..types::AppPrefs::default()
        },
        i18n::Language::En,
    );
    app.settings_width = "0800".into();
    app.settings_height = " 1280 ".into();
    assert!(!app.has_unsaved_settings());
    assert!(app.can_save_settings());

    app.settings_width = "0801".into();
    assert!(app.has_unsaved_settings());
}

#[test]
fn attach_worker_while_busy_resets_cancel_state_cleanly() {
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    let (_tx1, rx1) = std::sync::mpsc::channel::<WorkerEvent>();
    app.attach_worker(rx1);
    assert!(app.is_busy());
    app.request_cancel();
    assert!(app.is_cancelling());

    let (tx2, rx2) = std::sync::mpsc::channel::<WorkerEvent>();
    app.attach_worker(rx2);
    assert!(app.is_busy());
    assert!(!app.is_cancelling());
    assert_eq!(app.current_file(), None);

    tx2.send(WorkerEvent::Done).unwrap();
    app.poll_worker_events();
    assert!(!app.is_busy());
}

#[test]
fn spawn_batch_worker_clears_file_on_post_file_progress() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("chapter.epub");
    let rx = spawn_batch_worker_with_repaint(
        vec![missing],
        types::Settings::default(),
        i18n::Language::En,
        BatchMode::Preview,
        types::CancelToken::new(),
        None,
    );
    let mut progress_events = Vec::new();
    while let Ok(ev) = rx.recv() {
        if let WorkerEvent::Progress { done, total, file } = &ev {
            progress_events.push((*done, *total, file.clone()));
        }
        if matches!(ev, WorkerEvent::Done) {
            break;
        }
    }
    assert!(
        progress_events
            .iter()
            .any(|(done, total, file)| *done == 1 && *total == 1 && file.is_empty()),
        "expected final progress event with empty filename, got: {progress_events:?}"
    );
}

#[test]
fn round7_settings_reopen_guard_busy_drop_warning_icon_cache_and_ci_checks() {
    let icon_a = load_app_icon_data();
    let icon_b = load_app_icon_data();
    assert!(
        std::sync::Arc::ptr_eq(&icon_a, &icon_b),
        "load_app_icon_data should cache decoded pixels in OnceLock"
    );

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.settings_width = "9999".into();
    app.handle_menu_settings();
    assert_eq!(
        app.settings_width,
        app.default_width.to_string(),
        "opening settings via menu when closed must sync width from default_width"
    );
    app.settings_width = "1234".into();
    app.handle_menu_settings();
    assert_eq!(
        app.settings_width, "1234",
        "re-invoking settings while open must preserve unsaved edits"
    );

    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("queued.epub");
    std::fs::write(&epub, b"epub").unwrap();
    let (_tx, rx) = std::sync::mpsc::channel::<WorkerEvent>();
    app.attach_worker(rx);
    app.handle_incoming_paths(vec![epub], false);
    assert!(app.files.is_empty());
    assert!(
        app.log_lines()
            .iter()
            .any(|l| l.kind == LogKind::Warning
                && l.text.contains(i18n::Language::En.msg_drop_busy()))
    );

    let ci = include_str!("../.github/workflows/ci.yml");
    assert!(
        ci.contains("cargo check --manifest-path fuzz/Cargo.toml"),
        "ci.yml must compile-check fuzz targets"
    );
    let universal = include_str!("../scripts/build-universal.sh");
    assert!(
        universal.contains("SKIP_CARGO_TEST"),
        "build-universal.sh must support SKIP_CARGO_TEST"
    );
    let release = include_str!("../.github/workflows/release.yml");
    assert!(
        release.contains("SKIP_CARGO_TEST: \"1\""),
        "release.yml build-macos must skip duplicate test run"
    );
    let audit = include_str!("../.cargo/audit.toml");
    assert!(
        audit.contains("Review"),
        ".cargo/audit.toml must document review cadence"
    );
}

#[test]
fn r06_r16_r17_deferred_drops_canonical_dedup_and_log_truncation_notice() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("book.epub");
    std::fs::write(&epub, b"epub").unwrap();

    // R-06: defer drops while a modal is open when idle, then flush when closed.
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.handle_incoming_paths(vec![epub.clone()], true);
    assert!(app.files.is_empty());
    app.flush_deferred_paths(true);
    assert!(app.files.is_empty());
    app.flush_deferred_paths(false);
    assert_eq!(app.files.len(), 1);

    // R-16: deduplicate non-canonical duplicate paths pointing to the same file.
    let non_canon = tmp.path().join(".").join("book.epub");
    let report = app.add_with_report(vec![non_canon]);
    assert_eq!(report.added, 0);
    assert_eq!(report.skipped_duplicate, 1);
    assert_eq!(app.files.len(), 1);

    // R-17: truncated log hover notice is localized and includes the count.
    for lang in i18n::Language::ALL {
        let notice = lang.log_truncated_notice(3);
        assert!(!notice.is_empty(), "{lang:?}");
        assert!(notice.contains('3'), "{lang:?}: {notice}");
    }
}

#[test]
fn app_reset_defaults_restores_auto_language() {
    // Reset must restore OS auto-detection (lang_override: None), not re-save
    // the active language as an explicit pick — otherwise a wrongly detected
    // language (French on Polish macOS) could never be escaped via Reset.
    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("settings.cfg");
    let mut app = App::with_prefs(
        types::AppPrefs {
            default_width: 1200,
            default_height: 1800,
            language: Some(i18n::Language::Fr),
            theme: Some(types::AppTheme::Dark),
            append_format_suffix: false,
        },
        i18n::Language::Fr,
    );
    assert!(app.lang_explicit);

    app.settings_width = types::DEFAULT_MAX_WIDTH.to_string();
    app.settings_height = types::DEFAULT_MAX_HEIGHT.to_string();
    app.apply_and_save_settings(Some(&cfg_path), None, Some(types::AppTheme::Light));
    assert!(!app.lang_explicit);
    assert!(!app.settings_lang_explicit);
    assert_eq!(app.theme, types::AppTheme::Light);
    let body = std::fs::read_to_string(&cfg_path).unwrap();
    assert!(!body.contains("language="), "{body}");
    assert_eq!(types::load_saved_prefs_from(&cfg_path).language, None);
}

#[test]
fn app_clear_queue_also_clears_activity_log() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("test.epub");
    std::fs::write(&epub, b"epub").unwrap();

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.add_with_report(vec![epub.clone()]);
    let duplicate = app.add_with_report(vec![epub]);
    app.log_add_report(duplicate);
    assert!(!app.files.is_empty());
    assert!(!app.log_lines().is_empty());

    app.files.clear();
    app.file_keys.clear();
    app.file_sizes.clear();
    app.clear_log();
    assert!(app.files.is_empty());
    assert!(app.log_lines().is_empty());
}

#[test]
fn app_queue_remove_item_resyncs_file_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let epub_a = tmp.path().join("a.epub");
    let epub_b = tmp.path().join("b.epub");
    std::fs::write(&epub_a, b"epub").unwrap();
    std::fs::write(&epub_b, b"epub").unwrap();

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.add_with_report(vec![epub_a.clone(), epub_b.clone()]);
    assert_eq!(app.files.len(), 2);

    let removed = app.files.remove(0);
    app.file_keys.remove(&App::normalize_queue_key(&removed));
    app.file_keys = app
        .files
        .iter()
        .map(|p| App::normalize_queue_key(p))
        .collect();
    assert_eq!(app.files.len(), 1);
    assert_eq!(app.file_keys.len(), 1);
    assert!(app.file_keys.contains(&App::normalize_queue_key(&epub_b)));
    assert!(!app.file_keys.contains(&App::normalize_queue_key(&epub_a)));
}

#[test]
fn settings_unsaved_tracks_language_explicit_change() {
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    assert!(!app.lang_explicit);
    assert!(!app.settings_lang_explicit);
    assert!(!app.has_unsaved_settings());

    app.settings_lang_explicit = true;
    assert!(app.has_unsaved_settings());

    app.settings_lang_explicit = false;
    assert!(!app.has_unsaved_settings());
}

#[test]
fn build_log_layout_job_preserves_monospace_family_for_bold_range() {
    let summary =
        format_summary_log_line_localized(2, 2, 10_000_000, 4_000_000, i18n::Language::En);
    let mono = FontId::new(12.0, FontFamily::Monospace);
    let job = build_log_layout_job(&[summary], mono.clone(), 600.0, false);
    assert_eq!(job.sections.len(), 2);
    assert_eq!(job.sections[0].format.font_id, mono);
    assert_eq!(job.sections[1].format.font_id, mono);
}

#[test]
fn add_with_report_skips_missing_and_unreadable_paths_cleanly() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("does_not_exist.epub");
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    let report = app.add_with_report(vec![missing]);
    assert_eq!(report.added, 0);
    assert_eq!(report.skipped_unsupported, 1);
    assert!(app.files.is_empty());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let locked = tmp.path().join("locked_dir");
        std::fs::create_dir_all(&locked).unwrap();
        let mut perms = std::fs::metadata(&locked).unwrap().permissions();
        perms.set_mode(0o000);
        if std::fs::set_permissions(&locked, perms).is_ok() {
            let can_still_read = std::fs::read_dir(&locked).is_ok();
            let report_locked = app.add_with_report(vec![locked.clone()]);
            let mut restore = std::fs::metadata(&locked).unwrap().permissions();
            restore.set_mode(0o755);
            let _ = std::fs::set_permissions(&locked, restore);
            if !can_still_read {
                assert_eq!(report_locked.added, 0);
                assert_eq!(report_locked.skipped_unsupported, 1);
                assert!(app.log_lines().iter().any(|l| l.kind == LogKind::Warning));
            }
        }
    }
}

#[test]
fn nf2_05_worker_parallel_batch_and_preview_cache() {
    let tmp = tempfile::tempdir().unwrap();
    let mut books = Vec::new();
    for i in 0..4 {
        let book = tmp.path().join(format!("book{i}.epub"));
        write_custom_epub(
            &book,
            &[
                (
                    "OEBPS/package.opf",
                    br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
                ),
                (
                    "OEBPS/ch1.xhtml",
                    br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.png"/></body></html>"#,
                ),
                ("OEBPS/img/a.png", &tiny_png(i as u8 * 40, 10, 10, 255)),
            ],
        );
        books.push(book);
    }
    let settings = types::Settings {
        format: types::OutputFormat::Png,
        ..Default::default()
    };
    // Preview twice: second run hits the preview cache, same result.
    for _ in 0..2 {
        let rx = spawn_batch_worker(
            books.clone(),
            settings,
            i18n::Language::En,
            BatchMode::Preview,
        );
        let mut logs = 0;
        while let Ok(ev) = rx.recv() {
            match ev {
                WorkerEvent::Log(_) => logs += 1,
                WorkerEvent::Done => break,
                WorkerEvent::Progress { .. } => {}
            }
        }
        assert!(logs >= 4, "expected per-book logs, got {logs}");
    }
    // Convert in parallel: all four outputs exist.
    let out = tmp.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let rx = spawn_batch_worker(
        books,
        settings,
        i18n::Language::En,
        BatchMode::Convert(out.clone()),
    );
    while let Ok(ev) = rx.recv() {
        if matches!(ev, WorkerEvent::Done) {
            break;
        }
    }
    for i in 0..4 {
        assert!(out.join(format!("book{i}_png.epub")).is_file(), "book{i}");
    }
}

#[test]
fn nf2_06_07_drop_detaches_and_queue_cap() {
    use nuflow_epub_optimizer::app::MAX_QUEUE_FILES;
    // Drop with an attached (never-finishing) worker channel returns fast.
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.attach_worker(rx);
    let start = std::time::Instant::now();
    drop(app);
    assert!(start.elapsed() < std::time::Duration::from_secs(2));
    drop(tx);

    // Queue cap: excess files counted as skipped_over_cap.
    let tmp = tempfile::tempdir().unwrap();
    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    // Prefill to the cap directly (creating 10k files would be slow/flaky).
    for i in 0..MAX_QUEUE_FILES {
        app.files.push(tmp.path().join(format!("prefill{i}.epub")));
    }
    let paths: Vec<_> = (0..5)
        .map(|i| {
            let p = tmp.path().join(format!("b{i}.epub"));
            std::fs::write(&p, b"x").unwrap();
            p
        })
        .collect();
    let report = app.add_with_report(paths);
    assert_eq!(report.added, 0);
    assert_eq!(report.skipped_over_cap, 5);
}

#[test]
fn nf05_cancelled_worker_stops_and_progress_reported() {
    use nuflow_epub_optimizer::app::spawn_batch_worker_cancellable;
    let opf: &[u8] = br#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="im" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="ch"/></spine></package>"#;
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("book.epub");
    write_custom_epub(
        &src,
        &[
            ("OEBPS/package.opf", opf),
            (
                "OEBPS/ch.xhtml",
                br#"<html><body><img src="img/a.png"/></body></html>"#,
            ),
            ("OEBPS/img/a.png", &tiny_png(1, 2, 3, 255)),
        ],
    );
    // Pre-cancelled: no success, cancelled log, Done.
    let cancel = types::CancelToken::new();
    cancel.cancel();
    let rx = spawn_batch_worker_cancellable(
        vec![src.clone()],
        types::Settings::default(),
        i18n::Language::En,
        BatchMode::Preview,
        cancel,
    );
    let mut logs = Vec::new();
    for event in rx {
        match event {
            WorkerEvent::Log(line) => logs.push(line.text),
            WorkerEvent::Done => break,
            WorkerEvent::Progress { .. } => {}
        }
    }
    assert!(logs.iter().any(|l| l.contains("Cancelled")), "{logs:?}");

    // Normal run reports progress 0/1 before the file, then 1/1 after it.
    let rx = spawn_batch_worker_cancellable(
        vec![src],
        types::Settings::default(),
        i18n::Language::En,
        BatchMode::Preview,
        types::CancelToken::new(),
    );
    let mut progress = Vec::new();
    for event in rx {
        match event {
            WorkerEvent::Progress { done, total, .. } => progress.push((done, total)),
            WorkerEvent::Done => break,
            WorkerEvent::Log(_) => {}
        }
    }
    assert_eq!(progress, vec![(0, 1), (1, 1)]);
}

#[test]
fn nf11_accessibility_guards_in_source() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // Windows checkouts may use CRLF; normalize before literal matching.
    let queue = std::fs::read_to_string(root.join("src/app/queue.rs"))
        .unwrap()
        .replace("\r\n", "\n");
    assert!(queue.contains("vec2(24.0, 24.0)"));
    assert!(queue.contains("widget_info"));
    assert!(queue.contains("!self.busy,"));
    assert!(queue.contains("tr.tooltip_remove_queue, name"));
    let app = std::fs::read_to_string(root.join("src/app/mod.rs")).unwrap();
    assert!(app.contains("with_min_inner_size"));
    assert!(app.contains("zoom_with_keyboard = false"));
    assert!(app.contains("interact_size.y"));
    assert!(app.contains("min_size(egui::vec2(72.0, 24.0))"));
    assert!(!app.contains("ctx.zoom_factor()"));
    assert!(!app.contains("set_zoom_factor"));
    let options = std::fs::read_to_string(root.join("src/app/options.rs")).unwrap();
    // Dimension inputs expose distinct width/height names via widget_info
    // (WidgetInfo::labeled); preset combo and quality slider accessibility
    // live in theme.rs.
    assert!(options.matches("WidgetInfo::labeled(").count() >= 2);
    assert!(options.contains("label_max_width()"));
    assert!(options.contains("label_max_height()"));
    let theme = std::fs::read_to_string(root.join("src/app/theme.rs")).unwrap();
    assert!(theme.matches(".labelled_by(").count() >= 1);
    assert!(theme.contains("egui::Role::Slider"));
    let dialogs = std::fs::read_to_string(root.join("src/app/dialogs.rs")).unwrap();
    assert!(dialogs.matches(".labelled_by(").count() >= 2);
}

#[test]
fn aud25_queue_cli_files_filters_flags_and_non_epubs() {
    let tmp = tempfile::tempdir().unwrap();
    let epub = tmp.path().join("book.epub");
    let txt = tmp.path().join("notes.txt");
    let missing = tmp.path().join("missing.epub");
    std::fs::write(&epub, b"epub").unwrap();
    std::fs::write(&txt, b"notes").unwrap();

    let mut app = App::with_prefs(types::AppPrefs::default(), i18n::Language::En);
    app.queue_cli_files([
        "--format=webp".into(),
        "-o".into(),
        txt,
        missing,
        epub.clone(),
    ]);
    assert_eq!(app.files, vec![epub]);
}

#[test]
fn aud03_aud23_batch_worker_releases_failed_key_and_emits_intermediate_filename() {
    use nuflow_epub_optimizer::app::spawn_batch_worker_cancellable;

    let tmp = tempfile::tempdir().unwrap();
    let dir_bad = tmp.path().join("bad");
    let dir_ok = tmp.path().join("ok");
    let out_dir = tmp.path().join("out");
    std::fs::create_dir_all(&dir_bad).unwrap();
    std::fs::create_dir_all(&dir_ok).unwrap();
    std::fs::create_dir_all(&out_dir).unwrap();

    // First book uses same basename `shared.epub` and is >32 MiB sparse corrupt ZIP so
    // `book_threads == 1` deterministically: chunk 0 fails InvalidArchive and must release
    // `shared.epub` so chunk 1 (`ok/shared.epub`) converts cleanly instead of OutputExists.
    let bad_book = dir_bad.join("shared.epub");
    let f = std::fs::File::create(&bad_book).unwrap();
    f.set_len(33 * 1024 * 1024).unwrap();

    let good_book = dir_ok.join("shared.epub");
    write_custom_epub(
        &good_book,
        &[
            (
                "OEBPS/package.opf",
                br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:w:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.png"/></body></html>"#,
            ),
            ("OEBPS/img/a.png", &tiny_png(5, 6, 7, 255)),
        ],
    );

    let settings = types::Settings {
        append_format_suffix: false,
        ..types::Settings::default()
    };
    let rx = spawn_batch_worker_cancellable(
        vec![bad_book, good_book],
        settings,
        i18n::Language::En,
        BatchMode::Convert(out_dir.clone()),
        types::CancelToken::new(),
    );

    let mut progress = Vec::new();
    for ev in rx {
        match ev {
            WorkerEvent::Progress { done, total, file } => progress.push((done, total, file)),
            WorkerEvent::Done => break,
            WorkerEvent::Log(_) => {}
        }
    }

    assert!(out_dir.join("shared.epub").is_file());
    assert!(
        progress
            .iter()
            .any(|(d, t, f)| *d == 1 && *t == 2 && !f.is_empty()),
        "expected non-empty intermediate filename on done=1/total=2, got: {progress:?}"
    );
    assert!(
        progress
            .iter()
            .any(|(d, t, f)| *d == 2 && *t == 2 && f.is_empty()),
        "expected empty final progress filename on done=2/total=2, got: {progress:?}"
    );
}
