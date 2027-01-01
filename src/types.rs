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

/// Case-folded, normalization-insensitive key for filename collision checks.
///
/// Lowercases (full Unicode), maps `ß`/`ς` to their case-fold equivalents, and
/// decomposes common precomposed Latin/Greek/Cyrillic letters to base + combining
/// mark so NFC and NFD spellings of the same name collide, matching the behaviour
/// of case-insensitive, normalization-insensitive filesystems (default macOS and
/// Windows volumes). Scripts outside the decomposition table are case-folded only.
fn decompose_collision_char(ch: char) -> Option<&'static str> {
    // Exact Unicode NFD decompositions for Latin (including Vietnamese),
    // Greek, and Cyrillic lowercase forms so NFC/NFD filenames collide cleanly.
    Some(match ch {
        '\u{e0}' => "a\u{300}",
        '\u{e1}' => "a\u{301}",
        '\u{e2}' => "a\u{302}",
        '\u{e3}' => "a\u{303}",
        '\u{e4}' => "a\u{308}",
        '\u{e5}' => "a\u{30a}",
        '\u{e7}' => "c\u{327}",
        '\u{e8}' => "e\u{300}",
        '\u{e9}' => "e\u{301}",
        '\u{ea}' => "e\u{302}",
        '\u{eb}' => "e\u{308}",
        '\u{ec}' => "i\u{300}",
        '\u{ed}' => "i\u{301}",
        '\u{ee}' => "i\u{302}",
        '\u{ef}' => "i\u{308}",
        '\u{f1}' => "n\u{303}",
        '\u{f2}' => "o\u{300}",
        '\u{f3}' => "o\u{301}",
        '\u{f4}' => "o\u{302}",
        '\u{f5}' => "o\u{303}",
        '\u{f6}' => "o\u{308}",
        '\u{f9}' => "u\u{300}",
        '\u{fa}' => "u\u{301}",
        '\u{fb}' => "u\u{302}",
        '\u{fc}' => "u\u{308}",
        '\u{fd}' => "y\u{301}",
        '\u{ff}' => "y\u{308}",
        '\u{101}' => "a\u{304}",
        '\u{103}' => "a\u{306}",
        '\u{105}' => "a\u{328}",
        '\u{107}' => "c\u{301}",
        '\u{109}' => "c\u{302}",
        '\u{10b}' => "c\u{307}",
        '\u{10d}' => "c\u{30c}",
        '\u{10f}' => "d\u{30c}",
        '\u{113}' => "e\u{304}",
        '\u{115}' => "e\u{306}",
        '\u{117}' => "e\u{307}",
        '\u{119}' => "e\u{328}",
        '\u{11b}' => "e\u{30c}",
        '\u{11d}' => "g\u{302}",
        '\u{11f}' => "g\u{306}",
        '\u{121}' => "g\u{307}",
        '\u{123}' => "g\u{327}",
        '\u{125}' => "h\u{302}",
        '\u{129}' => "i\u{303}",
        '\u{12b}' => "i\u{304}",
        '\u{12d}' => "i\u{306}",
        '\u{12f}' => "i\u{328}",
        '\u{135}' => "j\u{302}",
        '\u{137}' => "k\u{327}",
        '\u{13a}' => "l\u{301}",
        '\u{13c}' => "l\u{327}",
        '\u{13e}' => "l\u{30c}",
        '\u{144}' => "n\u{301}",
        '\u{146}' => "n\u{327}",
        '\u{148}' => "n\u{30c}",
        '\u{14d}' => "o\u{304}",
        '\u{14f}' => "o\u{306}",
        '\u{151}' => "o\u{30b}",
        '\u{155}' => "r\u{301}",
        '\u{157}' => "r\u{327}",
        '\u{159}' => "r\u{30c}",
        '\u{15b}' => "s\u{301}",
        '\u{15d}' => "s\u{302}",
        '\u{15f}' => "s\u{327}",
        '\u{161}' => "s\u{30c}",
        '\u{163}' => "t\u{327}",
        '\u{165}' => "t\u{30c}",
        '\u{169}' => "u\u{303}",
        '\u{16b}' => "u\u{304}",
        '\u{16d}' => "u\u{306}",
        '\u{16f}' => "u\u{30a}",
        '\u{171}' => "u\u{30b}",
        '\u{173}' => "u\u{328}",
        '\u{175}' => "w\u{302}",
        '\u{177}' => "y\u{302}",
        '\u{17a}' => "z\u{301}",
        '\u{17c}' => "z\u{307}",
        '\u{17e}' => "z\u{30c}",
        '\u{1a1}' => "o\u{31b}",
        '\u{1b0}' => "u\u{31b}",
        '\u{3ac}' => "\u{3b1}\u{301}",
        '\u{3ad}' => "\u{3b5}\u{301}",
        '\u{3ae}' => "\u{3b7}\u{301}",
        '\u{3af}' => "\u{3b9}\u{301}",
        '\u{3cc}' => "\u{3bf}\u{301}",
        '\u{3cd}' => "\u{3c5}\u{301}",
        '\u{3ce}' => "\u{3c9}\u{301}",
        '\u{3ca}' => "\u{3b9}\u{308}",
        '\u{3cb}' => "\u{3c5}\u{308}",
        '\u{450}' => "\u{435}\u{300}",
        '\u{451}' => "\u{435}\u{308}",
        '\u{453}' => "\u{433}\u{301}",
        '\u{457}' => "\u{456}\u{308}",
        '\u{45c}' => "\u{43a}\u{301}",
        '\u{45d}' => "\u{438}\u{300}",
        '\u{45e}' => "\u{443}\u{306}",
        '\u{439}' => "\u{438}\u{306}",
        '\u{1ea1}' => "a\u{323}",
        '\u{1ea3}' => "a\u{309}",
        '\u{1ea5}' => "a\u{302}\u{301}",
        '\u{1ea7}' => "a\u{302}\u{300}",
        '\u{1ea9}' => "a\u{302}\u{309}",
        '\u{1eab}' => "a\u{302}\u{303}",
        '\u{1ead}' => "a\u{323}\u{302}",
        '\u{1eaf}' => "a\u{306}\u{301}",
        '\u{1eb1}' => "a\u{306}\u{300}",
        '\u{1eb3}' => "a\u{306}\u{309}",
        '\u{1eb5}' => "a\u{306}\u{303}",
        '\u{1eb7}' => "a\u{323}\u{306}",
        '\u{1eb9}' => "e\u{323}",
        '\u{1ebb}' => "e\u{309}",
        '\u{1ebd}' => "e\u{303}",
        '\u{1ebf}' => "e\u{302}\u{301}",
        '\u{1ec1}' => "e\u{302}\u{300}",
        '\u{1ec3}' => "e\u{302}\u{309}",
        '\u{1ec5}' => "e\u{302}\u{303}",
        '\u{1ec7}' => "e\u{323}\u{302}",
        '\u{1ec9}' => "i\u{309}",
        '\u{1ecb}' => "i\u{323}",
        '\u{1ecd}' => "o\u{323}",
        '\u{1ecf}' => "o\u{309}",
        '\u{1ed1}' => "o\u{302}\u{301}",
        '\u{1ed3}' => "o\u{302}\u{300}",
        '\u{1ed5}' => "o\u{302}\u{309}",
        '\u{1ed7}' => "o\u{302}\u{303}",
        '\u{1ed9}' => "o\u{323}\u{302}",
        '\u{1edb}' => "o\u{31b}\u{301}",
        '\u{1edd}' => "o\u{31b}\u{300}",
        '\u{1edf}' => "o\u{31b}\u{309}",
        '\u{1ee1}' => "o\u{31b}\u{303}",
        '\u{1ee3}' => "o\u{31b}\u{323}",
        '\u{1ee5}' => "u\u{323}",
        '\u{1ee7}' => "u\u{309}",
        '\u{1ee9}' => "u\u{31b}\u{301}",
        '\u{1eeb}' => "u\u{31b}\u{300}",
        '\u{1eed}' => "u\u{31b}\u{309}",
        '\u{1eef}' => "u\u{31b}\u{303}",
        '\u{1ef1}' => "u\u{31b}\u{323}",
        '\u{1ef3}' => "y\u{300}",
        '\u{1ef5}' => "y\u{323}",
        '\u{1ef7}' => "y\u{309}",
        '\u{1ef9}' => "y\u{303}",
        _ => return None,
    })
}

