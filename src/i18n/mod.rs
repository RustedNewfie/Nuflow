mod extra;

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

pub fn decode_utf16_nul_terminated(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn parse_utf16_multi_sz(buf: &[u16]) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0usize;
    for (idx, &ch) in buf.iter().enumerate() {
        if ch == 0 {
            if idx == start {
                return out;
            }
            let s = String::from_utf16_lossy(&buf[start..idx]);
            if !s.trim().is_empty() {
                out.push(s);
            }
            start = idx + 1;
        }
    }
    if start < buf.len() {
        let tail = String::from_utf16_lossy(&buf[start..]);
        if !tail.trim().is_empty() {
            out.push(tail);
        }
    }
    out
}

pub fn parse_windows_locale_name(raw: &str) -> Option<Language> {
    Language::from_locale(raw.trim_end_matches('\0'))
}

pub fn detect_language_from_candidates(candidates: &[&str]) -> Option<Language> {
    candidates.iter().find_map(|c| Language::from_locale(c))
}

#[cfg(target_os = "windows")]
fn detect_windows_language() -> Option<Language> {
    const MUI_LANGUAGE_NAME: u32 = 0x8;
    const LOCALE_NAME_MAX_LENGTH: usize = 85;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserPreferredUILanguages(
            dw_flags: u32,
            pul_num_languages: *mut u32,
            pwsz_languages_buffer: *mut u16,
            pcch_languages_buffer: *mut u32,
        ) -> i32;
        fn GetUserDefaultLocaleName(lp_locale_name: *mut u16, cch_locale_name: i32) -> i32;
    }

    let mut num_langs: u32 = 0;
    let mut buf_len: u32 = 0;
    // SAFETY: Querying required buffer length with a null output pointer is documented by Win32.
    let ok = unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut num_langs,
            std::ptr::null_mut(),
            &mut buf_len,
        )
    };
    const MAX_LOCALE_BUF_LEN: u32 = 4096;
    if ok != 0 && buf_len > 0 && buf_len <= MAX_LOCALE_BUF_LEN {
        let mut buf = vec![0u16; buf_len as usize];
        // SAFETY: `buf` has capacity `buf_len` UTF-16 code units matching the queried size.
        let filled = unsafe {
            GetUserPreferredUILanguages(
                MUI_LANGUAGE_NAME,
                &mut num_langs,
                buf.as_mut_ptr(),
                &mut buf_len,
            )
        };
        if filled != 0 {
            for tag in parse_utf16_multi_sz(&buf) {
                if let Some(lang) = parse_windows_locale_name(&tag) {
                    return Some(lang);
                }
            }
        }
    }

    let mut locale_buf = [0u16; LOCALE_NAME_MAX_LENGTH];
    // SAFETY: `locale_buf` holds `LOCALE_NAME_MAX_LENGTH` UTF-16 code units as required by Win32.
    let written =
        unsafe { GetUserDefaultLocaleName(locale_buf.as_mut_ptr(), LOCALE_NAME_MAX_LENGTH as i32) };
    if written > 0 {
        let len = (written as usize).min(LOCALE_NAME_MAX_LENGTH);
        let name = decode_utf16_nul_terminated(&locale_buf[..len]);
        return parse_windows_locale_name(&name);
    }
    None
}

#[cfg(any(target_os = "macos", all(test, unix)))]
fn run_command_with_timeout(
    program: &str,
    args: &[&str],
    timeout: std::time::Duration,
) -> Option<Vec<u8>> {
    use std::io::Read;
    const MAX_CMD_STDOUT_BYTES: usize = 1024 * 1024;
    let mut child = std::process::Command::new(program)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let mut pipe = child.stdout.take()?;
    let reader_handle = std::thread::spawn(move || -> std::io::Result<Option<Vec<u8>>> {
        let mut out = Vec::new();
        let mut buf = [0u8; 8192];
        let mut oversized = false;
        loop {
            match pipe.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if !oversized {
                        if out.len().saturating_add(n) > MAX_CMD_STDOUT_BYTES {
                            oversized = true;
                        } else {
                            out.extend_from_slice(&buf[..n]);
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok((!oversized).then_some(out))
    });
    let deadline = std::time::Instant::now() + timeout;
    let success = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = reader_handle.join();
                    return None;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader_handle.join();
                return None;
            }
        }
    };
    let out = reader_handle.join().ok()?.ok()??;
    if !success {
        return None;
    }
    Some(out)
}

#[cfg(target_os = "macos")]
fn run_defaults_read(key: &str) -> Option<Vec<u8>> {
    run_command_with_timeout(
        "/usr/bin/defaults",
        &["read", "-g", key],
        std::time::Duration::from_secs(2),
    )
}

