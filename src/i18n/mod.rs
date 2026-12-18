pub mod be;
pub mod bg;
pub mod ca;
pub mod cs;
pub mod cy;
pub mod da;
pub mod de;
pub mod el;
pub mod en;
pub mod es;
pub mod et;
pub mod eu;
pub mod fi;
pub mod fil;
pub mod fr;
pub mod ga;
pub mod gl;
pub mod hr;
pub mod hu;
pub mod hy;
pub mod id;
pub mod is;
pub mod it;
pub mod ka;
pub mod lt;
pub mod lv;
pub mod mk;
pub mod ms;
pub mod mt;
pub mod nb;
pub mod nl;
pub mod pl;
pub mod pt;
pub mod ro;
pub mod ru;
pub mod sk;
pub mod sl;
pub mod sq;
pub mod sr;
pub mod sv;
pub mod sw;
pub mod tr;
pub mod uk;
pub mod vi;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    En,
    Es,
    Fr,
    Pt,
    De,
    Tr,
    Pl,
    Cs,
    Sv,
    Fi,
    Nb,
    Da,
    Sk,
    Sl,
    Hr,
    It,
    Nl,
    Hu,
    Ro,
    Lt,
    Lv,
    Et,
    Is,
    Ca,
    Eu,
    Gl,
    Cy,
    Ga,
    Mt,
    Sq,
    Vi,
    Id,
    Ms,
    Fil,
    Sw,
    Uk,
    Bg,
    Sr,
    Ru,
    Be,
    Mk,
    El,
    Hy,
    Ka,
}

