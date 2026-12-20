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
    pub remove_unused_css: bool,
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
            remove_unused_css: false,
            repair: false,
            clean: false,
            categories: [true; 5],
            duplicates: false,
            unused: false,
            grayscale: false,
        }
    }
}

#[derive(Debug, Default)]
pub struct Stats {
    pub images: usize,
    pub resized: usize,
    pub alt_stripped: usize,
    pub os_artifacts_removed: usize,
    pub fonts_removed: usize,
    pub layout_rules_removed: usize,
    pub unused_css_rules_removed: usize,
    pub unused_stylesheets_removed: usize,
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
        match self {
            Self::Light => lang.theme_light_label(),
            Self::Dark => lang.theme_dark_label(),
        }
    }

    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AppPrefs {
    pub default_width: u32,
    pub default_height: u32,
    pub language: Option<Language>,
    pub theme: Option<AppTheme>,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            default_width: DEFAULT_MAX_WIDTH,
            default_height: DEFAULT_MAX_HEIGHT,
            language: None,
            theme: None,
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

fn non_empty_path(val: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    let raw = val?;
    if raw.is_empty() {
        return None;
    }
    if let Some(s) = raw.to_str() {
        if s.trim().is_empty() {
            return None;
        }
    }
    Some(PathBuf::from(raw))
}

pub fn resolve_settings_path(
    os: &str,
    home: Option<&std::ffi::OsStr>,
    appdata: Option<&std::ffi::OsStr>,
    localappdata: Option<&std::ffi::OsStr>,
    userprofile: Option<&std::ffi::OsStr>,
    xdg_config_home: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    match os {
        "macos" => {
            let base = non_empty_path(home)?;
            Some(
                base.join("Library")
                    .join("Application Support")
                    .join("io.github.rustednewfie.nuflow-epub-optimizer")
                    .join("settings.cfg"),
            )
        }
        "windows" => {
            let base = non_empty_path(appdata)
                .or_else(|| non_empty_path(localappdata))
                .or_else(|| {
                    non_empty_path(userprofile).map(|p| p.join("AppData").join("Roaming"))
                })?;
            Some(
                base.join("io.github.rustednewfie.nuflow-epub-optimizer")
                    .join("settings.cfg"),
            )
        }
        _ => {
            let config_base = non_empty_path(xdg_config_home)
                .filter(|p| p.is_absolute() || p.to_string_lossy().starts_with('/'))
                .or_else(|| non_empty_path(home).map(|h| h.join(".config")))?;
            Some(
                config_base
                    .join("nuflow-epub-optimizer")
                    .join("settings.cfg"),
            )
        }
    }
}

pub fn default_settings_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME");
    let appdata = std::env::var_os("APPDATA");
    let localappdata = std::env::var_os("LOCALAPPDATA");
    let userprofile = std::env::var_os("USERPROFILE");
    let xdg = std::env::var_os("XDG_CONFIG_HOME");
    resolve_settings_path(
        std::env::consts::OS,
        home.as_deref(),
        appdata.as_deref(),
        localappdata.as_deref(),
        userprofile.as_deref(),
        xdg.as_deref(),
    )
}

pub fn load_saved_prefs_from(path: &Path) -> AppPrefs {
    let Ok(content) = std::fs::read_to_string(path) else {
        return AppPrefs::default();
    };
    let mut w_str = None;
    let mut h_str = None;
    let mut lang = None;
    let mut theme = None;
    for line in content.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        match k.trim() {
            "default_width" => w_str = Some(v.trim()),
            "default_height" => h_str = Some(v.trim()),
            "language" => lang = Language::from_locale(v.trim()),
            "theme" => theme = AppTheme::from_key(v.trim()),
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
    }
}

pub fn save_prefs_to(
    path: &Path,
    width_input: &str,
    height_input: &str,
    language: Option<Language>,
    theme: Option<AppTheme>,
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
    std::fs::write(path, body).map_err(|e| format!("{}: {e}", tr.msg_save_failed))?;
    Ok(AppPrefs {
        default_width: w,
        default_height: h,
        language,
        theme,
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
    tr: &Translations,
) -> Result<AppPrefs, String> {
    let path = default_settings_path().ok_or_else(|| tr.msg_save_failed.to_string())?;
    save_prefs_to(&path, width_input, height_input, language, theme, tr)
}