#[cfg(target_os = "macos")]
fn detect_macos_language() -> Option<Language> {
    // Read the *global* preferred languages first. CFLocaleCopyPreferredLanguages
    // is filtered by the localizations the bundle declares (and any per-app
    // language assignment macOS made for it), which made Nuflow start in French
    // on a Polish system when Info.plist declared no CFBundleLocalizations.
    // `defaults read -g` returns the user's system list unfiltered, matching
    // Nufolio. CFLocale remains as a fallback below.
    for key in ["AppleLanguages", "AppleLocale"] {
        // NF2-11: absolute path (no PATH lookup on the startup path) and a
        // hard timeout so a hung `defaults` cannot stall first launch.
        if let Some(stdout) = run_defaults_read(key) {
            let text = String::from_utf8_lossy(&stdout);
            if let Some(lang) = parse_macos_apple_languages(&text) {
                return Some(lang);
            }
        }
    }

    use std::ffi::{c_char, c_void};

    type CFTypeRef = *const c_void;
    type CFArrayRef = *const c_void;
    type CFStringRef = *const c_void;
    type CFIndex = isize;
    type CFTypeID = usize;
    type CFStringEncoding = u32;
    const K_CF_STRING_ENCODING_UTF8: CFStringEncoding = 0x0800_0100;

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFLocaleCopyPreferredLanguages() -> CFArrayRef;
        fn CFArrayGetCount(the_array: CFArrayRef) -> CFIndex;
        fn CFArrayGetValueAtIndex(the_array: CFArrayRef, idx: CFIndex) -> CFTypeRef;
        fn CFGetTypeID(cf: CFTypeRef) -> CFTypeID;
        fn CFStringGetTypeID() -> CFTypeID;
        fn CFStringGetCString(
            the_string: CFStringRef,
            buffer: *mut c_char,
            buffer_size: CFIndex,
            encoding: CFStringEncoding,
        ) -> u8;
        fn CFRelease(cf: CFTypeRef);
    }

    struct CfGuard(CFTypeRef);
    impl Drop for CfGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` came from a CoreFoundation `Copy` function and is non-null.
                unsafe { CFRelease(self.0) };
            }
        }
    }

    // SAFETY: `CFLocaleCopyPreferredLanguages` takes no arguments and returns an owned CFArrayRef or null.
    let langs_arr = unsafe { CFLocaleCopyPreferredLanguages() };
    if langs_arr.is_null() {
        return None;
    }
    let _guard = CfGuard(langs_arr);
    // SAFETY: `langs_arr` is a valid non-null CFArrayRef guarded until return.
    let count = unsafe { CFArrayGetCount(langs_arr) }.clamp(0, 128);
    // SAFETY: Pure type-ID query returning the static CFString type ID.
    let str_type_id = unsafe { CFStringGetTypeID() };
    let mut buf = [0u8; 128];
    for idx in 0..count {
        // SAFETY: `idx` is within `0..count` and `langs_arr` is valid.
        let item = unsafe { CFArrayGetValueAtIndex(langs_arr, idx) };
        if item.is_null() {
            continue;
        }
        // SAFETY: `item` is a valid non-null CFTypeRef retained by `langs_arr`.
        if unsafe { CFGetTypeID(item) } != str_type_id {
            continue;
        }
        // SAFETY: Verified `item` is a CFStringRef and `buf` holds 128 writable bytes.
        let ok = unsafe {
            CFStringGetCString(
                item,
                buf.as_mut_ptr().cast::<c_char>(),
                buf.len() as CFIndex,
                K_CF_STRING_ENCODING_UTF8,
            )
        };
        if ok != 0 {
            let nul = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
            if let Ok(tag) = std::str::from_utf8(&buf[..nul]) {
                if let Some(lang) = Language::from_locale(tag) {
                    return Some(lang);
                }
            }
        }
    }
    None
}

pub fn detect_system_language() -> Language {
    #[cfg(target_os = "macos")]
    {
        if let Some(lang) = detect_macos_language() {
            return lang;
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Some(lang) = detect_windows_language() {
            return lang;
        }
    }

    let env_vals: Vec<String> = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .collect();
    let refs: Vec<&str> = env_vals.iter().map(String::as_str).collect();
    detect_language_from_candidates(&refs).unwrap_or(Language::En)
}

pub struct Translations {
    pub menu_about: &'static str,
    pub menu_settings: &'static str,
    pub menu_hide: &'static str,
    pub menu_quit: &'static str,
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
    pub tooltip_quality: &'static str,
    pub unit_px: &'static str,
    pub tooltip_dimensions: &'static str,
    pub btn_use_default: &'static str,
    pub tooltip_use_default: &'static str,
    pub chk_remove_fonts: &'static str,
    pub tooltip_remove_fonts: &'static str,
    pub note_standard_cleanup: &'static str,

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
    pub about_desc: &'static str,
    pub label_version: &'static str,
    pub label_website: &'static str,
    pub label_email: &'static str,
    pub label_companion_apps: &'static str,
    pub about_star_text: &'static str,
    pub btn_star_github: &'static str,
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

    pub log_images: &'static str,
    pub log_resized: &'static str,
    pub log_alt_removed: &'static str,
    pub log_fonts_removed: &'static str,
    pub log_layout_removed: &'static str,
    pub log_repair: &'static str,
    pub log_cleanup: &'static str,
    pub log_duplicates_removed: &'static str,
    pub log_unused_removed: &'static str,
    pub log_grayscale: &'static str,
    pub log_preview_failed: &'static str,
    pub log_failed: &'static str,
}

#[cfg(all(test, unix))]
mod tests {
    use super::run_command_with_timeout;

    #[test]
    fn command_timeout_drains_large_stdout_and_reaps_hung_children() {
        let big = run_command_with_timeout(
            "/bin/sh",
            &[
                "-c",
                "awk 'BEGIN{for(i=0;i<3000;i++) printf \"123456789012345678901234567890\\n\"}'",
            ],
            std::time::Duration::from_secs(5),
        );
        let bytes = big.expect("large >64KiB stdout should drain without deadlocking");
        assert!(bytes.len() > 64 * 1024, "len={}", bytes.len());

        let hung = run_command_with_timeout(
            "/bin/sh",
            &["-c", "sleep 10"],
            std::time::Duration::from_millis(50),
        );
        assert!(hung.is_none(), "hung process must time out and be killed");
    }
}