impl Language {
    pub const ALL: [Self; 44] = [
        Self::En,
        Self::Es,
        Self::Fr,
        Self::Pt,
        Self::De,
        Self::Tr,
        Self::Pl,
        Self::Cs,
        Self::Sv,
        Self::Fi,
        Self::Nb,
        Self::Da,
        Self::Sk,
        Self::Sl,
        Self::Hr,
        Self::It,
        Self::Nl,
        Self::Hu,
        Self::Ro,
        Self::Lt,
        Self::Lv,
        Self::Et,
        Self::Is,
        Self::Ca,
        Self::Eu,
        Self::Gl,
        Self::Cy,
        Self::Ga,
        Self::Mt,
        Self::Sq,
        Self::Vi,
        Self::Id,
        Self::Ms,
        Self::Fil,
        Self::Sw,
        Self::Uk,
        Self::Bg,
        Self::Sr,
        Self::Ru,
        Self::Be,
        Self::Mk,
        Self::El,
        Self::Hy,
        Self::Ka,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::Fr => "fr",
            Self::Pt => "pt",
            Self::De => "de",
            Self::Tr => "tr",
            Self::Pl => "pl",
            Self::Cs => "cs",
            Self::Sv => "sv",
            Self::Fi => "fi",
            Self::Nb => "nb",
            Self::Da => "da",
            Self::Sk => "sk",
            Self::Sl => "sl",
            Self::Hr => "hr",
            Self::It => "it",
            Self::Nl => "nl",
            Self::Hu => "hu",
            Self::Ro => "ro",
            Self::Lt => "lt",
            Self::Lv => "lv",
            Self::Et => "et",
            Self::Is => "is",
            Self::Ca => "ca",
            Self::Eu => "eu",
            Self::Gl => "gl",
            Self::Cy => "cy",
            Self::Ga => "ga",
            Self::Mt => "mt",
            Self::Sq => "sq",
            Self::Vi => "vi",
            Self::Id => "id",
            Self::Ms => "ms",
            Self::Fil => "fil",
            Self::Sw => "sw",
            Self::Uk => "uk",
            Self::Bg => "bg",
            Self::Sr => "sr",
            Self::Ru => "ru",
            Self::Be => "be",
            Self::Mk => "mk",
            Self::El => "el",
            Self::Hy => "hy",
            Self::Ka => "ka",
        }
    }

    pub const fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Español",
            Self::Fr => "Français",
            Self::Pt => "Português",
            Self::De => "Deutsch",
            Self::Tr => "Türkçe",
            Self::Pl => "Polski",
            Self::Cs => "Čeština",
            Self::Sv => "Svenska",
            Self::Fi => "Suomi",
            Self::Nb => "Norsk",
            Self::Da => "Dansk",
            Self::Sk => "Slovenčina",
            Self::Sl => "Slovenščina",
            Self::Hr => "Hrvatski",
            Self::It => "Italiano",
            Self::Nl => "Nederlands",
            Self::Hu => "Magyar",
            Self::Ro => "Română",
            Self::Lt => "Lietuvių",
            Self::Lv => "Latviešu",
            Self::Et => "Eesti",
            Self::Is => "Íslenska",
            Self::Ca => "Català",
            Self::Eu => "Euskara",
            Self::Gl => "Galego",
            Self::Cy => "Cymraeg",
            Self::Ga => "Gaeilge",
            Self::Mt => "Malti",
            Self::Sq => "Shqip",
            Self::Vi => "Tiếng Việt",
            Self::Id => "Bahasa Indonesia",
            Self::Ms => "Bahasa Melayu",
            Self::Fil => "Filipino",
            Self::Sw => "Kiswahili",
            Self::Uk => "Українська",
            Self::Bg => "Български",
            Self::Sr => "Српски",
            Self::Ru => "Русский",
            Self::Be => "Беларуская",
            Self::Mk => "Македонски",
            Self::El => "Ελληνικά",
            Self::Hy => "Հայերեն",
            Self::Ka => "ქართული",
        }
    }

    #[allow(dead_code)]
    pub const fn flag_emoji(self) -> &'static str {
        match self {
            Self::En => "\u{1F1EC}\u{1F1E7}",
            Self::Es => "\u{1F1EA}\u{1F1F8}",
            Self::Fr => "\u{1F1EB}\u{1F1F7}",
            Self::Pt => "\u{1F1F5}\u{1F1F9}",
            Self::De => "\u{1F1E9}\u{1F1EA}",
            Self::Tr => "\u{1F1F9}\u{1F1F7}",
            Self::Pl => "\u{1F1F5}\u{1F1F1}",
            Self::Cs => "\u{1F1E8}\u{1F1FF}",
            Self::Sv => "\u{1F1F8}\u{1F1EA}",
            Self::Fi => "\u{1F1EB}\u{1F1EE}",
            Self::Nb => "\u{1F1F3}\u{1F1F4}",
            Self::Da => "\u{1F1E9}\u{1F1F0}",
            Self::Sk => "\u{1F1F8}\u{1F1F0}",
            Self::Sl => "\u{1F1F8}\u{1F1EE}",
            Self::Hr => "\u{1F1ED}\u{1F1F7}",
            Self::It => "\u{1F1EE}\u{1F1F9}",
            Self::Nl => "\u{1F1F3}\u{1F1F1}",
            Self::Hu => "\u{1F1ED}\u{1F1FA}",
            Self::Ro => "\u{1F1F7}\u{1F1F4}",
            Self::Lt => "\u{1F1F1}\u{1F1F9}",
            Self::Lv => "\u{1F1F1}\u{1F1FB}",
            Self::Et => "\u{1F1EA}\u{1F1EA}",
            Self::Is => "\u{1F1EE}\u{1F1F8}",
            Self::Ca => "\u{1F1EA}\u{1F1F8}",
            Self::Eu => "\u{1F1EA}\u{1F1F8}",
            Self::Gl => "\u{1F1EA}\u{1F1F8}",
            Self::Cy => "\u{1F3F4}\u{E0067}\u{E0062}\u{E0077}\u{E006C}\u{E0073}\u{E007F}",
            Self::Ga => "\u{1F1EE}\u{1F1EA}",
            Self::Mt => "\u{1F1F2}\u{1F1F9}",
            Self::Sq => "\u{1F1E6}\u{1F1F1}",
            Self::Vi => "\u{1F1FB}\u{1F1F3}",
            Self::Id => "\u{1F1EE}\u{1F1E9}",
            Self::Ms => "\u{1F1F2}\u{1F1FE}",
            Self::Fil => "\u{1F1F5}\u{1F1ED}",
            Self::Sw => "\u{1F1F0}\u{1F1EA}",
            Self::Uk => "\u{1F1FA}\u{1F1E6}",
            Self::Bg => "\u{1F1E7}\u{1F1EC}",
            Self::Sr => "\u{1F1F7}\u{1F1F8}",
            Self::Ru => "\u{1F1F7}\u{1F1FA}",
            Self::Be => "\u{1F1E7}\u{1F1FE}",
            Self::Mk => "\u{1F1F2}\u{1F1F0}",
            Self::El => "\u{1F1EC}\u{1F1F7}",
            Self::Hy => "\u{1F1E6}\u{1F1F2}",
            Self::Ka => "\u{1F1EC}\u{1F1EA}",
        }
    }

    pub fn from_locale(tag: &str) -> Option<Self> {
        let primary = tag
            .trim()
            .trim_matches(|c| matches!(c, '"' | '\'' | ',' | '(' | ')'))
            .split(['.', '@', '_', '-'])
            .next()?
            .to_ascii_lowercase();
        match primary.as_str() {
            "en" => Some(Self::En),
            "es" => Some(Self::Es),
            "fr" => Some(Self::Fr),
            "pt" => Some(Self::Pt),
            "de" => Some(Self::De),
            "tr" => Some(Self::Tr),
            "pl" => Some(Self::Pl),
            "cs" | "cz" => Some(Self::Cs),
            "sv" | "se" => Some(Self::Sv),
            "fi" => Some(Self::Fi),
            "nb" | "nn" | "no" => Some(Self::Nb),
            "da" => Some(Self::Da),
            "sk" => Some(Self::Sk),
            "sl" => Some(Self::Sl),
            "hr" => Some(Self::Hr),
            "it" => Some(Self::It),
            "nl" => Some(Self::Nl),
            "hu" => Some(Self::Hu),
            "ro" => Some(Self::Ro),
            "lt" => Some(Self::Lt),
            "lv" => Some(Self::Lv),
            "et" => Some(Self::Et),
            "is" => Some(Self::Is),
            "ca" => Some(Self::Ca),
            "eu" => Some(Self::Eu),
            "gl" => Some(Self::Gl),
            "cy" => Some(Self::Cy),
            "ga" => Some(Self::Ga),
            "mt" => Some(Self::Mt),
            "sq" => Some(Self::Sq),
            "vi" => Some(Self::Vi),
            "id" => Some(Self::Id),
            "ms" => Some(Self::Ms),
            "fil" | "tl" => Some(Self::Fil),
            "sw" => Some(Self::Sw),
            "uk" => Some(Self::Uk),
            "bg" => Some(Self::Bg),
            "sr" => Some(Self::Sr),
            "ru" => Some(Self::Ru),
            "be" => Some(Self::Be),
            "mk" => Some(Self::Mk),
            "el" => Some(Self::El),
            "hy" => Some(Self::Hy),
            "ka" => Some(Self::Ka),
            _ => None,
        }
    }

    pub const fn tr(self) -> &'static Translations {
        match self {
            Self::En => &en::TR,
            Self::Es => &es::TR,
            Self::Fr => &fr::TR,
            Self::Pt => &pt::TR,
            Self::De => &de::TR,
            Self::Tr => &tr::TR,
            Self::Pl => &pl::TR,
            Self::Cs => &cs::TR,
            Self::Sv => &sv::TR,
            Self::Fi => &fi::TR,
            Self::Nb => &nb::TR,
            Self::Da => &da::TR,
            Self::Sk => &sk::TR,
            Self::Sl => &sl::TR,
            Self::Hr => &hr::TR,
            Self::It => &it::TR,
            Self::Nl => &nl::TR,
            Self::Hu => &hu::TR,
            Self::Ro => &ro::TR,
            Self::Lt => &lt::TR,
            Self::Lv => &lv::TR,
            Self::Et => &et::TR,
            Self::Is => &is::TR,
            Self::Ca => &ca::TR,
            Self::Eu => &eu::TR,
            Self::Gl => &gl::TR,
            Self::Cy => &cy::TR,
            Self::Ga => &ga::TR,
            Self::Mt => &mt::TR,
            Self::Sq => &sq::TR,
            Self::Vi => &vi::TR,
            Self::Id => &id::TR,
            Self::Ms => &ms::TR,
            Self::Fil => &fil::TR,
            Self::Sw => &sw::TR,
            Self::Uk => &uk::TR,
            Self::Bg => &bg::TR,
            Self::Sr => &sr::TR,
            Self::Ru => &ru::TR,
            Self::Be => &be::TR,
            Self::Mk => &mk::TR,
            Self::El => &el::TR,
            Self::Hy => &hy::TR,
            Self::Ka => &ka::TR,
        }
    }

    pub const fn copy_log_label(self) -> &'static str {
        match self {
            Self::Pl => "Kopiuj",
            Self::De => "Kopieren",
            Self::Fr => "Copier",
            Self::Es | Self::Pt | Self::Gl => "Copiar",
            Self::It => "Copia",
            Self::Cs => "Kopírovat",
            Self::Sk => "Kopírovať",
            Self::Uk => "Копіювати",
            Self::Ru => "Копировать",
            Self::Nl => "Kopiëren",
            Self::Sv => "Kopiera",
            Self::Da | Self::Nb => "Kopiér",
            Self::Fi => "Kopioi",
            Self::Tr => "Kopyala",
            Self::Hu => "Másolás",
            Self::Ro => "Copiază",
            _ => "Copy",
        }
    }

    pub const fn copied_log_label(self) -> &'static str {
        match self {
            Self::Pl => "Skopiowano",
            Self::De => "Kopiert",
            Self::Fr => "Copié",
            Self::Es | Self::Pt | Self::Gl => "Copiado",
            Self::It => "Copiato",
            Self::Cs => "Zkopírováno",
            Self::Sk => "Skopírované",
            Self::Uk => "Скопійовано",
            Self::Ru => "Скопировано",
            Self::Nl => "Gekopieerd",
            Self::Sv => "Kopierad",
            Self::Da | Self::Nb => "Kopiert",
            Self::Fi => "Kopioitu",
            Self::Tr => "Kopyalandı",
            Self::Hu => "Másolva",
            Self::Ro => "Copiat",
            _ => "Copied",
        }
    }
}

