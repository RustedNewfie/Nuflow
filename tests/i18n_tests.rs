use nuflow_epub_optimizer::{
    i18n::{
        decode_utf16_nul_terminated, detect_language_from_candidates, parse_macos_apple_languages,
        parse_utf16_multi_sz, parse_windows_locale_name, Language,
    },
    types::AppTheme,
};
use std::collections::HashSet;

#[test]
fn all_forty_four_languages_have_native_names_and_non_empty_strings() {
    assert_eq!(Language::ALL.len(), 44);
    for lang in Language::ALL {
        assert!(!lang.native_name().is_empty());
        assert_eq!(Language::from_locale(lang.code()), Some(lang));
        let t = lang.tr();
        let all_fields: [(&str, &str); 96] = [
            ("menu_about", t.menu_about),
            ("menu_settings", t.menu_settings),
            ("menu_hide", t.menu_hide),
            ("menu_quit", t.menu_quit),
            ("menu_window", t.menu_window),
            ("btn_settings", t.btn_settings),
            ("tooltip_settings", t.tooltip_settings),
            ("btn_about", t.btn_about),
            ("tooltip_about", t.tooltip_about),
            ("subtitle", t.subtitle),
            ("btn_add_files", t.btn_add_files),
            ("tooltip_add_files", t.tooltip_add_files),
            ("btn_clear_all", t.btn_clear_all),
            ("tooltip_clear_all", t.tooltip_clear_all),
            ("queued_suffix", t.queued_suffix),
            ("tooltip_remove_queue", t.tooltip_remove_queue),
            ("label_output_format", t.label_output_format),
            ("tooltip_format_webp", t.tooltip_format_webp),
            ("tooltip_format_jpeg", t.tooltip_format_jpeg),
            ("tooltip_format_png", t.tooltip_format_png),
            ("chk_lossless_webp", t.chk_lossless_webp),
            ("tooltip_lossless_webp", t.tooltip_lossless_webp),
            ("tooltip_quality", t.tooltip_quality),
            ("unit_px", t.unit_px),
            ("tooltip_dimensions", t.tooltip_dimensions),
            ("btn_use_default", t.btn_use_default),
            ("tooltip_use_default", t.tooltip_use_default),
            ("chk_remove_fonts", t.chk_remove_fonts),
            ("tooltip_remove_fonts", t.tooltip_remove_fonts),
            ("note_standard_cleanup", t.note_standard_cleanup),
            ("chk_drop_layout", t.chk_drop_layout),
            ("tooltip_drop_layout", t.tooltip_drop_layout),
            ("chk_repair_html", t.chk_repair_html),
            ("tooltip_repair_html", t.tooltip_repair_html),
            ("chk_clean_text", t.chk_clean_text),
            ("tooltip_clean_text", t.tooltip_clean_text),
            ("cat_zero_width", t.cat_zero_width),
            ("cat_soft_hyphen", t.cat_soft_hyphen),
            ("cat_ligatures", t.cat_ligatures),
            ("cat_spaces", t.cat_spaces),
            ("cat_nbsp", t.cat_nbsp),
            ("chk_duplicates", t.chk_duplicates),
            ("tooltip_duplicates", t.tooltip_duplicates),
            ("chk_unused", t.chk_unused),
            ("tooltip_unused", t.tooltip_unused),
            ("chk_grayscale", t.chk_grayscale),
            ("tooltip_grayscale", t.tooltip_grayscale),
            ("note_experimental_warning", t.note_experimental_warning),
            ("tooltip_select_output", t.tooltip_select_output),
            ("label_no_output_folder", t.label_no_output_folder),
            ("btn_preview", t.btn_preview),
            ("tooltip_preview", t.tooltip_preview),
            ("btn_convert", t.btn_convert),
            ("tooltip_convert", t.tooltip_convert),
            ("label_processing", t.label_processing),
            ("dim_range_info", t.dim_range_info),
            ("err_width_range", t.err_width_range),
            ("err_height_range", t.err_height_range),
            ("err_both_range", t.err_both_range),
            ("about_title", t.about_title),
            ("about_desc", t.about_desc),
            ("label_version", t.label_version),
            ("label_website", t.label_website),
            ("label_email", t.label_email),
            ("label_companion_apps", t.label_companion_apps),
            ("about_star_text", t.about_star_text),
            ("btn_star_github", t.btn_star_github),
            ("label_made_with", t.label_made_with),
            ("btn_close", t.btn_close),
            ("settings_title", t.settings_title),
            ("settings_dims_heading", t.settings_dims_heading),
            ("settings_dims_desc", t.settings_dims_desc),
            ("label_default_width", t.label_default_width),
            ("label_default_height", t.label_default_height),
            ("settings_lang_heading", t.settings_lang_heading),
            ("settings_lang_desc", t.settings_lang_desc),
            ("label_app_language", t.label_app_language),
            ("tooltip_app_language", t.tooltip_app_language),
            ("btn_save_default", t.btn_save_default),
            ("tooltip_save_default", t.tooltip_save_default),
            ("btn_reset_defaults", t.btn_reset_defaults),
            ("tooltip_reset_defaults", t.tooltip_reset_defaults),
            ("msg_saved_defaults", t.msg_saved_defaults),
            ("msg_save_failed", t.msg_save_failed),
            ("log_images", t.log_images),
            ("log_resized", t.log_resized),
            ("log_alt_removed", t.log_alt_removed),
            ("log_fonts_removed", t.log_fonts_removed),
            ("log_layout_removed", t.log_layout_removed),
            ("log_repair", t.log_repair),
            ("log_cleanup", t.log_cleanup),
            ("log_duplicates_removed", t.log_duplicates_removed),
            ("log_unused_removed", t.log_unused_removed),
            ("log_grayscale", t.log_grayscale),
            ("log_preview_failed", t.log_preview_failed),
            ("log_failed", t.log_failed),
        ];
        for (field, value) in all_fields {
            assert!(
                !value.trim().is_empty(),
                "Language {:?} has empty field `{}`",
                lang.code(),
                field
            );
        }
        assert!(t.dim_range_info.contains("240"));
        assert!(t.dim_range_info.contains("4,320"));
        assert!(t.dim_range_info.contains("320"));
        assert!(t.dim_range_info.contains("7,680"));
        assert!(t.err_width_range.contains("240"));
        assert!(t.err_height_range.contains("7,680"));
        assert!(t.err_both_range.contains("4,320"));
    }
}