fn canonical_combining_class(ch: char) -> u8 {
    match ch {
        '\u{334}'..='\u{338}' => 1,
        '\u{321}'..='\u{322}' | '\u{327}'..='\u{328}' => 202,
        '\u{31b}' => 216,
        '\u{316}'..='\u{319}'
        | '\u{31c}'..='\u{320}'
        | '\u{323}'..='\u{326}'
        | '\u{329}'..='\u{333}'
        | '\u{339}'..='\u{33c}'
        | '\u{347}'..='\u{349}'
        | '\u{34d}'..='\u{34e}'
        | '\u{353}'..='\u{356}'
        | '\u{359}'..='\u{35a}' => 220,
        '\u{300}'..='\u{314}'
        | '\u{33d}'..='\u{344}'
        | '\u{346}'
        | '\u{34a}'..='\u{34c}'
        | '\u{350}'..='\u{352}'
        | '\u{357}'
        | '\u{35b}'
        | '\u{363}'..='\u{36f}' => 230,
        '\u{315}' | '\u{31a}' | '\u{358}' => 232,
        '\u{35c}' | '\u{35f}' | '\u{362}' => 233,
        '\u{35d}'..='\u{35e}' | '\u{360}'..='\u{361}' => 234,
        '\u{345}' => 240,
        _ => 0,
    }
}

