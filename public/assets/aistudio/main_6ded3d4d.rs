mod resources;
use anyhow::{bail, Context, Result};
use eframe::egui;
use image::imageops::FilterType;
use regex::Regex;
use std::{collections::{HashMap, HashSet}, fs::File, io::{Read, Write}, path::{Path, PathBuf}, sync::mpsc::{self, Receiver}, thread};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

#[derive(Clone, Copy)]
struct Settings { lossless: bool, quality: f32, limits: Option<(u32,u32)>, repair: bool, clean: bool, categories: [bool; 5], duplicates: bool, unused: bool, grayscale: bool }
#[derive(Default)]
struct Stats { images: usize, resized: usize, repair_issues: usize, clean_issues: usize, details: std::collections::BTreeMap<String,usize>, duplicates: usize, unused: usize, grayscale: usize }
impl Stats {
    fn report(&self) -> String {
        if self.details.is_empty() { return "No selected text issues found".into(); }
        self.details.iter().map(|(k,v)|format!("  {k}: {v}")).collect::<Vec<_>>().join("\n")
    }
}
struct App { files: Vec<PathBuf>, output: Option<PathBuf>, log: Vec<String>, rx: Option<Receiver<String>>, busy: bool, quality: f32, lossless: bool, resize: bool, width: String, height: String, repair: bool, clean: bool, categories: [bool; 5], duplicates: bool, unused: bool, grayscale: bool }
impl Default for App {
    fn default() -> Self { Self { files: vec![], output: None, log: vec![], rx: None, busy: false, quality: 80., lossless: false, resize: true, width: "800".into(), height: "1280".into(), repair: false, clean: false, categories: [true, true, true, true, true], duplicates: false, unused: false, grayscale: false } }
}
impl App {
    fn add(&mut self, paths: Vec<PathBuf>) {
        for p in paths {
            if p.is_dir() {
                // Non-recursive by design: a dropped folder adds its immediate EPUB files.
                if let Ok(items) = std::fs::read_dir(&p) {
                    let mut files: Vec<_> = items.filter_map(|e| e.ok().map(|e| e.path()))
                        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub"))).collect();
                    files.sort();
                    for f in files { if !self.files.contains(&f) { self.files.push(f); } }
                }
            } else if p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub")) && !self.files.contains(&p) {
                self.files.push(p);
            }
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let dropped = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !self.busy { self.add(dropped); }
        if let Some(rx) = &self.rx { while let Ok(s) = rx.try_recv() { if s == "__DONE__" { self.busy = false; } else { self.log.push(s); } } }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("EPUB WebP Optimizer v0.8.1");
            ui.label("Drop EPUB files here or choose them below. Unicode filenames are preserved.");
            ui.horizontal(|ui| {
                if ui.add_enabled(!self.busy, egui::Button::new("Add EPUB files…")).clicked() { if let Some(v) = rfd::FileDialog::new().add_filter("EPUB", &["epub"]).pick_files() { self.add(v); } }
                if ui.add_enabled(!self.busy, egui::Button::new("Clear")).clicked() { self.files.clear(); self.log.clear(); }
            });
            ui.add_enabled_ui(!self.busy, |ui| {
                ui.checkbox(&mut self.lossless, "Lossless WebP");
                ui.add_enabled(!self.lossless, egui::Slider::new(&mut self.quality, 1.0..=100.0).text("Lossy quality"));
                ui.checkbox(&mut self.resize, "Resize oversized images (preserve aspect ratio)");
                ui.horizontal(|ui| {
                    ui.label("Max width:"); ui.add_enabled(self.resize, egui::TextEdit::singleline(&mut self.width).desired_width(65.));
                    ui.label("Max height:"); ui.add_enabled(self.resize, egui::TextEdit::singleline(&mut self.height).desired_width(65.)); ui.label("px");
                });
                ui.separator(); ui.heading("Experimental features (off by default)");
                ui.checkbox(&mut self.repair, "Repair messy HTML and normalize legacy OCR markup");
                ui.checkbox(&mut self.clean, "Remove invisible characters, noisy spacing and legacy ligatures");
                ui.indent("text_cleanup_categories", |ui| { ui.add_enabled_ui(self.clean, |ui| {
                    for (i, label) in ["Zero-width / BOM (ZWSP, ZWNJ, ZWJ, WORD JOINER, BOM)", "Soft hyphen (U+00AD)", "Legacy ligatures (fi, fl, ff, ffi, ffl, st)", "Repeated spaces and tabs", "Non-breaking spaces (U+00A0)"].iter().enumerate() {
                        ui.checkbox(&mut self.categories[i], *label);
                    }
                }); });
                ui.checkbox(&mut self.duplicates, "Remove duplicate images (identical image bytes)");
                ui.checkbox(&mut self.unused, "Remove unused images (conservative reference scan)");
                ui.checkbox(&mut self.grayscale, "Convert images to 4-level E-Ink grayscale");
                ui.small("Only XHTML/HTML text is processed. Changes are conservative; review output carefully.");
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Select output folder…").clicked() { if let Some(p) = rfd::FileDialog::new().pick_folder() { self.output = Some(p); } }
                    ui.label(self.output.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "No output folder selected".into()));
                });
            });
            ui.label(format!("{} EPUB(s) selected", self.files.len()));
            egui::ScrollArea::vertical().max_height(90.).show(ui, |ui| { for p in &self.files { ui.label(p.display().to_string()); } });
            let w = self.width.trim().parse::<u32>().ok().filter(|x| (1..=100000).contains(x));
            let h = self.height.trim().parse::<u32>().ok().filter(|x| (1..=100000).contains(x));
            let ready = !self.busy && !self.files.is_empty() && (!self.resize || (w.is_some() && h.is_some()));
            if self.resize && (w.is_none() || h.is_none()) { ui.colored_label(egui::Color32::RED, "Enter valid dimensions (1–100000 px)."); }
            let settings = Settings { lossless: self.lossless, quality: self.quality, limits: if self.resize { w.zip(h) } else { None }, repair: self.repair, clean: self.clean, categories: self.categories, duplicates: self.duplicates, unused: self.unused, grayscale: self.grayscale };
            ui.horizontal(|ui| {
                if ui.add_enabled(ready, egui::Button::new("Preview size savings and issues")).clicked() {
                    self.busy = true; self.log.clear(); let files = self.files.clone(); let (tx,rx) = mpsc::channel(); self.rx = Some(rx);
                    thread::spawn(move || {
                        for p in files {
                            let result = (|| -> Result<(u64,u64,Stats)> { let tmp = tempfile::tempdir()?; let (out, stats) = process(&p, settings, tmp.path())?; Ok((p.metadata()?.len(), out.metadata()?.len(), stats)) })();
                            match result {
                                Ok((a,b,s)) => { let pct = if a > 0 { 100. * (a as f64-b as f64)/a as f64 } else { 0. }; let _ = tx.send(format!("{}: {:.2} → {:.2} MB ({:+.1}% saved); experimental issues: repair {}, cleanup {} ({} images, {} resized)", p.display(), a as f64/1e6,b as f64/1e6,pct,s.repair_issues,s.clean_issues,s.images,s.resized)); let _ = tx.send(format!("Image report: {} duplicates removed, {} unused removed, {} grayscale",s.duplicates,s.unused,s.grayscale)); let _ = tx.send(format!("Change report for {}:\n{}",p.display(),s.report())); }
                                Err(e) => { let _ = tx.send(format!("Preview failed {}: {e:#}",p.display())); }
                            }
                        }
                        let _ = tx.send("__DONE__".into());
                    });
                }
                if ui.add_enabled(ready && self.output.is_some(), egui::Button::new("Convert and validate")).clicked() {
                    self.busy = true; self.log.clear(); let files = self.files.clone(); let dir = self.output.clone().unwrap(); let (tx,rx) = mpsc::channel(); self.rx = Some(rx);
                    thread::spawn(move || {
                        for p in files {
                            match process(&p, settings, &dir) {
                                Ok((out,s)) => { let _ = tx.send(format!("Validated: {} ({} images, {} resized, repair {}, cleanup {})",out.display(),s.images,s.resized,s.repair_issues,s.clean_issues)); let _ = tx.send(format!("Image report: {} duplicates removed, {} unused removed, {} grayscale",s.duplicates,s.unused,s.grayscale)); let _ = tx.send(format!("Change report for {}:\n{}",p.display(),s.report())); }
                                Err(e) => { let _ = tx.send(format!("Failed {}: {e:#}",p.display())); }
                            }
                        }
                        let _ = tx.send("__DONE__".into());
                    });
                }
            });
            if self.busy { ui.spinner(); }
            ui.separator(); egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| { for line in &self.log { ui.label(line); } });
        });
        if self.busy { ctx.request_repaint_after(std::time::Duration::from_millis(100)); }
    }
}
fn image_file(s: &str) -> bool { matches!(Path::new(s).extension().and_then(|e|e.to_str()).unwrap_or("").to_ascii_lowercase().as_str(),"jpg"|"jpeg"|"png"|"gif"|"bmp"|"tif"|"tiff") }
// Operate on text nodes only, not attributes or tags; preserve pre/code/script/style contents.
fn transform_html(source: &str, settings: Settings) -> (String, std::collections::BTreeMap<String,usize>) {
    let token = Regex::new(r"(?s)<[^>]*>|[^<]+").unwrap();
    let entity = Regex::new(r"&(nbsp|amp|lt|gt|quot|apos)([^A-Za-z0-9;]|$)").unwrap();
    let spaced = Regex::new(r"[ \t]{2,}").unwrap();
    let mut result = String::with_capacity(source.len());
    let mut pos = 0; let mut protected = false;
    let mut counts = std::collections::BTreeMap::new();
    for m in token.find_iter(source) {
        result.push_str(&source[pos..m.start()]);
        let part = m.as_str();
        if part.starts_with('<') {
            let low = part.to_ascii_lowercase();
            if ["</pre", "</code", "</script", "</style"].iter().any(|v|low.starts_with(v)) { protected=false; }
            result.push_str(part);
            if ["<pre", "<code", "<script", "<style"].iter().any(|v|low.starts_with(v)) { protected=true; }
        } else if protected { result.push_str(part); }
        else {
            let mut text = part.to_owned();
            if settings.repair {
                let n=entity.find_iter(&text).count();
                if n>0 { *counts.entry("HTML: missing entity semicolon".to_string()).or_insert(0)+=n; text=entity.replace_all(&text,"&$1;$2").into_owned(); }
            }
            if settings.clean {
                if settings.categories[0] {
                    for (ch,label) in [('\u{200B}',"U+200B zero-width space"),('\u{200C}',"U+200C zero-width non-joiner"),('\u{200D}',"U+200D zero-width joiner"),('\u{2060}',"U+2060 word joiner"),('\u{FEFF}',"U+FEFF BOM")] {
                        let n=text.matches(ch).count(); if n>0 { *counts.entry(label.to_string()).or_insert(0)+=n; text=text.replace(ch,""); }
                    }
                }
                if settings.categories[1] { let ch='\u{00AD}'; let n=text.matches(ch).count(); if n>0 { *counts.entry("U+00AD soft hyphen".to_string()).or_insert(0)+=n; text=text.replace(ch,""); } }
                if settings.categories[2] {
                    for (from,to) in [("ﬁ","fi"),("ﬂ","fl"),("ﬀ","ff"),("ﬃ","ffi"),("ﬄ","ffl"),("ﬅ","st"),("ﬆ","st")] {
                        let n=text.matches(from).count(); if n>0 { *counts.entry(format!("Ligature {from} → {to}")).or_insert(0)+=n; text=text.replace(from,to); }
                    }
                }
                if settings.categories[3] { let n=spaced.find_iter(&text).count(); if n>0 { *counts.entry("Repeated spaces/tabs".to_string()).or_insert(0)+=n; text=spaced.replace_all(&text," ").into_owned(); } }
                if settings.categories[4] { let ch='\u{00A0}'; let n=text.matches(ch).count(); if n>0 { *counts.entry("U+00A0 non-breaking space".to_string()).or_insert(0)+=n; text=text.replace(ch," "); } }
            }
            result.push_str(&text);
        }
        pos=m.end();
    }
    result.push_str(&source[pos..]);
    (result,counts)
}
fn process(path: &Path, settings: Settings, output_dir: &Path) -> Result<(PathBuf,Stats)> {
    let mut archive = ZipArchive::new(File::open(path)?)?;
    let mut entries: Vec<(String,Vec<u8>,bool)> = Vec::new(); let mut names = HashSet::new();
    for i in 0..archive.len() {
        let mut f = archive.by_index(i)?; let name = f.name().to_owned();
        if name.starts_with('/') || name.split('/').any(|p|p=="..") || !names.insert(name.clone()) { bail!("Unsafe/duplicate ZIP entry: {name}"); }
        let dir = f.is_dir(); let mut bytes = Vec::new(); if !dir { f.read_to_end(&mut bytes)?; } entries.push((name,bytes,dir));
    }
    let mut stats = Stats::default(); let mut refs = HashMap::new();
    // EPUB images are re-encoded to WebP, which drops EXIF/XMP metadata.
    // This flag records explicit metadata-cleanup requests; normal conversion also strips metadata.
    
    for (name,bytes,dir) in &mut entries {
        if *dir || !image_file(name) { continue; }
        let target = format!("{}.webp",name.rsplit_once('.').unwrap().0);
        if names.contains(&target) { bail!("WebP target already exists: {target}"); }
        let mut img = image::load_from_memory(bytes).with_context(||format!("Decode {name}"))?;
        if let Some((w,h)) = settings.limits { if img.width()>w || img.height()>h { img = img.resize(w,h,FilterType::Lanczos3); stats.resized+=1; } }
        if settings.grayscale {
            // Four exact gray values: 0, 85, 170, 255. Preserve alpha channel.
            let mut rgba = img.to_rgba8();
            for pixel in rgba.pixels_mut() {
                let y = (0.2126 * pixel[0] as f32 + 0.7152 * pixel[1] as f32 + 0.0722 * pixel[2] as f32).round() as u8;
                let level = ((y as u16 * 3 + 127) / 255) as u8 * 85;
                pixel[0]=level; pixel[1]=level; pixel[2]=level;
            }
            img = image::DynamicImage::ImageRgba8(rgba);
            stats.grayscale+=1;
        }
        let rgba = img.to_rgba8(); let encoder = webp::Encoder::from_rgba(rgba.as_raw(),rgba.width(),rgba.height());
        *bytes = if settings.lossless { encoder.encode_lossless() } else { encoder.encode(settings.quality) }.to_vec();
        refs.insert(name.clone(),target.clone()); names.insert(target.clone()); *name=target; stats.images+=1;
    }

    // First resolve original image names to their new WebP paths in every supported resource.
    for (name,bytes,dir) in &mut entries {
        if !*dir && matches!(name.rsplit('.').next().unwrap_or(""),"opf"|"xhtml"|"html"|"htm"|"css"|"ncx"|"svg"|"xml"|"smil") {
            if let Ok(text)=std::str::from_utf8(bytes) { *bytes=resources::rewrite(name,text,&refs).into_bytes(); }
        }
    }
    let (duplicates,unused)=resources::optimize(&mut entries,settings.duplicates,settings.unused)?;
    stats.duplicates=duplicates; stats.unused=unused;
    for (name,bytes,dir) in &mut entries {
        if *dir { continue; }
        let ext = Path::new(name).extension().and_then(|e|e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(),"opf"|"xhtml"|"html"|"htm"|"css"|"ncx"|"svg"|"xml") { continue; }
        if let Ok(text) = std::str::from_utf8(bytes) {
            let mut updated = text.to_owned();
            if matches!(ext.as_str(),"xhtml"|"html"|"htm") && (settings.repair || settings.clean) {
                let (out,details) = transform_html(&updated,settings); updated=out;
                for (label,count) in details {
                    if label.starts_with("HTML:") { stats.repair_issues+=count; } else { stats.clean_issues+=count; }
                    *stats.details.entry(label).or_insert(0)+=count;
                }
            }
            if ext=="opf" {
                let mut reader=quick_xml::Reader::from_str(&updated); let mut writer=quick_xml::Writer::new(Vec::new());
                loop { match reader.read_event() {
                    Ok(quick_xml::events::Event::Eof)=>break,
                    Ok(quick_xml::events::Event::Empty(mut e)) if e.local_name().as_ref()==b"item" => {
                        let attrs:Vec<_>=e.attributes().flatten().map(|a|(a.key.as_ref().to_vec(),a.value.to_vec())).collect();
                        let is_webp=attrs.iter().any(|(k,v)|k==b"href" && String::from_utf8_lossy(v).split('#').next().unwrap_or("").to_ascii_lowercase().ends_with(".webp"));
                        if is_webp { e.clear_attributes(); for (k,v) in attrs { if k==b"media-type" { e.push_attribute(("media-type","image/webp")); } else { e.push_attribute((std::str::from_utf8(&k)?,std::str::from_utf8(&v)?)); } } }
                        writer.write_event(quick_xml::events::Event::Empty(e))?;
                    }
                    Ok(e)=>writer.write_event(e)?,Err(e)=>return Err(e.into())
                }}
                updated=String::from_utf8(writer.into_inner())?;
            }
            *bytes=updated.into_bytes();
        }
    }
    resources::reconcile_manifest(&mut entries)?;
    let stem=path.file_stem().and_then(|s|s.to_str()).unwrap_or("book");
    let output=output_dir.join(format!("{stem}_webp.epub"));
    if output==path || output.exists() { bail!("Output exists or matches original: {}",output.display()); }
    let tmp=tempfile::Builder::new().prefix(".epub-webp-").tempfile_in(output_dir)?;
    {
        let mut writer=ZipWriter::new(tmp.reopen()?);
        writer.start_file("mimetype",SimpleFileOptions::default().compression_method(CompressionMethod::Stored))?;
        writer.write_all(b"application/epub+zip")?;
        for (name,bytes,dir) in &entries {
            if name=="mimetype" { continue; }
            let opts=SimpleFileOptions::default().compression_method(CompressionMethod::Deflated).compression_level(Some(9));
            if *dir { writer.add_directory(name,opts)?; } else { writer.start_file(name,opts)?; writer.write_all(bytes)?; }
        }
        writer.finish()?;
    }
    validate(tmp.path())?;
    tmp.persist_noclobber(&output).context("Saving EPUB without overwriting")?;
    Ok((output,stats))
}
fn validate(path: &Path) -> Result<()> {
    let mut zip=ZipArchive::new(File::open(path)?)?;
    if zip.len()<3 { bail!("EPUB has too few entries"); }
    { let mut first=zip.by_index(0)?; if first.name()!="mimetype" || first.compression()!=CompressionMethod::Stored { bail!("Invalid mimetype entry"); } let mut s=String::new(); first.read_to_string(&mut s)?; if s!="application/epub+zip" { bail!("Wrong EPUB MIME type"); } }
    let mut xml=String::new(); zip.by_name("META-INF/container.xml")?.read_to_string(&mut xml)?;
    let mut reader=quick_xml::Reader::from_str(&xml); let mut paths=Vec::new();
    loop { match reader.read_event()? {
        quick_xml::events::Event::Eof=>break,
        quick_xml::events::Event::Empty(e)|quick_xml::events::Event::Start(e) if e.local_name().as_ref()==b"rootfile" => { for a in e.attributes() { let a=a?; if a.key.as_ref()==b"full-path" { paths.push(a.unescape_value()?.into_owned()); } } }
        _=>{}
    }}
    if paths.is_empty() { bail!("Missing rootfile"); }
    for p in paths { let mut opf=String::new(); zip.by_name(&p)?.read_to_string(&mut opf)?; let mut reader=quick_xml::Reader::from_str(&opf); let base=Path::new(&p).parent().unwrap_or(Path::new(""));
        loop { match reader.read_event()? {
            quick_xml::events::Event::Eof=>break,
            quick_xml::events::Event::Empty(e)|quick_xml::events::Event::Start(e) if e.local_name().as_ref()==b"item" => {
                let mut href=None; let mut media=None;
                for a in e.attributes() { let a=a?; if a.key.as_ref()==b"href" { href=Some(a.unescape_value()?.into_owned()); } else if a.key.as_ref()==b"media-type" { media=Some(a.unescape_value()?.into_owned()); } }
                if let Some(href)=href { let h=href.split(['#','?']).next().unwrap_or(""); if h.contains('%') { continue; }
                    let mut parts:Vec<String>=vec![];
                    for c in base.join(h).components() { use std::path::Component; match c { Component::Normal(x)=>parts.push(x.to_string_lossy().into_owned()),Component::CurDir=>{},Component::ParentDir=>{ if parts.pop().is_none(){bail!("Path escapes EPUB");}},_=>bail!("Invalid path") } }
                    let resolved=parts.join("/"); if zip.by_name(&resolved).is_err() { bail!("Missing manifest item: {resolved}"); }
                    if resolved.to_ascii_lowercase().ends_with(".webp") && media.as_deref()!=Some("image/webp") { bail!("Incorrect WebP MIME type: {resolved}"); }
                }
            }
            _=>{}
        }}
    }
    Ok(())
}
fn main() -> eframe::Result<()> {
    let options=eframe::NativeOptions { viewport:egui::ViewportBuilder::default().with_inner_size([820.,720.]).with_drag_and_drop(true),..Default::default() };
    eframe::run_native("EPUB WebP Optimizer",options,Box::new(|cc| {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("unicode".into(), egui::FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf")).into());
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().insert(0, "unicode".into());
        }
        cc.egui_ctx.set_fonts(fonts);
        Ok(Box::new(App::default()))
    }))
}