#[test]
fn locale_and_macos_apple_languages_parsing() {
    assert_eq!(Language::from_locale("pl_PL.UTF-8"), Some(Language::Pl));
    assert_eq!(Language::from_locale("en-US"), Some(Language::En));
    assert_eq!(Language::from_locale("pt-BR"), Some(Language::Pt));
    assert_eq!(Language::from_locale("no_NO"), Some(Language::Nb));
    assert_eq!(Language::from_locale("nn-NO"), Some(Language::Nb));
    assert_eq!(Language::from_locale("uk-UA"), Some(Language::Uk));
    assert_eq!(Language::from_locale("vi-VN"), Some(Language::Vi));
    assert_eq!(Language::from_locale("tl-PH"), Some(Language::Fil));
    assert_eq!(Language::from_locale("fil-PH"), Some(Language::Fil));
    assert_eq!(Language::from_locale("hy-AM"), Some(Language::Hy));
    assert_eq!(Language::from_locale("ka-GE"), Some(Language::Ka));
    assert_eq!(Language::from_locale("el-GR"), Some(Language::El));
    assert_eq!(Language::from_locale("ja-JP"), None);

    let apple_plist = "(\n    \"ja-JP\",\n    \"uk-UA\",\n    \"en-US\"\n)\n";
    // Polish system list as printed by `defaults read -g AppleLanguages`.
    assert_eq!(
        parse_macos_apple_languages("(\n    \"pl-PL\",\n    \"en-PL\"\n)\n"),
        Some(Language::Pl)
    );
    assert_eq!(parse_macos_apple_languages(apple_plist), Some(Language::Uk));
}

#[test]
fn all_language_codes_and_native_names_are_unique_and_have_heart_credits() {
    let codes: HashSet<&str> = Language::ALL.iter().map(|l| l.code()).collect();
    let names: HashSet<&str> = Language::ALL.iter().map(|l| l.native_name()).collect();
    assert_eq!(codes.len(), 44);
    assert_eq!(names.len(), 44);

    for lang in Language::ALL {
        let made_with = lang.tr().label_made_with;
        assert!(
            made_with.contains('\u{2764}') || made_with.contains('♥'),
            "Language {:?} label_made_with is missing a heart glyph",
            lang.code()
        );
    }
}