pub fn collision_key(name: &str) -> String {
    let mut chars: Vec<char> = Vec::with_capacity(name.len());
    for ch in name.chars() {
        for lower in ch.to_lowercase() {
            match lower {
                'ß' => chars.extend(['s', 's']),
                'ς' => chars.push('σ'),
                _ => match decompose_collision_char(lower) {
                    Some(expanded) => chars.extend(expanded.chars()),
                    None => chars.push(lower),
                },
            }
        }
    }
    let mut i = 0;
    while i < chars.len() {
        if canonical_combining_class(chars[i]) == 0 {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && canonical_combining_class(chars[i]) != 0 {
            i += 1;
        }
        chars[start..i].sort_by_key(|&c| canonical_combining_class(c));
    }
    chars.into_iter().collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReaderPreset {
    pub id: &'static str,
    pub width: u32,
    pub height: u32,
    pub devices: &'static str,
    pub members: &'static [&'static str],
}

impl ReaderPreset {
    pub fn display_label(self, lang: Language) -> String {
        if self.id == "default" {
            format!(
                "{} × {} · {}",
                self.width,
                self.height,
                lang.preset_default_name()
            )
        } else {
            format!("{} × {} · {}", self.width, self.height, self.devices)
        }
    }

    pub fn hover_text(self, lang: Language) -> String {
        if self.members.is_empty() {
            self.display_label(lang)
        } else {
            format!(
                "{}\n• {}",
                self.display_label(lang),
                self.members.join("\n• ")
            )
        }
    }
}

pub const EINK_PRESETS: &[ReaderPreset] = &[
    ReaderPreset {
        id: "default",
        width: DEFAULT_MAX_WIDTH,
        height: DEFAULT_MAX_HEIGHT,
        devices: "Default / Universal",
        members: &["Universal default (800 × 1280)"],
    },
    ReaderPreset {
        id: "cp_480x800",
        width: 480,
        height: 800,
        devices: "3.97\"–4.3\" (8)",
        members: &[
            "Xteink X4",
            "Xteink X4 Pro / Classic",
            "M5PaperMono",
            "BOOX Picco",
            "Metalio E-Ink 4",
            "Seeed reTerminal Sticky",
            "Waveshare ESP32-S3-ePaper-3.97\"",
            "OnePage Reader",
        ],
    },
    ReaderPreset {
        id: "cp_528x792",
        width: 528,
        height: 792,
        devices: "Xteink X3 (3.7\")",
        members: &["Xteink X3 (3.7\", 259 PPI)"],
    },
    ReaderPreset {
        id: "cp_552x768",
        width: 552,
        height: 768,
        devices: "EEGO Read A4 (3.98\")",
        members: &["EEGO Read A4", "EEGO Read A4 Lite"],
    },
    ReaderPreset {
        id: "legacy_6",
        width: 600,
        height: 800,
        devices: "Legacy 6\" · 167 PPI (8)",
        members: &[
            "Kindle 1–5 / Keyboard",
            "Kindle 7 (2014)",
            "Kindle 8 (2016)",
            "Kindle 10 (2019)",
            "Kobo Touch / Mini",
            "Nook Simple Touch",
            "PocketBook Basic / Touch",
            "Tolino Page / Shine 1",
        ],
    },
    ReaderPreset {
        id: "cp_684x1216",
        width: 684,
        height: 1216,
        devices: "Metalio 4 Plus (4.7\")",
        members: &["Metalio E-Ink 4 Plus (4.7\", 297 PPI)"],
    },
    ReaderPreset {
        id: "phone_720x1440",
        width: 720,
        height: 1440,
        devices: "E-Ink Phone · 5.8\" (2)",
        members: &["Bigme Hibreak", "Bigme Hibreak S"],
    },
    ReaderPreset {
        id: "6_212",
        width: 758,
        height: 1024,
        devices: "6\" · 212 PPI (9)",
        members: &[
            "Kindle Paperwhite 1 (2012)",
            "Kindle Paperwhite 2 (2013)",
            "Kobo Nia",
            "Kobo Glo / Aura Ed. 2",
            "PocketBook Verse",
            "PocketBook Touch Lux 3 / 4 / 5",
            "inkBOOK Calypso Plus",
            "Tolino Shine 2",
            "Nook GlowLight (2013)",
        ],
    },
    ReaderPreset {
        id: "legacy_9_7",
        width: 824,
        height: 1200,
        devices: "Legacy 9.7\" · Kindle DX (2)",
        members: &["Kindle DX", "Kindle DX Graphite"],
    },
    ReaderPreset {
        id: "phone_824x1648",
        width: 824,
        height: 1648,
        devices: "E-Ink Phone · 6.1\"–6.13\" (4)",
        members: &[
            "BOOX Palma",
            "BOOX Palma 2",
            "Hisense A9",
            "Bigme Hibreak Pro",
        ],
    },
    ReaderPreset {
        id: "9_7_150",
        width: 825,
        height: 1200,
        devices: "9.7\" · PocketBook InkPad Lite",
        members: &["PocketBook InkPad Lite (9.7\", 150 PPI)"],
    },
    ReaderPreset {
        id: "6_300",
        width: 1072,
        height: 1448,
        devices: "6\" · 300 PPI (15)",
        members: &[
            "Kindle Basic 11 (2022 / 2024)",
            "Kindle Paperwhite 3 (2015)",
            "Kindle Paperwhite 4 (2018)",
            "Kindle Voyage",
            "Kobo Clara BW",
            "Kobo Clara Colour",
            "Kobo Clara 2E",
            "Kobo Clara HD",
            "Kobo Glo HD",
            "PocketBook Verse Pro",
            "PocketBook Verse Pro Color",
            "Nook GlowLight 4 / 4e",
            "Tolino Shine 3 / 4 / 5",
            "Tolino Shine Color",
            "BOOX Poke 5 / Go 6",
        ],
    },
    ReaderPreset {
        id: "6_8_265",
        width: 1080,
        height: 1430,
        devices: "6.8\" · Kobo Aura H2O (2)",
        members: &["Kobo Aura H2O", "Kobo Aura H2O Ed. 2"],
    },
    ReaderPreset {
        id: "6_8_300",
        width: 1236,
        height: 1648,
        devices: "6.8\" · 300 PPI (3)",
        members: &[
            "Kindle Paperwhite 5 (11th gen, 2021)",
            "Kindle Paperwhite Signature Ed.",
            "Meebook M7",
        ],
    },
    ReaderPreset {
        id: "7_300",
        width: 1264,
        height: 1680,
        devices: "7\" · 300 PPI (13)",
        members: &[
            "Kindle Paperwhite 6 (12th gen, 2024)",
            "Kindle Colorsoft",
            "Kindle Oasis 2 / 3",
            "Kobo Libra 2",
            "Kobo Libra Colour",
            "Kobo Libra H2O",
            "PocketBook Era",
            "PocketBook Era Color",
            "BOOX Page",
            "BOOX Go Color 7",
            "Tolino Vision 5 / 6",
            "Tolino Vision Color",
            "Bigme B751C",
        ],
    },
    ReaderPreset {
        id: "7_8_10_3",
        width: 1404,
        height: 1872,
        devices: "7.8\"–10.3\" · 227–300 PPI (14)",
        members: &[
            "PocketBook InkPad 3 / 4",
            "PocketBook InkPad Color 2 / 3",
            "PocketBook InkPad X",
            "Kobo Aura One",
            "Kobo Elipsa / Elipsa 2E",
            "reMarkable 2",
            "Supernote Nomad (A6 X2)",
            "BOOX Nova Air",
            "BOOX Tab Mini C",
            "BOOX Note Air 2 / 3",
            "Nook GlowLight Plus 7.8\"",
            "Fujitsu Quaderno A5 (Gen 2)",
            "Tolino Epos 2",
            "Tolino Epos 3",
        ],
    },
    ReaderPreset {
        id: "8_300",
        width: 1440,
        height: 1920,
        devices: "8\" · 300 PPI · Kobo Sage / Forma (2)",
        members: &["Kobo Sage", "Kobo Forma"],
    },
    ReaderPreset {
        id: "11_8",
        width: 1620,
        height: 2160,
        devices: "11.8\" · reMarkable Paper Pro",
        members: &["reMarkable Paper Pro (11.8\", 229 PPI)"],
    },
    ReaderPreset {
        id: "13_3_207",
        width: 1650,
        height: 2200,
        devices: "13.3\" · 207 PPI (4)",
        members: &[
            "BOOX Tab X",
            "BOOX Max Lumi 2",
            "Fujitsu Quaderno A4 (Gen 2 / 3C)",
            "Sony DPT-RP1",
        ],
    },
    ReaderPreset {
        id: "10_3_300",
        width: 1860,
        height: 2480,
        devices: "10.2\"–10.3\" · 300 PPI (5)",
        members: &[
            "Kindle Scribe (2022 / 2024)",
            "BOOX Go 10.3",
            "BOOX Note Air 3 C / 4 C",
            "BOOX Tab Ultra C / Pro",
            "Bigme InkNote Color+",
        ],
    },
    ReaderPreset {
        id: "10_7_300",
        width: 1920,
        height: 2560,
        devices: "10.7\" · 300 PPI (2)",
        members: &["Supernote Manta (A5 X2)", "Viwoods AiPaper"],
    },
    ReaderPreset {
        id: "13_3_300",
        width: 2400,
        height: 3200,
        devices: "13.3\" · 300 PPI · BOOX Note Max",
        members: &["BOOX Note Max (13.3\", 300 PPI)"],
    },
];

pub fn match_reader_preset(width: &str, height: &str) -> Option<&'static ReaderPreset> {
    let w = width.trim().parse::<u32>().ok()?;
    let h = height.trim().parse::<u32>().ok()?;
    EINK_PRESETS.iter().find(|p| p.width == w && p.height == h)
}