pub fn parse_macos_apple_languages(output: &str) -> Option<Language> {
    for line in output.lines() {
        let token = line
            .trim()
            .trim_matches(|c| matches!(c, '"' | '\'' | ',' | '(' | ')'));
        if token.is_empty() {
            continue;
        }
        if let Some(lang) = Language::from_locale(token) {
            return Some(lang);
        }
    }
    None
}

pub fn detect_system_language() -> Language {
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleLanguages"])
            .output()
        {
            if out.status.success() {
                if let Some(lang) =
                    parse_macos_apple_languages(&String::from_utf8_lossy(&out.stdout))
                {
                    return lang;
                }
            }
        }
        if let Ok(out) = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleLocale"])
            .output()
        {
            if out.status.success() {
                if let Some(lang) = Language::from_locale(&String::from_utf8_lossy(&out.stdout)) {
                    return lang;
                }
            }
        }
    }

    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(key) {
            if let Some(lang) = Language::from_locale(&val) {
                return lang;
            }
        }
    }

    Language::En
}

pub struct Translations {
    pub menu_about: &'static str,
    pub menu_settings: &'static str,
    pub menu_hide: &'static str,
    pub menu_quit: &'static str,
    pub menu_edit: &'static str,
    pub menu_window: &'static str,

    pub btn_settings: &'static str,
    pub tooltip_settings: &'static str,
    pub btn_about: &'static str,
    pub tooltip_about: &'static str,
    pub subtitle: &'static str,
    pub btn_add_files: &'static str,
    pub tooltip_add_files: &'static str,
    pub btn_clear_all: &'static str,
    pub tooltip_clear_all: &'static str,
    pub queued_suffix: &'static str,
    pub tooltip_remove_queue: &'static str,