#[test]
fn locale_aliases_whitespace_and_empty_apple_languages_edge_cases() {
    assert_eq!(Language::from_locale("cz"), Some(Language::Cs));
    assert_eq!(Language::from_locale("se-SE"), Some(Language::Sv));
    assert_eq!(Language::from_locale("no"), Some(Language::Nb));
    assert_eq!(
        Language::from_locale("  \"PL_pl.UTF-8\", "),
        Some(Language::Pl)
    );
    assert_eq!(Language::from_locale(""), None);
    assert_eq!(Language::from_locale("   "), None);
    assert_eq!(Language::from_locale("()"), None);
    assert_eq!(Language::from_locale("123"), None);

    assert_eq!(parse_macos_apple_languages("(\n)\n"), None);
    assert_eq!(
        parse_macos_apple_languages("(\n  \"ja-JP\",\n  \"zh-Hans\"\n)\n"),
        None
    );
    assert_eq!(
        parse_macos_apple_languages("(\n  'ko-KR',\n  'ka_GE'\n)\n"),
        Some(Language::Ka)
    );
}

#[test]
fn all_forty_four_languages_have_extra_ui_helpers_and_batch_summaries() {
    for lang in Language::ALL {
        assert!(!lang.theme_light_label().trim().is_empty(), "{lang:?}");
        assert!(!lang.theme_dark_label().trim().is_empty(), "{lang:?}");
        assert_eq!(AppTheme::Light.label(lang), lang.theme_light_label());
        assert_eq!(AppTheme::Dark.label(lang), lang.theme_dark_label());
        assert_ne!(
            lang.theme_light_label(),
            lang.theme_dark_label(),
            "{lang:?}"
        );

        assert!(!lang.appearance_heading().trim().is_empty(), "{lang:?}");
        assert!(!lang.appearance_desc().trim().is_empty(), "{lang:?}");
        assert!(
            !lang.section_standard_optimizations().trim().is_empty(),
            "{lang:?}"
        );
        assert!(
            !lang.section_experimental_features().trim().is_empty(),
            "{lang:?}"
        );
        assert!(!lang.label_max_size().trim().is_empty(), "{lang:?}");
        assert!(!lang.label_quality_short().trim().is_empty(), "{lang:?}");
        assert!(!lang.label_icons_credit().trim().is_empty(), "{lang:?}");
        assert!(!lang.chk_remove_unused_css().trim().is_empty(), "{lang:?}");
        assert!(
            !lang.tooltip_remove_unused_css().trim().is_empty(),
            "{lang:?}"
        );
        assert!(
            !lang.log_os_artifacts_removed().trim().is_empty(),
            "{lang:?}"
        );
        assert!(
            !lang.log_unused_css_rules_removed().trim().is_empty(),
            "{lang:?}"
        );
        assert!(
            !lang.log_unused_stylesheets_removed().trim().is_empty(),
            "{lang:?}"
        );
        assert!(!lang.label_reader_preset().trim().is_empty(), "{lang:?}");
        assert!(!lang.tooltip_reader_preset().trim().is_empty(), "{lang:?}");
        assert!(!lang.preset_custom().trim().is_empty(), "{lang:?}");
        assert!(!lang.preset_default_name().trim().is_empty(), "{lang:?}");
        assert!(
            !lang.settings_output_heading().trim().is_empty(),
            "{lang:?}"
        );
        assert!(
            !lang.chk_append_format_suffix().trim().is_empty(),
            "{lang:?}"
        );
        assert!(
            !lang.tooltip_append_format_suffix().trim().is_empty(),
            "{lang:?}"
        );
        assert!(!lang.tooltip_cancel().trim().is_empty(), "{lang:?}");
        assert_ne!(
            lang.tooltip_cancel(),
            lang.log_cancelled(),
            "{lang:?} tooltip_cancel must not reuse log_cancelled (UX-07)"
        );
        assert!(!lang.label_cancelling().trim().is_empty(), "{lang:?}");
        assert!(!lang.label_unsaved_changes().trim().is_empty(), "{lang:?}");
        assert!(!lang.btn_confirm_reset().trim().is_empty(), "{lang:?}");
        assert!(!lang.msg_drop_busy().trim().is_empty(), "{lang:?}");
        assert!(!lang.label_max_width().trim().is_empty(), "{lang:?}");
        assert!(!lang.label_max_height().trim().is_empty(), "{lang:?}");
        assert!(!lang.label_confirm_clear().trim().is_empty(), "{lang:?}");
        assert!(!lang.label_preset_locked().trim().is_empty(), "{lang:?}");
        assert!(
            !lang.label_collisions_convert_note().trim().is_empty(),
            "{lang:?}"
        );

        let w_both = lang.format_add_skipped_warning(1, 2);
        let w_unsup = lang.format_add_skipped_warning(2, 0);
        let w_dup = lang.format_add_skipped_warning(0, 3);
        assert!(
            w_both.contains('1') && w_both.contains('2'),
            "{lang:?}: {w_both}"
        );
        assert!(w_unsup.contains('2'), "{lang:?}: {w_unsup}");
        assert!(w_dup.contains('3'), "{lang:?}: {w_dup}");

        let (sp, sb) = lang.format_batch_summary(2, 3, 1.25, 42.5);
        assert!(sp.contains('2') && sp.contains('3'), "{lang:?}: {sp}");
        assert!(sb.contains("1.25") && sb.contains("42.5"), "{lang:?}: {sb}");

        let (gp, gb) = lang.format_batch_summary(1, 2, -0.50, -10.0);
        assert!(gp.contains('1') && gp.contains('2'), "{lang:?}: {gp}");
        assert!(gb.contains("0.50") && gb.contains("10.0"), "{lang:?}: {gb}");
        assert_ne!(sb, gb, "{lang:?} savings vs growth should differ");
    }

    assert_ne!(
        Language::De.format_add_skipped_warning(1, 1),
        Language::En.format_add_skipped_warning(1, 1)
    );
    assert_ne!(
        Language::Fr.format_add_skipped_warning(2, 0),
        Language::En.format_add_skipped_warning(2, 0)
    );
    assert_ne!(
        Language::Pl.format_add_skipped_warning(0, 3),
        Language::En.format_add_skipped_warning(0, 3)
    );

    for lang in Language::ALL {
        assert!(!lang.label_console_header(1).trim().is_empty(), "{lang:?}");
        assert!(!lang.label_console_header(3).trim().is_empty(), "{lang:?}");
        assert!(lang.label_console_header(3).contains('3'), "{lang:?}");
        assert!(!lang.btn_clear_log().trim().is_empty(), "{lang:?}");
        assert!(!lang.tooltip_clear_log().trim().is_empty(), "{lang:?}");
        assert!(!lang.btn_copy_log().trim().is_empty(), "{lang:?}");
        assert!(!lang.btn_copied_log().trim().is_empty(), "{lang:?}");
        assert!(!lang.tooltip_copy_log().trim().is_empty(), "{lang:?}");
        let empty = lang.label_console_empty("Preview", "Convert");
        assert!(
            empty.contains("Preview") && empty.contains("Convert"),
            "{lang:?}: {empty}"
        );
        let scan_err = lang.msg_output_scan_failed("/out", "EACCES");
        assert!(
            scan_err.contains("/out") && scan_err.contains("EACCES"),
            "{lang:?}: {scan_err}"
        );
    }
}