pub type Entry = (String, Vec<u8>, bool);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OutputFormat {
    Webp,
    #[default]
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

/// Named text-cleanup categories (NF-14), replacing the magic `[bool; 5]`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CleanCategories {
    pub invisible: bool,
    pub soft_hyphen: bool,
    pub ligatures: bool,
    pub repeated_spaces: bool,
    pub nbsp: bool,
}

impl Default for CleanCategories {
    fn default() -> Self {
        Self {
            invisible: true,
            soft_hyphen: true,
            ligatures: true,
            repeated_spaces: true,
            nbsp: true,
        }
    }
}

impl CleanCategories {
    pub const ALL: Self = Self {
        invisible: true,
        soft_hyphen: true,
        ligatures: true,
        repeated_spaces: true,
        nbsp: true,
    };
    pub const NONE: Self = Self {
        invisible: false,
        soft_hyphen: false,
        ligatures: false,
        repeated_spaces: false,
        nbsp: false,
    };

    pub fn as_array(self) -> [bool; 5] {
        [
            self.invisible,
            self.soft_hyphen,
            self.ligatures,
            self.repeated_spaces,
            self.nbsp,
        ]
    }

    pub fn from_array(a: [bool; 5]) -> Self {
        Self {
            invisible: a[0],
            soft_hyphen: a[1],
            ligatures: a[2],
            repeated_spaces: a[3],
            nbsp: a[4],
        }
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut bool> {
        match index {
            0 => Some(&mut self.invisible),
            1 => Some(&mut self.soft_hyphen),
            2 => Some(&mut self.ligatures),
            3 => Some(&mut self.repeated_spaces),
            4 => Some(&mut self.nbsp),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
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
    pub categories: CleanCategories,
    /// Opt-in: strip every `alt` attribute. Default false preserves meaningful
    /// alt text; only empty/filename-like alt is removed (NF-04).
    pub strip_alt: bool,
    pub duplicates: bool,
    pub unused: bool,
    pub grayscale: bool,
    pub append_format_suffix: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            format: OutputFormat::Jpeg,
            lossless: false,
            quality: 80.0,
            limits: Some((DEFAULT_MAX_WIDTH, DEFAULT_MAX_HEIGHT)),
            remove_fonts: true,
            drop_layout: false,
            remove_unused_css: false,
            repair: false,
            clean: false,
            categories: CleanCategories::ALL,
            strip_alt: false,
            duplicates: false,
            unused: false,
            grayscale: false,
            append_format_suffix: true,
        }
    }
}

impl Settings {
    /// Checked construction (NF2-09): validates before returning, so callers
    /// who build settings programmatically fail fast instead of at encode.
    pub fn checked(self) -> anyhow::Result<Self> {
        self.validate()?;
        Ok(self)
    }