    pub label_output_format: &'static str,
    pub tooltip_format_webp: &'static str,
    pub tooltip_format_jpeg: &'static str,
    pub tooltip_format_png: &'static str,
    pub chk_lossless_webp: &'static str,
    pub tooltip_lossless_webp: &'static str,
    pub label_quality_webp: &'static str,
    pub label_quality_jpeg: &'static str,
    pub label_quality_png: &'static str,
    pub tooltip_quality: &'static str,
    pub chk_resize: &'static str,
    pub tooltip_resize: &'static str,
    pub label_max_width: &'static str,
    pub label_max_height: &'static str,
    pub unit_px: &'static str,
    pub tooltip_dimensions: &'static str,
    pub btn_use_default: &'static str,
    pub tooltip_use_default: &'static str,
    pub chk_remove_fonts: &'static str,
    pub tooltip_remove_fonts: &'static str,
    pub note_standard_cleanup: &'static str,

    pub heading_experimental: &'static str,
    pub chk_drop_layout: &'static str,
    pub tooltip_drop_layout: &'static str,
    pub chk_repair_html: &'static str,
    pub tooltip_repair_html: &'static str,
    pub chk_clean_text: &'static str,
    pub tooltip_clean_text: &'static str,
    pub cat_zero_width: &'static str,
    pub cat_soft_hyphen: &'static str,
    pub cat_ligatures: &'static str,
    pub cat_spaces: &'static str,
    pub cat_nbsp: &'static str,
    pub chk_duplicates: &'static str,
    pub tooltip_duplicates: &'static str,
    pub chk_unused: &'static str,
    pub tooltip_unused: &'static str,
    pub chk_grayscale: &'static str,
    pub tooltip_grayscale: &'static str,
    pub note_experimental_warning: &'static str,

