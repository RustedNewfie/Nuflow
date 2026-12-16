cargo fmt --check && cargo check && cargo test && cargo clippy --all-targets -- -D warnings Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/css_cleanup.rs:5: pub fn is_font_file(path: &str) -> bool { matches!(

- path.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str(),

+ path.rsplit('.')

+ .next()

+ .unwrap_or("")

+ .to_ascii_lowercase()

+ .as_str(),

"ttf" | "otf" | "woff" | "woff2" | "eot" | "ttc" | "dfont" ) } Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/css_cleanup.rs:166: .position(|(n, _, d)| !*d && n == "META-INF/encryption.xml") { let xml = String::from_utf8_lossy(&entries[enc_idx].1).into_owned();

- let enc_data_re =

- Regex::new(r#"(?is)<(?:[\w.-]+:)?EncryptedData\b[^>]*>.*?</(?:[\w.-]+:)?EncryptedData>"#)

- .unwrap();

+ let enc_data_re = Regex::new(

+ r#"(?is)<(?:[\w.-]+:)?EncryptedData\b[^>]*>.*?</(?:[\w.-]+:)?EncryptedData>"#,

+ )

+ .unwrap();

let cipher_uri_re = Regex::new(r#"(?is)<(?:[\w.-]+:)?CipherReference\b[^>]*\bURI\s*=\s*["']([^"']+)["']"#) .unwrap(); Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/css_cleanup.rs:176: .replace_all(&xml, |c: &Captures| { let block = &c[0]; let drop = cipher_uri_re.captures(block).is_some_and(|u| {

- let root_match = resources::resolve("", &u[1])

- .is_some_and(|p| removed_fonts.contains(&p));

+ let root_match =

+ resources::resolve("", &u[1]).is_some_and(|p| removed_fonts.contains(&p));

let meta_match = resources::resolve("META-INF/encryption.xml", &u[1]) .is_some_and(|p| removed_fonts.contains(&p)); root_match || meta_match Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/css_cleanup.rs:300: if has_fixed_position && matches!( prop,

- "top" | "right" | "bottom" | "left" | "inset" | "inset-block" | "inset-inline" | "z-index"

+ "top"

+ | "right"

+ | "bottom"

+ | "left"

+ | "inset"

+ | "inset-block"

+ | "inset-inline"

+ | "z-index"

) { return true; Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/html_cleanup.rs:4: pub fn is_html_file(name: &str) -> bool { matches!(

- name.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str(),

+ name.rsplit('.')

+ .next()

+ .unwrap_or("")

+ .to_ascii_lowercase()

+ .as_str(),

"xhtml" | "html" | "htm" ) } Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/html_cleanup.rs:296: let ch = '\u{00AD}'; let n = text.matches(ch).count(); if n > 0 {

- *counts

- .entry("U+00AD soft hyphen".to_string())

- .or_insert(0) += n;

+ *counts.entry("U+00AD soft hyphen".to_string()).or_insert(0) += n;

text = text.replace(ch, ""); } } Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/html_cleanup.rs:314: ] { let n = text.matches(from).count(); if n > 0 {

- *counts

- .entry(format!("Ligature {from} → {to}"))

- .or_insert(0) += n;

+ *counts.entry(format!("Ligature {from} → {to}")).or_insert(0) += n;

text = text.replace(from, to); } } Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/html_cleanup.rs:369: let input = r#"<img id="p1" alt='image.jpg' src="Images/photo.webp" class="hero"/>"#; let (out, count) = strip_img_alt(input); assert_eq!(count, 1);

- assert_eq!(out, r#"<img id="p1" src="Images/photo.webp" class="hero"/>"#);

+ assert_eq!(

+ out,

+ r#"<img id="p1" src="Images/photo.webp" class="hero"/>"#

+ );

} #[test] Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/imaging.rs:22: pub fn apply_eink_grayscale(img: DynamicImage) -> DynamicImage { let mut rgba = img.to_rgba8(); for pixel in rgba.pixels_mut() {

- let y = (0.2126 * pixel[0] as f32

- + 0.7152 * pixel[1] as f32

- + 0.0722 * pixel[2] as f32)

+ let y = (0.2126 * pixel[0] as f32 + 0.7152 * pixel[1] as f32 + 0.0722 * pixel[2] as f32)

.round() as u8; let level = ((y as u16 * 3 + 127) / 255) as u8 * 85; pixel[0] = level; Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/imaging.rs:38: match settings.format { OutputFormat::Webp => { let rgba = img.to_rgba8();

- let encoder =

- webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());

+ let encoder = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());

Ok(if settings.lossless { encoder.encode_lossless() } else { Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/imaging.rs:62: } let mut out = Vec::new(); let quality = settings.quality.round().clamp(1.0, 100.0) as u8;

- image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality)

- .write_image(rgb.as_raw(), w, h, ExtendedColorType::Rgb8)?;

+ image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality).write_image(

+ rgb.as_raw(),

+ w,

+ h,

+ ExtendedColorType::Rgb8,

+ )?;

Ok(out) } OutputFormat::Png => { Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/imaging.rs:70: let rgba = img.to_rgba8(); let (w, h) = rgba.dimensions(); let mut out = Vec::new();

- image::codecs::png::PngEncoder::new(&mut out)

- .write_image(rgba.as_raw(), w, h, ExtendedColorType::Rgba8)?;

+ image::codecs::png::PngEncoder::new(&mut out).write_image(

+ rgba.as_raw(),

+ w,

+ h,

+ ExtendedColorType::Rgba8,

+ )?;

Ok(out) } } Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/imaging.rs:95: bail!("Target image already exists: {target}"); }