    /// Reject invalid combinations before they reach encoders (NF-14).
    pub fn validate(&self) -> anyhow::Result<()> {
        use crate::errors::{ErrorCode, NuflowError};
        let bad = |detail: String| {
            anyhow::Error::new(NuflowError::new(ErrorCode::InvalidSettings, detail))
        };
        if !self.quality.is_finite() || !(1.0..=100.0).contains(&self.quality) {
            return Err(bad(format!(
                "Quality must be between 1 and 100, got {}",
                self.quality
            )));
        }
        if let Some((w, h)) = self.limits {
            if !(MIN_MAX_WIDTH..=MAX_MAX_WIDTH).contains(&w)
                || !(MIN_MAX_HEIGHT..=MAX_MAX_HEIGHT).contains(&h)
            {
                return Err(bad(format!("Image limits {w}x{h} outside allowed range")));
            }
        }
        if self.lossless && self.format == OutputFormat::Jpeg {
            return Err(bad("Lossless encoding is not available for JPEG".into()));
        }
        Ok(())
    }
}

/// Cooperative cancellation flag shared between UI, worker and pipeline (NF-05).
#[derive(Clone, Default, Debug)]
pub struct CancelToken(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn cancel(&self) {
        self.0.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
    pub fn check(&self) -> anyhow::Result<()> {
        if self.is_cancelled() {
            Err(anyhow::Error::new(crate::errors::NuflowError::new(
                crate::errors::ErrorCode::Cancelled,
                "Cancelled by user",
            )))
        } else {
            Ok(())
        }
    }
}

#[derive(Clone, Debug, Default)]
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
    /// Images kept byte-identical because conversion would lose content
    /// (animation, extra pages, CMYK) — NF-02.
    pub images_preserved: usize,
    /// Human-readable warnings (English detail), e.g. preserved/down-converted images.
    pub warnings: Vec<String>,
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
    pub append_format_suffix: bool,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            default_width: DEFAULT_MAX_WIDTH,
            default_height: DEFAULT_MAX_HEIGHT,
            language: None,
            theme: None,
            append_format_suffix: true,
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

const MAX_PREFS_BYTES: u64 = 64 * 1024;

enum PrefsReadError {
    NotFound,
    TooLarge,
    InvalidUtf8,
    Io(std::io::Error),
}

fn read_prefs_file_bounded(path: &Path) -> Result<String, PrefsReadError> {
    use std::io::Read;
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(PrefsReadError::NotFound),
        Err(e) => return Err(PrefsReadError::Io(e)),
    };
    let mut buf = Vec::new();
    match file.take(MAX_PREFS_BYTES + 1).read_to_end(&mut buf) {
        Ok(_) if buf.len() as u64 > MAX_PREFS_BYTES => return Err(PrefsReadError::TooLarge),
        Ok(_) => {}
        Err(e) => return Err(PrefsReadError::Io(e)),
    }
    String::from_utf8(buf).map_err(|_| PrefsReadError::InvalidUtf8)
}

pub(crate) fn load_saved_prefs_with_warning_from(path: &Path) -> (AppPrefs, Option<String>) {
    let content = match read_prefs_file_bounded(path) {
        Ok(text) => text,
        Err(PrefsReadError::NotFound) => return (AppPrefs::default(), None),
        Err(PrefsReadError::TooLarge) => {
            return (
                AppPrefs::default(),
                Some(format!(
                    "Ignoring oversized settings file {} (> {MAX_PREFS_BYTES} bytes)",
                    path.display()
                )),
            );
        }
        Err(PrefsReadError::InvalidUtf8) => {
            return (
                AppPrefs::default(),
                Some(format!(
                    "Ignoring non-UTF-8 settings file {}",
                    path.display()
                )),
            );
        }
        Err(PrefsReadError::Io(e)) => {
            return (
                AppPrefs::default(),
                Some(format!(
                    "Ignoring unreadable settings file {}: {e}",
                    path.display()
                )),
            );
        }
    };
    let mut w_str = None;
    let mut h_str = None;
    let mut lang = None;
    let mut language_explicit = false;
    let mut theme = None;
    let mut append_format_suffix = true;
    let mut issues: Vec<&'static str> = Vec::new();
    // NF2-14: duplicate keys warn (last still wins, documented).
    let mut seen_keys: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            issues.push("malformed entry");
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        if !seen_keys.insert(key) {
            issues.push("duplicate key");
        }
        match key {
            "default_width" => w_str = Some(val),
            "default_height" => h_str = Some(val),
            "language" => {
                lang = Language::from_locale(val);
                if lang.is_none() {
                    issues.push("invalid language");
                }
            }
            "language_explicit" => {
                language_explicit = match val.to_ascii_lowercase().as_str() {
                    "true" | "1" | "yes" | "on" => true,
                    "false" | "0" | "no" | "off" => false,
                    _ => {
                        issues.push("invalid language_explicit");
                        false
                    }
                };
            }
            "theme" => {
                theme = AppTheme::from_key(val);
                if theme.is_none() {
                    issues.push("invalid theme");
                }
            }
            "append_format_suffix" => {
                append_format_suffix = match val.to_ascii_lowercase().as_str() {
                    "false" | "0" | "no" | "off" => false,
                    "true" | "1" | "yes" | "on" => true,
                    _ => {
                        issues.push("invalid append_format_suffix");
                        true
                    }
                };
            }
            // NF2-14: unknown keys are forward-compatibility data (a newer
            // version may have written them): not an error, and save
            // preserves them (see save_prefs_to).
            "version" if val != "1" => {
                issues.push("unknown settings version");
            }
            "version" => {}
            _ => {}
        }
    }
    let (default_width, default_height) = match (w_str, h_str) {
        (Some(w), Some(h)) => match validate_dimensions_localized(w, h, Language::En.tr()) {
            Ok(dims) => dims,
            Err(_) => {
                issues.push("out-of-range dimensions");
                (DEFAULT_MAX_WIDTH, DEFAULT_MAX_HEIGHT)
            }
        },
        (Some(_), None) | (None, Some(_)) => {
            issues.push("incomplete dimensions");
            (DEFAULT_MAX_WIDTH, DEFAULT_MAX_HEIGHT)
        }
        (None, None) => (DEFAULT_MAX_WIDTH, DEFAULT_MAX_HEIGHT),
    };
    let warning = if issues.is_empty() {
        None
    } else {
        issues.sort_unstable();
        issues.dedup();
        Some(format!(
            "Ignored invalid entries in {}: {}",
            path.display(),
            issues.join(", ")
        ))
    };
    // Legacy settings (pre-0.13) persisted the auto-detected language on every
    // Save, so a wrong detection (e.g. French on Polish macOS before the
    // AppleLanguages fix) stuck forever. Only an explicitly picked language
    // (`language_explicit=true`, written by current versions) overrides OS
    // auto-detection; a bare legacy `language=` is treated as auto.
    (
        AppPrefs {
            default_width,
            default_height,
            language: if language_explicit { lang } else { None },
            theme,
            append_format_suffix,
        },
        warning,
    )
}