    pub btn_select_output: &'static str,
    pub tooltip_select_output: &'static str,
    pub label_no_output_folder: &'static str,
    pub btn_preview: &'static str,
    pub tooltip_preview: &'static str,
    pub btn_convert: &'static str,
    pub tooltip_convert: &'static str,
    pub label_processing: &'static str,

    pub dim_range_info: &'static str,
    pub err_width_range: &'static str,
    pub err_height_range: &'static str,
    pub err_both_range: &'static str,

    pub about_title: &'static str,
    pub label_version: &'static str,
    pub label_website: &'static str,
    pub label_email: &'static str,
    pub label_made_with: &'static str,
    pub btn_close: &'static str,

    pub settings_title: &'static str,
    pub settings_dims_heading: &'static str,
    pub settings_dims_desc: &'static str,
    pub label_default_width: &'static str,
    pub label_default_height: &'static str,
    pub settings_lang_heading: &'static str,
    pub settings_lang_desc: &'static str,
    pub label_app_language: &'static str,
    pub tooltip_app_language: &'static str,
    pub btn_save_default: &'static str,
    pub tooltip_save_default: &'static str,
    pub btn_reset_defaults: &'static str,
    pub tooltip_reset_defaults: &'static str,
    pub msg_saved_defaults: &'static str,
    pub msg_save_failed: &'static str,

    pub log_saved_pct: &'static str,
    pub log_images: &'static str,
    pub log_resized: &'static str,
    pub log_alt_removed: &'static str,
    pub log_fonts_removed: &'static str,
    pub log_layout_removed: &'static str,
    pub log_repair: &'static str,
    pub log_cleanup: &'static str,
    pub log_image_report: &'static str,
    pub log_duplicates_removed: &'static str,
    pub log_unused_removed: &'static str,
    pub log_grayscale: &'static str,
    pub log_no_text_issues: &'static str,
    pub log_preview_failed: &'static str,
    pub log_validated: &'static str,
    pub log_failed: &'static str,
}