- let mut img =

- image::load_from_memory(bytes).with_context(|| format!("Decode {name}"))?;

+ let mut img = image::load_from_memory(bytes).with_context(|| format!("Decode {name}"))?;

if let Some((w, h)) = settings.limits { if img.width() > w || img.height() > h { img = img.resize(w, h, FilterType::Lanczos3); Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/main.rs:267: ui.separator(); ui.horizontal(|ui| { ui.label("Website:");

- ui.hyperlink_to(

- "RustedNewfie.github.io",

- "https://RustedNewfie.github.io",

- );

+ ui.hyperlink_to("RustedNewfie.github.io", "https://RustedNewfie.github.io");

}); ui.horizontal(|ui| { ui.label("E-mail:"); Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/main.rs:277:

- ui.hyperlink_to(

- "RustedNewfie@iCloud.com",

- "mailto:RustedNewfie@iCloud.com",

- );

+ ui.hyperlink_to("RustedNewfie@iCloud.com", "mailto:RustedNewfie@iCloud.com");

}); ui.add_space(6.0); ui.label("Made with \u{2764}\u{FE0F} by RustedNewfie"); Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/menu.rs:36: let _ = app_submenu.append(&PredefinedMenuItem::separator()); let _ = app_submenu.append(&PredefinedMenuItem::services(None)); let _ = app_submenu.append(&PredefinedMenuItem::separator());

- let _ = app_submenu.append(&PredefinedMenuItem::hide(Some("Hide Nuflow - EPUB Optimizer")));

+ let _ = app_submenu.append(&PredefinedMenuItem::hide(Some(

+ "Hide Nuflow - EPUB Optimizer",

+ )));

let _ = app_submenu.append(&PredefinedMenuItem::hide_others(None)); let _ = app_submenu.append(&PredefinedMenuItem::show_all(None)); let _ = app_submenu.append(&PredefinedMenuItem::separator()); Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/menu.rs:43:

- let _ = app_submenu.append(&PredefinedMenuItem::quit(Some("Quit Nuflow - EPUB Optimizer")));

+ let _ = app_submenu.append(&PredefinedMenuItem::quit(Some(

+ "Quit Nuflow - EPUB Optimizer",

+ )));

let edit_submenu = Submenu::with_items( "Edit", Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/pipeline.rs:18: for i in 0..archive.len() { let mut f = archive.by_index(i)?; let name = f.name().to_owned();

- if name.starts_with('/') || name.split('/').any(|p| p == "..") || !names.insert(name.clone())

+ if name.starts_with('/')

+ || name.split('/').any(|p| p == "..")

+ || !names.insert(name.clone())

{ bail!("Unsafe/duplicate ZIP entry: {name}"); } Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/pipeline.rs:56: } }

- let (duplicates, unused) =

- resources::optimize(&mut entries, settings.format, settings.duplicates, settings.unused)?;

+ let (duplicates, unused) = resources::optimize(

+ &mut entries,

+ settings.format,

+ settings.duplicates,

+ settings.unused,

+ )?;

stats.duplicates = duplicates; stats.unused = unused; Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/pipeline.rs:393: zip.start_file("OEBPS/package.opf", opts).unwrap(); zip.write_all(br#"<package><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="a" href="img/a.png" media-type="image/png"/><item id="b" href="img/b.png" media-type="image/png"/></manifest></package>"#).unwrap(); zip.start_file("OEBPS/ch.xhtml", opts).unwrap();

- zip.write_all(br#"<html><body><img src="img/b.png" alt="b.png"/></body></html>"#).unwrap();

+ zip.write_all(br#"<html><body><img src="img/b.png" alt="b.png"/></body></html>"#)

+ .unwrap();

zip.start_file("OEBPS/img/a.png", opts).unwrap(); zip.write_all(&tiny_png(42, 84, 126, 255)).unwrap(); zip.start_file("OEBPS/img/b.png", opts).unwrap(); Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/pipeline.rs:419: assert!(out_zip.by_name("OEBPS/img/b.webp").is_err()); let mut ch = String::new();

- out_zip.by_name("OEBPS/ch.xhtml").unwrap().read_to_string(&mut ch).unwrap();

+ out_zip

+ .by_name("OEBPS/ch.xhtml")

+ .unwrap()

+ .read_to_string(&mut ch)

+ .unwrap();

assert!(ch.contains(r#"src="img/a.webp""#)); assert!(!ch.contains("img/b.webp")); assert!(!ch.contains("alt=")); Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/pipeline.rs:426: let mut opf = String::new();

- out_zip.by_name("OEBPS/package.opf").unwrap().read_to_string(&mut opf).unwrap();

+ out_zip

+ .by_name("OEBPS/package.opf")

+ .unwrap()

+ .read_to_string(&mut opf)

+ .unwrap();

assert!(opf.contains("img/a.webp")); assert!(!opf.contains("img/b.webp")); } Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/pipeline.rs:451: zip.start_file("OEBPS/package.opf", opts).unwrap(); zip.write_all(br#"<package><metadata><meta property="rendition:layout">pre-paginated</meta></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/><item id="css" href="book.css" media-type="text/css"/><item id="f1" href="Fonts/Book.ttf" media-type="font/ttf"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest></package>"#).unwrap(); zip.start_file("OEBPS/book.css", opts).unwrap();

- zip.write_all(br#"@font-face { font-family: "BookFont"; src: url('Fonts/Book.ttf'); }

+ zip.write_all(

+ br#"@font-face { font-family: "BookFont"; src: url('Fonts/Book.ttf'); }

body { font-family: "BookFont", serif; line-height: 1.6; }

-.nav-bar { position: fixed; top: 0; display: flex; gap: 12px; color: #222; }"#).unwrap();

+.nav-bar { position: fixed; top: 0; display: flex; gap: 12px; color: #222; }"#,

+ )

+ .unwrap();

zip.start_file("OEBPS/ch.xhtml", opts).unwrap(); zip.write_all(r#"<html><body><img src="img/a.png" alt="a.png"/><p>Treść książki</p></body></html>"#.as_bytes()).unwrap(); zip.start_file("OEBPS/Fonts/Book.ttf", opts).unwrap(); Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/pipeline.rs:479: assert!(out_zip.by_name("META-INF/encryption.xml").is_err()); let mut css = String::new();

- out_zip.by_name("OEBPS/book.css").unwrap().read_to_string(&mut css).unwrap();

+ out_zip

+ .by_name("OEBPS/book.css")

+ .unwrap()

+ .read_to_string(&mut css)

+ .unwrap();

assert!(!css.contains("@font-face")); assert!(!css.contains("BookFont")); assert!(!css.contains("position: fixed")); Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/pipeline.rs:488: assert!(css.contains("color: #222;")); let mut opf = String::new();

- out_zip.by_name("OEBPS/package.opf").unwrap().read_to_string(&mut opf).unwrap();

+ out_zip

+ .by_name("OEBPS/package.opf")

+ .unwrap()

+ .read_to_string(&mut opf)

+ .unwrap();

assert!(!opf.contains("Book.ttf")); assert!(opf.contains(">reflowable</meta>")); Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/resources.rs:79: pub fn is_text(name: &str) -> bool { matches!(

- name.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str(),

+ name.rsplit('.')

+ .next()

+ .unwrap_or("")

+ .to_ascii_lowercase()

+ .as_str(),

"opf" | "xhtml" | "html" | "htm" | "css" | "ncx" | "svg" | "xml" | "smil" ) } Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/resources.rs:86: fn uri_regex() -> Regex {

- Regex::new(r#"(?i)(?:\b(?:href|src|poster|xlink:href|data|srcset)\s*=\s*|url\(\s*)["']([^"']+)["']"#).unwrap()

+ Regex::new(

+ r#"(?i)(?:\b(?:href|src|poster|xlink:href|data|srcset)\s*=\s*|url\(\s*)["']([^"']+)["']"#,

+ )

+ .unwrap()

} fn attr_regex() -> Regex { Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/resources.rs:92:

- Regex::new(r#"(?i)(\b(?:href|src|poster|xlink:href|data)\s*=\s*|url\(\s*)(["'])([^"']+)(["'])"#).unwrap()

+ Regex::new(r#"(?i)(\b(?:href|src|poster|xlink:href|data)\s*=\s*|url\(\s*)(["'])([^"']+)(["'])"#)

+ .unwrap()

} fn srcset_regex() -> Regex { Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/resources.rs:111: let attr = attr_regex(); let updated = attr .replace_all(text, |c: &Captures| {

- format!("{}{}{}{}", &c[1], &c[2], rewrite_uri(base, &c[3], map), &c[4])

+ format!(

+ "{}{}{}{}",

+ &c[1],

+ &c[2],

+ rewrite_uri(base, &c[3], map),

+ &c[4]

+ )

}) .into_owned(); srcset_regex() Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/resources.rs:310: for (name, _, dir) in entries.iter() { if !*dir && matches!(

- name.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str(),

+ name.rsplit('.')

+ .next()

+ .unwrap_or("")

+ .to_ascii_lowercase()

+ .as_str(),

"js" | "json" | "dtbook" ) { Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/resources.rs:516: Some(dir_and_file.into()) ); assert_eq!(

- resolve("OEBPS/Rozdziały ąż/tekst.xhtml", "../Obrazy żółć/okładka_ąćęłńóśźż_ĄĆĘŁŃÓŚŹŻ.png"),

+ resolve(

+ "OEBPS/Rozdziały ąż/tekst.xhtml",

+ "../Obrazy żółć/okładka_ąćęłńóśźż_ĄĆĘŁŃÓŚŹŻ.png"

+ ),

Some(dir_and_file.into()) ); } Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/resources.rs:523: #[test] fn relative_and_fragments() {

- let m = HashMap::from([(

- "OPS/images/a.jpg".into(),

- "OPS/pictures/b.webp".into(),

- )]);

+ let m = HashMap::from([("OPS/images/a.jpg".into(), "OPS/pictures/b.webp".into())]);

assert_eq!( rewrite( "OPS/text/ch.xhtml", Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/resources.rs:539: #[test] fn identical_basename_different_directories() {

- let m = HashMap::from([(

- "OPS/images/a.jpg".into(),

- "OPS/images/a.webp".into(),

- )]);

+ let m = HashMap::from([("OPS/images/a.jpg".into(), "OPS/images/a.webp".into())]);

assert_eq!( rewrite( "OPS/ch.xhtml", Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/resources.rs:555: #[test] fn css_url() {

- let m = HashMap::from([(

- "OPS/images/a.jpg".into(),

- "OPS/images/a.webp".into(),

- )]);

+ let m = HashMap::from([("OPS/images/a.jpg".into(), "OPS/images/a.webp".into())]);

assert_eq!( rewrite( "OPS/styles/main.css", Diff in /Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src/src/resources.rs:687: 1, "duplicate OPF item should be removed" );

- assert!(!text.contains("deleted"), "missing disk image item should be removed");

+ assert!(

+ !text.contains("deleted"),

+ "missing disk image item should be removed"

+ );

assert!(text.contains("%C5%BC%C3%B3%C5%82%C4%87")); assert!(text.contains(&format!("media-type=\"{mime}\""))); assert!(!text.contains("image/gif")); luniewsk@M-LVM7DN2RF6 nuflow-epub-optimizer-v0.9.3-src % cargo check && cargo test && cargo clippy --all-targets -- -D warning

Updating

crates.io index

Locking

552 packages to highest compatible versions

Adding

eframe v0.29.1

(available: v0.38.1)

Adding

generic-array v0.14.7

(available: v0.14.9)

Adding

muda v0.15.3

(available: v0.22.2)

Adding

quick-xml v0.37.5

(available: v0.42.0)

Adding

rfd v0.15.4

(available: v0.18.0)

Adding

toml v0.8.2

(available: v0.8.23)

Adding

toml_datetime v0.6.3

(available: v0.6.11)

Adding

toml_edit v0.20.2

(available: v0.20.7)

Adding

zip v2.6.1

(available: v9.9.0)

Compiling

proc-macro2 v1.0.107

Compiling

quote v1.0.47

Compiling

unicode-ident v1.0.27

Compiling

libc v0.2.191

Checking

cfg-if v1.0.5

Compiling

serde_core v1.0.230

Checking

stable_deref_trait v1.2.1

Checking

objc2-encode v4.1.0

Compiling

version_check v0.9.5

Compiling

find-msvc-tools v0.1.18

Compiling

shlex v2.0.1

Compiling

autocfg v1.5.2

Compiling

crossbeam-utils v0.8.23

Checking

simd-adler32 v0.3.10

Checking

smallvec v1.16.6

Compiling

pkg-config v0.3.34

Compiling

objc2 v0.6.5

Checking

log v0.4.35

Compiling

num-traits v0.2.19

Checking

memchr v2.8.4

Compiling

zerocopy v0.8.66

Compiling

crossbeam-epoch v0.9.21

Compiling

objc-sys v0.3.5

Checking

arrayvec v0.7.9

Compiling

generic-array v0.14.7

Compiling

crossbeam-deque v0.8.8

Checking

adler2 v2.0.1

Compiling

cfg_aliases v0.2.2

Checking

once_cell v1.21.4

Compiling

crc32fast v1.5.6

Compiling

rayon-core v1.13.0

Checking

typenum v1.20.1

Checking

objc2 v0.5.3

Compiling

syn v3.0.10

Compiling

syn v2.0.119

Compiling

jobserver v0.1.35

Checking

writeable v0.6.4

Compiling

cc v1.14.0

Checking

utf_types v1.0.0

Checking

litemap v0.8.3

Checking

bitflags v2.13.2

Checking

utf8_iter v1.1.0

Checking

num-integer v0.1.47

Checking

miniz_oxide v0.9.1

Checking

either v1.19.0

Checking

objc2-core-foundation v0.3.2

Checking

block2 v0.6.2

Checking

dispatch v0.2.0

Compiling

anyhow v1.0.105

Checking

block2 v0.5.1

Checking

bitflags v1.3.2

Compiling

icu_normalizer_data v2.4.0

Compiling

icu_properties_data v2.4.0

Checking

flate2 v1.1.11

Checking

num-bigint v0.4.8

Checking

objc2-foundation v0.2.2

Compiling

thiserror v2.0.21

Compiling

parking_lot_core v0.9.12

Checking

core-foundation-sys v0.8.7

Checking

objc2-foundation v0.3.2

Checking

objc2-core-graphics v0.3.2

Checking

num-rational v0.4.2

Checking

core-foundation v0.9.4

Checking

rayon v1.12.0

Checking

crypto-common v0.1.7

Checking

miniz_oxide v0.8.9

Compiling

synstructure v0.14.0

Compiling

ahash v0.8.17

Checking

as-slice v0.2.1

Checking

foreign-types-shared v0.3.1

Checking

ttf-parser v0.25.1

Checking

scopeguard v1.2.0

Checking

accesskit v0.16.3

Compiling

built v0.8.1

Compiling

paste v1.0.15

Compiling

av-scenechange v0.14.1

Checking

raw-window-handle v0.6.2

Compiling

zerocopy-derive v0.8.66

Compiling

equator-macro v0.4.2

Compiling

rav1e v0.8.1

Compiling

zerofrom-derive v0.1.8

Compiling

yoke-derive v0.8.4

Compiling

zerovec-derive v0.11.7

Compiling

displaydoc v0.2.7

Compiling

bytemuck_derive v1.12.1

Checking

equator v0.4.2

Checking

objc2-app-kit v0.3.2

Checking

zerofrom v0.1.8

Checking

objc2-app-kit v0.2.2

Compiling

foreign-types-macros v0.2.4

Compiling

thiserror-impl v2.0.21

Checking

bytemuck v1.25.2

Checking

owned_ttf_parser v0.25.3

Checking

foreign-types v0.5.0

Compiling

profiling-procmacros v1.0.18

Checking

yoke v0.8.4

Checking

aligned-vec v0.6.4

Compiling

arg_enum_proc_macro v0.3.4

Checking

v_frame v0.3.9

Checking

lock_api v0.4.14

Checking

aligned v0.4.3

Checking

core-graphics-types v0.1.3

Compiling

zstd-sys v2.2.0+zstd.1.6.0

Checking

zerovec v0.11.9

Checking

zerotrie v0.2.5

Checking

emath v0.29.1

Compiling

winit v0.30.13

Checking

no_std_io2 v0.9.4

Checking

nom v8.0.0

Checking

fdeflate v0.3.7

Checking

dpi v0.1.2

Compiling

pastey v0.1.1

Checking

tracing-core v0.1.37

Checking

quick-error v2.0.1

Checking

ab_glyph_rasterizer v0.1.10

Checking

pin-project-lite v0.2.19

Checking

y4m v0.8.0

Checking

ab_glyph v0.2.33

Checking

ecolor v0.29.1

Checking

tracing v0.1.45

Checking

tinystr v0.8.5

Checking

potential_utf v0.1.6

Checking

bitstream-io v4.10.0

Checking

parking_lot v0.12.5

Checking

icu_collections v2.4.0

Checking

core-graphics v0.23.2

Checking

icu_locale_core v2.4.0

Checking

profiling v1.0.18

Checking

maybe-rayon v0.1.1

Compiling

num-derive v0.4.2

Checking

itertools v0.14.0

Checking

block-buffer v0.10.4

Checking

immutable-chunkmap v2.1.8

Checking

subtle v2.6.1

Checking

epaint_default_fonts v0.29.1

Compiling

simd_helpers v0.1.1

Checking

half v2.7.1

Checking

percent-encoding v2.3.2

Checking

av1-grain v0.2.5

Checking

icu_provider v2.4.0

Checking

new_debug_unreachable v1.0.6

Checking

cursor-icon v1.2.0

Checking

imgref v1.12.3

Checking

nohash-hasher v0.2.0

Compiling

noop_proc_macro v0.3.0

Checking

smol_str v0.2.2

Checking

weezl v0.1.12

Checking

zune-core v0.5.5

Checking

epaint v0.29.1

Checking

loop9 v0.1.5

Checking

accesskit_consumer v0.24.3

Checking

form_urlencoded v1.2.3

Checking

digest v0.10.7

Checking

icu_properties v2.4.0

Checking

icu_normalizer v2.4.0

Compiling

lzma-sys v0.1.20

Checking

zune-jpeg v0.5.15

Compiling

bzip2-sys v0.1.13+1.0.8

Checking

dispatch2 v0.3.1

Compiling

glutin v0.32.3

Checking

avif-serialize v0.8.9

Checking

zune-inflate v0.2.55

Compiling

memoffset v0.9.1

Compiling

zstd-safe v7.4.2

Checking

bit_field v0.10.4

Checking

fax v0.2.7

Checking

color_quant v1.1.0

Checking

lebe v0.5.3

Checking

byteorder-lite v0.1.0

Checking

pxfm v0.2.2

Checking

rgb v0.8.53

Checking

idna_adapter v1.2.2

Compiling

glob v0.3.4

Compiling

serde v1.0.230

Checking

exr v1.74.3

Checking

image-webp v0.2.5

Checking

idna v1.1.0

Checking

tiff v0.11.3

Compiling

libwebp-sys v0.9.6

Checking

url v2.5.9

Checking

gif v0.14.2

Checking

egui v0.29.1

Checking

accesskit_macos v0.17.4

Checking

png v0.18.1

Checking

qoi v0.4.1

Compiling

serde_derive v1.0.230

Checking

inout v0.1.4

Checking

cpufeatures v0.2.17

Checking

cgl v0.3.2

Compiling

glutin-winit v0.5.0

Checking

libloading v0.8.9

Compiling

getrandom v0.4.4

Compiling

getrandom v0.3.4

Checking

crc-catalog v2.5.0

Compiling

thiserror v1.0.69

Compiling

rustix v1.1.6

Checking

crc v3.4.0

Checking

moxcms v0.8.2

Checking

cipher v0.4.4

Checking

accesskit_winit v0.22.4

Checking

webbrowser v1.2.8

Checking

hmac v0.12.1

Checking

arboard v3.7.0

Compiling

zeroize_derive v1.5.0

Compiling

thiserror-impl v1.0.69

Checking

errno v0.3.15

Checking

aho-corasick v1.1.5

Checking

ravif v0.13.0

Compiling

zip v2.6.1

Checking

hashbrown v0.17.2

Checking

time-core v0.1.9

Compiling

litrs v1.1.0

Checking

bumpalo v3.20.4

Compiling

rfd v0.15.4

Checking

equivalent v1.0.3

Checking

powerfmt v0.2.1

Checking

regex-syntax v0.8.12

Checking

unicode-segmentation v1.14.0

Checking

web-time v1.1.0

Checking

glow v0.14.2

Checking

byteorder v1.5.1

Checking

num-conv v0.2.2

Checking

deranged v0.5.9

Checking

egui-winit v0.29.1

Checking

lzma-rs v0.3.0

Checking

keyboard-types v0.7.0

Checking

image v0.25.10

Checking

indexmap v2.15.0

Checking

time v0.3.55

Checking

egui_glow v0.29.1

Compiling

document-features v0.2.12

Checking

zopfli v0.8.4

Checking

zeroize v1.9.2

Checking

regex-automata v0.4.19

Checking

pbkdf2 v0.12.2

Checking

aes v0.8.4

Checking

bzip2 v0.5.2

Checking

sha1 v0.10.7

Checking

png v0.17.16

Checking

zstd v0.13.6

Checking

crossbeam-channel v0.5.17

Checking

fastrand v2.5.0

Checking

deflate64 v0.1.12

Checking

constant_time_eq v0.3.1

Checking

static_assertions v1.1.0

Checking

quick-xml v0.37.5

Checking

muda v0.15.3

Checking

tempfile v3.27.0

Checking

eframe v0.29.1

Checking

regex v1.13.2

Checking

xz2 v0.1.7

Checking

webp v0.3.1

Checking

nuflow-epub-optimizer v0.9.3 (/Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src)

Finished

[`dev` profile [unoptimized + debuginfo]](https://doc.rust-lang.org/cargo/reference/profiles.html#default-profiles) target(s) in 24.59s

Compiling

cfg-if v1.0.5

Compiling

stable_deref_trait v1.2.1

Compiling

objc2-encode v4.1.0

Compiling

libc v0.2.191

Compiling

serde_core v1.0.230

Compiling

simd-adler32 v0.3.10

Compiling

log v0.4.35

Compiling

smallvec v1.16.6

Compiling

zerofrom v0.1.8

Compiling

crossbeam-utils v0.8.23

Compiling

memchr v2.8.4

Compiling

arrayvec v0.7.9

Compiling

yoke v0.8.4

Compiling

objc2 v0.6.5

Compiling

num-traits v0.2.19

Compiling

adler2 v2.0.1

Compiling

zerovec v0.11.9

Compiling

once_cell v1.21.4

Compiling

crossbeam-epoch v0.9.21

Compiling

zerocopy v0.8.66

Compiling

objc-sys v0.3.5

Compiling

jobserver v0.1.35

Compiling

typenum v1.20.1

Compiling

bytemuck v1.25.2

Compiling

crossbeam-deque v0.8.8

Compiling

cc v1.14.0

Compiling

tinystr v0.8.5

Compiling

objc2 v0.5.3

Compiling

crc32fast v1.5.6

Compiling

writeable v0.6.4

Compiling

utf_types v1.0.0

Compiling

generic-array v0.14.7

Compiling

litemap v0.8.3

Compiling

bitflags v2.13.2

Compiling

icu_locale_core v2.4.0

Compiling

utf8_iter v1.1.0

Compiling

block2 v0.6.2

Compiling

equator v0.4.2

Compiling

objc2-core-foundation v0.3.2

Compiling

block2 v0.5.1

Compiling

rayon-core v1.13.0

Compiling

potential_utf v0.1.6

Compiling

num-integer v0.1.47

Compiling

miniz_oxide v0.9.1

Compiling

zerotrie v0.2.5

Compiling

bitflags v1.3.2

Compiling

dispatch v0.2.0

Compiling

either v1.19.0

Compiling

flate2 v1.1.11

Compiling

icu_provider v2.4.0

Compiling

objc2-foundation v0.2.2

Compiling

num-bigint v0.4.8

Compiling

icu_collections v2.4.0

Compiling

aligned-vec v0.6.4

Compiling

core-foundation-sys v0.8.7

Compiling

objc2-foundation v0.3.2

Compiling

objc2-core-graphics v0.3.2

Compiling

v_frame v0.3.9

Compiling

core-foundation v0.9.4

Compiling

rayon v1.12.0

Compiling

icu_normalizer_data v2.4.0

Compiling

icu_properties_data v2.4.0

Compiling

anyhow v1.0.105

Compiling

crypto-common v0.1.7

Compiling

miniz_oxide v0.8.9

Compiling

as-slice v0.2.1

Compiling

num-rational v0.4.2

Compiling

ttf-parser v0.25.1

Compiling

accesskit v0.16.3

Compiling

scopeguard v1.2.0

Compiling

raw-window-handle v0.6.2

Compiling

foreign-types-shared v0.3.1

Compiling

foreign-types v0.5.0

Compiling

lock_api v0.4.14

Compiling

aligned v0.4.3

Compiling

icu_properties v2.4.0

Compiling

thiserror v2.0.21

Compiling

icu_normalizer v2.4.0

Compiling

core-graphics-types v0.1.3

Compiling

parking_lot_core v0.9.12

Compiling

zstd-sys v2.2.0+zstd.1.6.0

Compiling

emath v0.29.1

Compiling

no_std_io2 v0.9.4

Compiling

nom v8.0.0

Compiling

fdeflate v0.3.7

Compiling

tracing-core v0.1.37

Compiling

quick-error v2.0.1

Compiling

pin-project-lite v0.2.19

Compiling

ab_glyph_rasterizer v0.1.10

Compiling

y4m v0.8.0

Compiling

objc2-app-kit v0.3.2

Compiling

objc2-app-kit v0.2.2

Compiling

owned_ttf_parser v0.25.3

Compiling

dpi v0.1.2

Compiling

idna_adapter v1.2.2

Compiling

ab_glyph v0.2.33

Compiling

av-scenechange v0.14.1

Compiling

tracing v0.1.45

Compiling

profiling v1.0.18

Compiling

ecolor v0.29.1

Compiling

bitstream-io v4.10.0

Compiling

parking_lot v0.12.5

Compiling

maybe-rayon v0.1.1

Compiling

core-graphics v0.23.2

Compiling

ahash v0.8.17

Compiling

half v2.7.1

Compiling

itertools v0.14.0

Compiling

av1-grain v0.2.5

Compiling

block-buffer v0.10.4

Compiling

immutable-chunkmap v2.1.8

Compiling

epaint_default_fonts v0.29.1

Compiling

cursor-icon v1.2.0

Compiling

new_debug_unreachable v1.0.6

Compiling

imgref v1.12.3

Compiling

subtle v2.6.1

Compiling

smol_str v0.2.2

Compiling

nohash-hasher v0.2.0

Compiling

weezl v0.1.12

Compiling

zune-core v0.5.5

Compiling

percent-encoding v2.3.2

Compiling

epaint v0.29.1

Compiling

digest v0.10.7

Compiling

zune-jpeg v0.5.15

Compiling

rav1e v0.8.1

Compiling

form_urlencoded v1.2.3

Compiling

loop9 v0.1.5

Compiling

accesskit_consumer v0.24.3

Compiling

idna v1.1.0

Compiling

bzip2-sys v0.1.13+1.0.8

Compiling

winit v0.30.13

Compiling

lzma-sys v0.1.20

Compiling

dispatch2 v0.3.1

Compiling

avif-serialize v0.8.9

Compiling

zune-inflate v0.2.55

Compiling

fax v0.2.7

Compiling

color_quant v1.1.0

Compiling

lebe v0.5.3

Compiling

byteorder-lite v0.1.0

Compiling

rgb v0.8.53

Compiling

pxfm v0.2.2

Compiling

bit_field v0.10.4

Compiling

image-webp v0.2.5

Compiling

libwebp-sys v0.9.6

Compiling

exr v1.74.3

Compiling

gif v0.14.2

Compiling

tiff v0.11.3

Compiling

egui v0.29.1

Compiling

url v2.5.9

Compiling

moxcms v0.8.2

Compiling

ravif v0.13.0

Compiling

accesskit_macos v0.17.4

Compiling

png v0.18.1

Compiling

inout v0.1.4

Compiling

qoi v0.4.1

Compiling

cgl v0.3.2

Compiling

cpufeatures v0.2.17

Compiling

libloading v0.8.9

Compiling

crc-catalog v2.5.0

Compiling

glutin v0.32.3

Compiling

crc v3.4.0

Compiling

serde v1.0.230

Compiling

cipher v0.4.4

Compiling

accesskit_winit v0.22.4

Compiling

webbrowser v1.2.8

Compiling

memoffset v0.9.1

Compiling

hmac v0.12.1

Compiling

arboard v3.7.0

Compiling

errno v0.3.15

Compiling

aho-corasick v1.1.5

Compiling

num-conv v0.2.2

Compiling

regex-syntax v0.8.12

Compiling

web-time v1.1.0

Compiling

glow v0.14.2

Compiling

image v0.25.10

Compiling

zstd-safe v7.4.2

Compiling

deranged v0.5.9

Compiling

hashbrown v0.17.2

Compiling

unicode-segmentation v1.14.0

Compiling

time-core v0.1.9

Compiling

equivalent v1.0.3

Compiling

bumpalo v3.20.4

Compiling

powerfmt v0.2.1

Compiling

byteorder v1.5.1

Compiling

indexmap v2.15.0

Compiling

keyboard-types v0.7.0

Compiling

lzma-rs v0.3.0

Compiling

time v0.3.55

Compiling

zopfli v0.8.4

Compiling

regex-automata v0.4.19

Compiling

zstd v0.13.6

Compiling

egui_glow v0.29.1

Compiling

egui-winit v0.29.1

Compiling

rustix v1.1.6

Compiling

zeroize v1.9.2

Compiling

thiserror v1.0.69

Compiling

pbkdf2 v0.12.2

Compiling

aes v0.8.4

Compiling

glutin-winit v0.5.0

Compiling

bzip2 v0.5.2

Compiling

getrandom v0.3.4

Compiling

getrandom v0.4.4

Compiling

sha1 v0.10.7

Compiling

png v0.17.16

Compiling

crossbeam-channel v0.5.17

Compiling

deflate64 v0.1.12

Compiling

constant_time_eq v0.3.1

Compiling

fastrand v2.5.0

Compiling

static_assertions v1.1.0

Compiling

regex v1.13.2

Compiling

tempfile v3.27.0

Compiling

rfd v0.15.4

Compiling

eframe v0.29.1

Compiling

muda v0.15.3

Compiling

quick-xml v0.37.5

Compiling

xz2 v0.1.7

Compiling

zip v2.6.1

Compiling

webp v0.3.1

Compiling

nuflow-epub-optimizer v0.9.3 (/Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src)

Finished

[`test` profile [unoptimized + debuginfo]](https://doc.rust-lang.org/cargo/reference/profiles.html#default-profiles) target(s) in 17.36s

Running

unittests src/main.rs (target/debug/build/nuflow-epub-optimizer/53e8f4f065268ba4/out/nuflow_epub_optimizer-53e8f4f065268ba4) running 24 tests test html_cleanup::tests::strip_img_alt_preserves_images_without_alt_and_data_alt ...

ok

test html_cleanup::tests::strip_img_alt_single_quoted_jpg ...

ok

test html_cleanup::tests::strip_img_alt_multiple_images_in_one_xhtml_document ...

ok

test html_cleanup::tests::strip_img_alt_empty ...

ok

test html_cleanup::tests::strip_img_alt_polish_filenames_multiline_and_script_comments ...

ok

test html_cleanup::tests::strip_img_alt_double_quoted_cover_png ...

ok

test imaging::tests::eink_grayscale_quantizes_to_exact_four_levels ...

ok

test html_cleanup::tests::transform_html_cleans_text_but_preserves_pre_blocks ...

ok

test imaging::tests::encodes_all_output_formats_with_expected_magic_headers ...

ok

test resources::tests::css_url ...

ok

test resources::tests::identical_basename_different_directories ...

ok

test resources::tests::polish_filenames_and_directories_resolution_and_roundtrip ...

ok

test resources::tests::unicode_and_percent_encoded_paths ...

ok

test resources::tests::relative_and_fragments ...

ok

test css_cleanup::tests::drop_unsupported_layout_removes_fixed_flex_grid_and_preserves_content_and_toc ...

ok

test tests::bundled_unicode_font_and_polish_gui_paths ...

ok

test resources::tests::missing_and_duplicate_webp_manifest_items ...

ok

test resources::tests::reconcile_manifest_jpeg_and_png_mime_types_and_polish_paths ...

ok

test css_cleanup::tests::remove_embedded_fonts_strips_files_opf_encryption_and_font_face ...

FAILED

test resources::tests::unused_preserves_epub3_cover_epub2_meta_cover_and_guide_cover ...

ok

test resources::tests::duplicate_rewrites_and_removes_exact_manifest_item_and_all_refs ...

ok

test pipeline::tests::duplicate_image_cleanup_leaves_no_dangling_references ...

ok

test pipeline::tests::embedded_font_removal_and_reflow_layout_cleanup_end_to_end ...

ok

test pipeline::tests::end_to_end_epub_conversion_all_formats_alt_cleanup_and_unicode ...

ok

failures: ---- css_cleanup::tests::remove_embedded_fonts_strips_files_opf_encryption_and_font_face stdout ---- thread 'css_cleanup::tests::remove_embedded_fonts_strips_files_opf_encryption_and_font_face' (207773) panicked at src/css_cleanup.rs:578:9: assertion failed: !xhtml.contains("BookFont") note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace failures: css_cleanup::tests::remove_embedded_fonts_strips_files_opf_encryption_and_font_face test result:

FAILED

. 23 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

error

: test failed, to rerun pass `--bin nuflow-epub-optimizer` luniewsk@M-LVM7DN2RF6 nuflow-epub-optimizer-v0.9.3-src % cargo clippy --all-targets -- -D warning

Checking

nuflow-epub-optimizer v0.9.3 (/Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.3-src)

warning[E0602]

: unknown lint: `warning`

|

=

help

: did you mean: `warnings`

=

note

: requested on the command line with `-D warning`

=

note

: `#[warn(unknown_lints)]` on by default

warning

: writing `&mut Vec` instead of `&mut [_]` involves a new object where a slice will do

-->

src/resources.rs:393:36

|

393

|

pub fn reconcile_manifest(entries: &mut Vec<Entry>, format: OutputFormat) -> Result<()> {

|

^^^^^^^^^^^^^^^

|

=

help

: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#ptr_arg

=

note

: `#[warn(clippy::ptr_arg)]` on by default

help

: change this to

|

393

-

pub fn reconcile_manifest(entries:

&mut Vec<Entry>

, format: OutputFormat) -> Result<()> {

393

+

pub fn reconcile_manifest(entries:

&mut [Entry]

, format: OutputFormat) -> Result<()> {

|

warning

: useless conversion to the same type: `eframe::egui::FontData`

-->

src/main.rs:93:13

|

93

|

egui::FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf")).into(),

|

^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

help: consider removing `.into()`: `egui::FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf"))`

|

=

help

: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#useless_conversion

=

note

: `#[warn(clippy::useless_conversion)]` on by default

For more information about this error, try `rustc --explain E0602`.

warning

: `nuflow-epub-optimizer` (bin "nuflow-epub-optimizer") generated 3 warnings (2 duplicates)

warning

: `nuflow-epub-optimizer` (bin "nuflow-epub-optimizer" test) generated 3 warnings (1 duplicate) (run `cargo clippy --fix --bin "nuflow-epub-optimizer" -p nuflow-epub-optimizer --tests -- -D warning` to apply 1 suggestion)

Finished

[`dev` profile [unoptimized + debuginfo]](https://doc.rust-lang.org/cargo/reference/profiles.html#default-profiles) target(s) in 0.88s