pub fn load_saved_prefs_from(path: &Path) -> AppPrefs {
    load_saved_prefs_with_warning_from(path).0
}

const KNOWN_PREF_KEYS: &[&str] = &[
    "version",
    "default_width",
    "default_height",
    "language",
    "language_explicit",
    "theme",
    "append_format_suffix",
];

fn preserved_unknown_prefs(path: &Path) -> Vec<(String, String)> {
    let Ok(content) = read_prefs_file_bounded(path) else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let key = k.trim();
        // Only well-formed unknown keys are carried over (last value wins).
        if KNOWN_PREF_KEYS.contains(&key)
            || key.is_empty()
            || !key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            continue;
        }
        let val = v.trim().to_owned();
        if let Some((_, existing_val)) = out.iter_mut().find(|(existing, _)| existing == key) {
            *existing_val = val;
        } else {
            out.push((key.to_owned(), val));
        }
    }
    out
}

pub fn save_prefs_to(
    path: &Path,
    width_input: &str,
    height_input: &str,
    language: Option<Language>,
    theme: Option<AppTheme>,
    append_format_suffix: bool,
    tr: &Translations,
) -> Result<AppPrefs, String> {
    use std::io::Write;
    let (w, h) = validate_dimensions_localized(width_input, height_input, tr)?;
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", tr.msg_save_failed))?;
    // NF2-14: preserve unknown keys from the existing file so a round-trip
    // through this version does not drop settings a newer version wrote.
    let preserved = preserved_unknown_prefs(path);
    let mut body = format!(
        "version=1\ndefault_width={w}\ndefault_height={h}\nappend_format_suffix={append_format_suffix}\n"
    );
    if let Some(lang) = language {
        // `language` here means an explicit user pick; auto-detected language
        // is passed as `None` and never persisted.
        body.push_str(&format!(
            "language={}\nlanguage_explicit=true\n",
            lang.code()
        ));
    }
    if let Some(th) = theme {
        body.push_str(&format!("theme={}\n", th.as_str()));
    }
    for (key, val) in &preserved {
        body.push_str(&format!("{key}={val}\n"));
    }
    let mut tmp = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("{}: {e}", tr.msg_save_failed))?;
    tmp.write_all(body.as_bytes())
        .map_err(|e| format!("{}: {e}", tr.msg_save_failed))?;
    tmp.flush()
        .map_err(|e| format!("{}: {e}", tr.msg_save_failed))?;
    tmp.as_file()
        .sync_all()
        .map_err(|e| format!("{}: {e}", tr.msg_save_failed))?;
    tmp.persist(path)
        .map_err(|e| format!("{}: {}", tr.msg_save_failed, e.error))?;
    // NF2-14: fsync the parent directory (Unix) so the rename itself is
    // durable across a crash, not only the file contents.
    #[cfg(unix)]
    {
        if let Ok(dir) = std::fs::File::open(parent) {
            let _ = dir.sync_all();
        }
    }
    Ok(AppPrefs {
        default_width: w,
        default_height: h,
        language,
        theme,
        append_format_suffix,
    })
}

