use crate::i18n::{Language, Translations};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const DEFAULT_MAX_WIDTH: u32 = 800;
pub const DEFAULT_MAX_HEIGHT: u32 = 1280;
pub const MIN_MAX_WIDTH: u32 = 240;
pub const MAX_MAX_WIDTH: u32 = 4_320;
pub const MIN_MAX_HEIGHT: u32 = 320;
pub const MAX_MAX_HEIGHT: u32 = 7_680;
pub const DIMENSION_RANGE_INFO: &str = "Allowed range: width 240–4,320 px, height 320–7,680 px.";

pub type Entry = (String, Vec<u8>, bool);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OutputFormat {
    #[default]
    Webp,
    Jpeg,
    Png,
}

impl OutputFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Webp => "webp",
            Self::Jpeg => "jpg",
            Self::Png => "png",
        }
    }

    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Webp => "image/webp",
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Webp => "WebP",
            Self::Jpeg => "JPEG",
            Self::Png => "PNG",
        }
    }

    pub fn output_suffix(self) -> &'static str {
        match self {
            Self::Webp => "webp",
            Self::Jpeg => "jpeg",
            Self::Png => "png",
        }
    }

    pub fn matches_path(self, path: &str) -> bool {
        let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        match self {
            Self::Webp => ext == "webp",
            Self::Jpeg => ext == "jpg" || ext == "jpeg",
            Self::Png => ext == "png",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub format: OutputFormat,
    pub lossless: bool,
    pub quality: f32,
    pub limits: Option<(u32, u32)>,
    pub remove_fonts: bool,
    pub drop_layout: bool,
    pub repair: bool,
    pub clean: bool,
    pub categories: [bool; 5],
    pub duplicates: bool,
    pub unused: bool,
    pub grayscale: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            format: OutputFormat::Webp,
            lossless: false,
            quality: 80.0,
            limits: Some((DEFAULT_MAX_WIDTH, DEFAULT_MAX_HEIGHT)),
            remove_fonts: true,
            drop_layout: false,
            repair: false,
            clean: false,
            categories: [true; 5],
            duplicates: false,
            unused: false,
            grayscale: false,
        }
    }
}

#[derive(Default)]
pub struct Stats {
    pub images: usize,
    pub resized: usize,
    pub alt_stripped: usize,
    pub fonts_removed: usize,
    pub layout_rules_removed: usize,
    pub repair_issues: usize,
    pub clean_issues: usize,
    pub details: BTreeMap<String, usize>,
    pub duplicates: usize,
    pub unused: usize,
    pub grayscale: usize,
}

impl Stats {
    pub fn report(&self) -> String {
        self.report_with_empty("No selected text issues found")
    }

    pub fn report_with_empty(&self, empty_msg: &str) -> String {
        if self.details.is_empty() {
            return empty_msg.into();
        }
        self.details
            .iter()
            .map(|(k, v)| format!("  {k}: {v}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AppTheme {
    #[default]
    Light,
    Dark,
}

impl AppTheme {
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "light" | "paper" | "white" => Some(Self::Light),
            "dark" | "inverted" | "black" => Some(Self::Dark),
            _ => None,
        }
    }

    pub const fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Self::Light, Language::Pl) => "⚪ E-Ink Papier (Jasny)",
            (Self::Dark, Language::Pl) => "⚫ E-Ink Odwrócony (Ciemny)",
            (Self::Light, Language::De) => "⚪ E-Ink Papier (Hell)",
            (Self::Dark, Language::De) => "⚫ E-Ink Invertiert (Dunkel)",
            (Self::Light, Language::Fr) => "⚪ E-Ink Papier (Clair)",
            (Self::Dark, Language::Fr) => "⚫ E-Ink Inversé (Sombre)",
            (Self::Light, Language::Es) => "⚪ E-Ink Papel (Claro)",
            (Self::Dark, Language::Es) => "⚫ E-Ink Invertido (Oscuro)",
            (Self::Light, _) => "⚪ E-Ink Paper (Light)",
            (Self::Dark, _) => "⚫ E-Ink Inverted (Dark)",
        }
    }

    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AppIconChoice {
    #[default]
    LineArtSquircle,
    WoodcutHalftone,
    MinimalSilhouette,
}