#[test]
fn windows_utf16_locale_and_multi_sz_parsing() {
    let single: Vec<u16> = "pl-PL\0junk".encode_utf16().collect();
    assert_eq!(decode_utf16_nul_terminated(&single), "pl-PL");
    assert_eq!(decode_utf16_nul_terminated(&[]), "");

    let no_nul: Vec<u16> = "en-US".encode_utf16().collect();
    assert_eq!(decode_utf16_nul_terminated(&no_nul), "en-US");

    let multi: Vec<u16> = "ja-JP\0sr-Latn-RS\0en-US\0\0".encode_utf16().collect();
    assert_eq!(
        parse_utf16_multi_sz(&multi),
        vec!["ja-JP", "sr-Latn-RS", "en-US"]
    );
    assert!(parse_utf16_multi_sz(&[0, 0]).is_empty());
    assert!(parse_utf16_multi_sz(&[]).is_empty());

    let no_term: Vec<u16> = "de-DE\0fr-FR".encode_utf16().collect();
    assert_eq!(parse_utf16_multi_sz(&no_term), vec!["de-DE", "fr-FR"]);

    assert_eq!(parse_windows_locale_name("pl-PL\0"), Some(Language::Pl));
    assert_eq!(parse_windows_locale_name("sr-Latn-RS"), Some(Language::Sr));
    assert_eq!(parse_windows_locale_name("pt-BR"), Some(Language::Pt));
    assert_eq!(parse_windows_locale_name("nb-NO"), Some(Language::Nb));
    assert_eq!(parse_windows_locale_name("zh-CN"), None);
    assert_eq!(parse_windows_locale_name("\0"), None);
}