pub(crate) fn load_saved_prefs_with_warning() -> (AppPrefs, Option<String>) {
    default_settings_path()
        .as_deref()
        .map(load_saved_prefs_with_warning_from)
        .unwrap_or((AppPrefs::default(), None))
}

pub fn load_saved_prefs() -> AppPrefs {
    load_saved_prefs_with_warning().0
}

pub fn save_prefs(
    width_input: &str,
    height_input: &str,
    language: Option<Language>,
    theme: Option<AppTheme>,
    append_format_suffix: bool,
    tr: &Translations,
) -> Result<AppPrefs, String> {
    let path = default_settings_path().ok_or_else(|| tr.msg_save_failed.to_string())?;
    save_prefs_to(
        &path,
        width_input,
        height_input,
        language,
        theme,
        append_format_suffix,
        tr,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_language_explicit_records_warning() {
        let tmp = tempfile::tempdir().unwrap();
        let cfg_path = tmp.path().join("settings.cfg");
        std::fs::write(
            &cfg_path,
            "default_width=1024\ndefault_height=1448\nlanguage=fr\nlanguage_explicit=maybe\n",
        )
        .unwrap();
        let (prefs, warning) = load_saved_prefs_with_warning_from(&cfg_path);
        assert_eq!(prefs.language, None);
        assert_eq!(prefs.default_width, 1024);
        assert_eq!(prefs.default_height, 1448);
        assert!(
            warning
                .as_deref()
                .is_some_and(|w| w.contains("invalid language_explicit")),
            "expected invalid language_explicit warning, got {warning:?}"
        );
    }
}