impl AppIconChoice {
    pub const ALL: [Self; 3] = [
        Self::LineArtSquircle,
        Self::WoodcutHalftone,
        Self::MinimalSilhouette,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LineArtSquircle => "lineart_squircle",
            Self::WoodcutHalftone => "woodcut_halftone",
            Self::MinimalSilhouette => "minimal_silhouette",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "1" | "lineart" | "lineart_squircle" | "squircle" => Some(Self::LineArtSquircle),
            "2" | "woodcut" | "woodcut_halftone" | "linocut" => Some(Self::WoodcutHalftone),
            "3" | "minimal" | "minimal_silhouette" | "silhouette" => Some(Self::MinimalSilhouette),
            _ => None,
        }
    }

    pub const fn png_bytes(self) -> &'static [u8] {
        match self {
            Self::LineArtSquircle => include_bytes!("../assets/icon_lineart_squircle.png"),
            Self::WoodcutHalftone => include_bytes!("../assets/icon_woodcut_halftone.png"),
            Self::MinimalSilhouette => include_bytes!("../assets/icon_minimal_silhouette.png"),
        }
    }

    pub const fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Self::LineArtSquircle, Language::Pl) => "1. Konturowa (Domyślna)",
            (Self::WoodcutHalftone, Language::Pl) => "2. Drzeworyt",
            (Self::MinimalSilhouette, Language::Pl) => "3. Minimalna (Sylwetka)",
            (Self::LineArtSquircle, Language::De) => "1. Linienkunst (Standard)",
            (Self::WoodcutHalftone, Language::De) => "2. Holzschnitt",
            (Self::MinimalSilhouette, Language::De) => "3. Minimalistisch (Umriss)",
            (Self::LineArtSquircle, Language::Fr) => "1. Trait moderne (Défaut)",
            (Self::WoodcutHalftone, Language::Fr) => "2. Gravure sur bois",
            (Self::MinimalSilhouette, Language::Fr) => "3. Silhouette minimale",
            (Self::LineArtSquircle, Language::Es) => "1. Línea moderna (Predet.)",
            (Self::WoodcutHalftone, Language::Es) => "2. Xilografía",
            (Self::MinimalSilhouette, Language::Es) => "3. Silueta mínima",
            (Self::LineArtSquircle, _) => "1. Line-Art (Default)",
            (Self::WoodcutHalftone, _) => "2. Woodcut",
            (Self::MinimalSilhouette, _) => "3. Minimal (Silhouette)",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AppPrefs {
    pub default_width: u32,
    pub default_height: u32,
    pub language: Option<Language>,
    pub theme: Option<AppTheme>,
    pub app_icon: Option<AppIconChoice>,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            default_width: DEFAULT_MAX_WIDTH,
            default_height: DEFAULT_MAX_HEIGHT,
            language: None,
            theme: None,
            app_icon: None,
        }
    }
}

pub fn validate_dimensions_localized(
    width: &str,
    height: &str,
    tr: &Translations,
) -> Result<(u32, u32), String> {
    let w = width
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|v| (MIN_MAX_WIDTH..=MAX_MAX_WIDTH).contains(v));
    let h = height
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|v| (MIN_MAX_HEIGHT..=MAX_MAX_HEIGHT).contains(v));

    match (w, h) {
        (Some(w), Some(h)) => Ok((w, h)),
        (None, Some(_)) => Err(tr.err_width_range.to_string()),
        (Some(_), None) => Err(tr.err_height_range.to_string()),
        (None, None) => Err(tr.err_both_range.to_string()),
    }
}

pub fn validate_dimensions(width: &str, height: &str) -> Result<(u32, u32), String> {
    validate_dimensions_localized(width, height, Language::En.tr())
}

pub fn default_settings_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let base = PathBuf::from(home);
    #[cfg(target_os = "macos")]
    {
        Some(
            base.join("Library")
                .join("Application Support")
                .join("io.github.rustednewfie.nuflow-epub-optimizer")
                .join("settings.cfg"),
        )
    }
    #[cfg(not(target_os = "macos"))]
    {
        Some(
            base.join(".config")
                .join("nuflow-epub-optimizer")
                .join("settings.cfg"),
        )
    }
}

pub fn load_saved_prefs_from(path: &Path) -> AppPrefs {
    let Ok(content) = std::fs::read_to_string(path) else {
        return AppPrefs::default();
    };
    let mut w_str = None;
    let mut h_str = None;
    let mut lang = None;
    let mut theme = None;
    let mut app_icon = None;
    for line in content.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        match k.trim() {
            "default_width" => w_str = Some(v.trim()),
            "default_height" => h_str = Some(v.trim()),
            "language" => lang = Language::from_locale(v.trim()),
            "theme" => theme = AppTheme::from_key(v.trim()),
            "app_icon" => app_icon = AppIconChoice::from_key(v.trim()),
            _ => {}
        }
    }
    let (default_width, default_height) = match (w_str, h_str) {
        (Some(w), Some(h)) => validate_dimensions_localized(w, h, Language::En.tr())
            .unwrap_or((DEFAULT_MAX_WIDTH, DEFAULT_MAX_HEIGHT)),
        _ => (DEFAULT_MAX_WIDTH, DEFAULT_MAX_HEIGHT),
    };
    AppPrefs {
        default_width,
        default_height,
        language: lang,
        theme,
        app_icon,
    }
}

pub fn save_prefs_to(
    path: &Path,
    width_input: &str,
    height_input: &str,
    language: Option<Language>,
    theme: Option<AppTheme>,
    app_icon: Option<AppIconChoice>,
    tr: &Translations,
) -> Result<AppPrefs, String> {
    let (w, h) = validate_dimensions_localized(width_input, height_input, tr)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", tr.msg_save_failed))?;
    }
    let mut body = format!("default_width={w}\ndefault_height={h}\n");
    if let Some(lang) = language {
        body.push_str(&format!("language={}\n", lang.code()));
    }
    if let Some(th) = theme {
        body.push_str(&format!("theme={}\n", th.as_str()));
    }
    if let Some(icon) = app_icon {
        body.push_str(&format!("app_icon={}\n", icon.as_str()));
    }
    std::fs::write(path, body).map_err(|e| format!("{}: {e}", tr.msg_save_failed))?;
    Ok(AppPrefs {
        default_width: w,
        default_height: h,
        language,
        theme,
        app_icon,
    })
}

pub fn load_saved_prefs() -> AppPrefs {
    default_settings_path()
        .as_deref()
        .map(load_saved_prefs_from)
        .unwrap_or_default()
}

pub fn save_prefs(
    width_input: &str,
    height_input: &str,
    language: Option<Language>,
    theme: Option<AppTheme>,
    app_icon: Option<AppIconChoice>,
    tr: &Translations,
) -> Result<AppPrefs, String> {
    let path = default_settings_path().ok_or_else(|| tr.msg_save_failed.to_string())?;
    save_prefs_to(
        &path,
        width_input,
        height_input,
        language,
        theme,
        app_icon,
        tr,
    )
}