#[test]
fn detect_language_from_candidates_priority_and_fallback() {
    assert_eq!(
        detect_language_from_candidates(&["", "ja-JP", "uk_UA.UTF-8", "en-US"]),
        Some(Language::Uk)
    );
    assert_eq!(
        detect_language_from_candidates(&["   ", "zh-TW", "ko-KR"]),
        None
    );
    assert_eq!(detect_language_from_candidates(&[]), None);
}

#[test]
fn detect_system_language_resolves_supported_language() {
    let detected = nuflow_epub_optimizer::i18n::detect_system_language();
    assert!(Language::ALL.contains(&detected));
}

#[test]
fn macos_bundle_declares_all_localizations() {
    // Without CFBundleLocalizations macOS filters the app's preferred
    // languages down to a language the bundle never declared (Nuflow started
    // in French on a Polish system). Guard the declaration for all 44 codes.
    let script = include_str!("../scripts/build-universal.sh").replace("\r\n", "\n");
    assert!(script.contains("<key>CFBundleDevelopmentRegion</key><string>en</string>"));
    assert!(script.contains("<key>CFBundleLocalizations</key>"));
    for lang in Language::ALL {
        assert!(
            script.contains(&format!("<string>{}</string>", lang.code())),
            "build-universal.sh Info.plist missing localization {}",
            lang.code()
        );
    }
}

#[test]
fn nf2_13_i18n_number_parity_and_helper_counts() {
    // Dimension numbers must match English in every language (placeholder
    // parity for the numeric fields), and count helpers must embed counts.
    for lang in Language::ALL {
        let t = lang.tr();
        for field in [t.dim_range_info, t.err_width_range, t.err_height_range] {
            assert!(
                field.contains("240") || field.contains("320"),
                "{:?} numeric field lost its bounds: {field}",
                lang.code()
            );
        }
        let warning = lang.format_add_skipped_warning(3, 2);
        assert!(warning.contains('3') && warning.contains('2'), "{warning}");
    }
}

#[test]
fn nf10_error_labels_localized() {
    use nuflow_epub_optimizer::errors::ErrorCode;

    #[cfg(feature = "gui")]
    {
        use nuflow_epub_optimizer::{app::format_error_localized, errors::NuflowError};
        let err = anyhow::Error::new(NuflowError::new(
            ErrorCode::MissingOpf,
            "Missing rootfile OPF: x.opf",
        ));
        let en = format_error_localized(&err, Language::En);
        let pl = format_error_localized(&err, Language::Pl);
        assert!(en.starts_with("Missing package file"), "{en}");
        assert!(pl.starts_with("Brak pliku pakietu"), "{pl}");
        assert!(pl.contains("Missing rootfile OPF"));
    }

    for lang in Language::ALL {
        for code in ErrorCode::ALL {
            assert!(!lang.error_label(code).is_empty());
        }
        assert!(!lang.chk_strip_alt().is_empty());
        assert!(!lang.btn_cancel().is_empty());
    }
}

#[test]
fn r2_15_extra_localization_helpers_non_empty() {
    for lang in Language::ALL {
        assert!(!lang.msg_worker_stopped().is_empty(), "{lang:?}");
        let warn = lang.format_duplicate_output_warning("book.epub", 2);
        assert!(warn.contains("book.epub"), "{lang:?}: {warn}");
        assert!(warn.contains('2'), "{lang:?}: {warn}");
    }
}
