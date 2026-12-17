use crate::{
    css_cleanup, html_cleanup, imaging, resources,
    types::{Entry, OutputFormat, Settings, Stats},
};
use anyhow::{bail, Context, Result};
use quick_xml::{
    events::{BytesStart, Event},
    Reader,
};
use regex::Regex;
use std::{
    collections::{BTreeMap, HashSet},
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

pub fn process(path: &Path, settings: Settings, output_dir: &Path) -> Result<(PathBuf, Stats)> {
    let mut archive = ZipArchive::new(File::open(path)?)?;
    let mut entries: Vec<Entry> = Vec::new();
    let mut names = HashSet::new();
    for i in 0..archive.len() {
        let mut f = archive.by_index(i)?;
        let name = f.name().to_owned();
        if name.starts_with('/')
            || name.split('/').any(|p| p == "..")
            || !names.insert(name.clone())
        {
            bail!("Unsafe/duplicate ZIP entry: {name}");
        }
        let dir = f.is_dir();
        let mut bytes = Vec::new();
        if !dir {
            f.read_to_end(&mut bytes)?;
        }
        entries.push((name, bytes, dir));
    }

    let mut stats = Stats::default();
    let refs = imaging::convert_entries(&mut entries, &mut names, settings, &mut stats)?;

    // Rewrite original image names to their new paths across all supported resources.
    for (name, bytes, dir) in &mut entries {
        if !*dir && resources::is_text(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                *bytes = resources::rewrite(name, text, &refs).into_bytes();
            }
        }
    }

    // Standard cleanup: strip `alt` attributes from <img> tags in all .html/.xhtml/.htm files.
    for (name, bytes, dir) in &mut entries {
        if *dir || !html_cleanup::is_html_file(name) {
            continue;
        }
        if let Ok(text) = std::str::from_utf8(bytes) {
            let (cleaned, removed) = html_cleanup::strip_img_alt(text);
            if removed > 0 {
                stats.alt_stripped += removed;
                *bytes = cleaned.into_bytes();
            }
        }
    }

    let (duplicates, unused) = resources::optimize(
        &mut entries,
        settings.format,
        settings.duplicates,
        settings.unused,
    )?;
    stats.duplicates = duplicates;
    stats.unused = unused;

    if settings.repair || settings.clean {
        for (name, bytes, dir) in &mut entries {
            if *dir || !html_cleanup::is_html_file(name) {
                continue;
            }
            if let Ok(text) = std::str::from_utf8(bytes) {
                let (out, details) = html_cleanup::transform_html(text, settings);
                for (label, count) in details {
                    if label.starts_with("HTML:") {
                        stats.repair_issues += count;
                    } else {
                        stats.clean_issues += count;
                    }
                    *stats.details.entry(label).or_insert(0) += count;
                }
                *bytes = out.into_bytes();
            }
        }
    }

    if settings.remove_fonts {
        stats.fonts_removed = css_cleanup::remove_embedded_fonts(&mut entries)?;
    }

    if settings.drop_layout {
        stats.layout_rules_removed = css_cleanup::drop_unsupported_layout(&mut entries);
    }

    resources::reconcile_manifest(&mut entries, settings.format)?;

    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "book".into());
    let output = output_dir.join(format!("{stem}_{}.epub", settings.format.output_suffix()));
    if output == path || output.exists() {
        bail!("Output exists or matches original: {}", output.display());
    }

    let tmp = tempfile::Builder::new()
        .prefix(".nuflow-epub-optimizer-")
        .tempfile_in(output_dir)?;
    {
        let mut writer = ZipWriter::new(tmp.reopen()?);
        writer.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )?;
        writer.write_all(b"application/epub+zip")?;
        for (name, bytes, dir) in &entries {
            if name == "mimetype" {
                continue;
            }
            let opts = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .compression_level(Some(9));
            if *dir {
                writer.add_directory(name, opts)?;
            } else {
                writer.start_file(name, opts)?;
                writer.write_all(bytes)?;
            }
        }
        writer.finish()?;
    }

    validate(tmp.path(), settings.format)?;
    tmp.persist_noclobber(&output)
        .context("Saving EPUB without overwriting")?;
    Ok((output, stats))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum XmlDocKind {
    Container,
    Opf,
    Ncx,
    Xhtml,
    Html,
    Svg,
    Smil,
    GenericXml,
}

impl XmlDocKind {
    fn strict_xml(self) -> bool {
        !matches!(self, Self::Html)
    }

    fn expected_root(self) -> Option<&'static [u8]> {
        match self {
            Self::Container => Some(b"container"),
            Self::Opf => Some(b"package"),
            Self::Ncx => Some(b"ncx"),
            Self::Xhtml | Self::Html => Some(b"html"),
            Self::Svg => Some(b"svg"),
            Self::Smil => Some(b"smil"),
            Self::GenericXml => None,
        }
    }
}

fn xml_doc_kind(name: &str) -> Option<XmlDocKind> {
    if name == "META-INF/container.xml" {
        return Some(XmlDocKind::Container);
    }
    match name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "opf" => Some(XmlDocKind::Opf),
        "ncx" => Some(XmlDocKind::Ncx),
        "xhtml" => Some(XmlDocKind::Xhtml),
        "html" | "htm" => Some(XmlDocKind::Html),
        "svg" => Some(XmlDocKind::Svg),
        "smil" => Some(XmlDocKind::Smil),
        "xml" => Some(XmlDocKind::GenericXml),
        _ => None,
    }
}

fn strip_utf8_bom(s: &str) -> &str {
    s.strip_prefix('\u{FEFF}').unwrap_or(s)
}

fn is_html_void_tag(local_name: &[u8]) -> bool {
    matches!(
        local_name.to_ascii_lowercase().as_slice(),
        b"area"
            | b"base"
            | b"br"
            | b"col"
            | b"embed"
            | b"hr"
            | b"img"
            | b"input"
            | b"link"
            | b"meta"
            | b"param"
            | b"source"
            | b"track"
            | b"wbr"
    )
}

fn is_external_or_non_file_uri(uri: &str) -> bool {
    let trimmed = uri.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('#')
        || trimmed.starts_with('?')
        || trimmed.starts_with('/')
        || trimmed.starts_with('\\')
    {
        return true;
    }
    let before_query = trimmed.split(['#', '?']).next().unwrap_or("");
    if before_query.is_empty() {
        return true;
    }
    if let Some(colon) = before_query.find(':') {
        let scheme = &before_query[..colon];
        if !scheme.is_empty()
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        {
            return true;
        }
    }
    false
}

fn strip_css_comments(css: &str) -> String {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut last = 0usize;
    let mut i = 0usize;
    let mut quote: Option<u8> = None;

    while i < len {
        let b = bytes[i];
        match quote {
            Some(q) => {
                if b == b'\\' && i + 1 < len {
                    let next_len = css[i + 1..].chars().next().map_or(1, char::len_utf8);
                    i += 1 + next_len;
                    continue;
                }
                if b == q {
                    quote = None;
                }
                i += 1;
            }
            None if b == b'"' || b == b'\'' => {
                quote = Some(b);
                i += 1;
            }
            None if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' => {
                out.push_str(&css[last..i]);
                if let Some(rel_end) = css[i + 2..].find("*/") {
                    i = i + 2 + rel_end + 2;
                    last = i;
                } else {
                    last = len;
                    break;
                }
            }
            None => i += 1,
        }
    }
    if last == 0 {
        return css.to_owned();
    }
    if last < len {
        out.push_str(&css[last..]);
    }
    out
}

fn css_url_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?is)\burl\(\s*(?:"([^"]*)"|'([^']*)'|([^)\s"']+))\s*\)"#).unwrap()
    })
}

fn css_import_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)@import\s+(?:"([^"]*)"|'([^']*)')"#).unwrap())
}

fn extract_css_refs(css: &str) -> Vec<String> {
    let clean = strip_css_comments(css);
    let url_re = css_url_regex();
    let import_re = css_import_regex();
    let mut out = Vec::new();
    for cap in url_re.captures_iter(&clean) {
        if let Some(m) = cap.get(1).or_else(|| cap.get(2)).or_else(|| cap.get(3)) {
            out.push(m.as_str().to_owned());
        }
    }
    for cap in import_re.captures_iter(&clean) {
        if let Some(m) = cap.get(1).or_else(|| cap.get(2)) {
            out.push(m.as_str().to_owned());
        }
    }
    out
}

fn attr_value_lossy(attr: &quick_xml::events::attributes::Attribute<'_>) -> String {
    attr.unescape_value()
        .map(|v| v.into_owned())
        .unwrap_or_else(|_| String::from_utf8_lossy(attr.value.as_ref()).into_owned())
}

fn collect_tag_refs(
    doc_name: &str,
    kind: XmlDocKind,
    e: &BytesStart<'_>,
    refs: &mut Vec<(String, String)>,
) -> Result<()> {
    let tag_local = e.local_name().as_ref().to_ascii_lowercase();
    let mut style_attr = None;

    for attr_res in e.attributes() {
        let attr = attr_res.with_context(|| format!("Malformed XML attribute in {doc_name}"))?;
        let key_local = attr.key.local_name().as_ref().to_ascii_lowercase();
        let val = attr_value_lossy(&attr);

        match kind {
            XmlDocKind::Xhtml | XmlDocKind::Html => {
                let take_attr = matches!(
                    (tag_local.as_slice(), key_local.as_slice()),
                    (
                        b"img"
                            | b"script"
                            | b"source"
                            | b"audio"
                            | b"video"
                            | b"track"
                            | b"embed"
                            | b"iframe",
                        b"src"
                    ) | (b"video", b"poster")
                        | (b"link" | b"a" | b"area" | b"image" | b"use", b"href")
                        | (b"object", b"data")
                );
                if take_attr {
                    refs.push((doc_name.to_owned(), val));
                } else if key_local == b"srcset" {
                    for part in val.split(',') {
                        if let Some(url) = part.split_whitespace().next() {
                            refs.push((doc_name.to_owned(), url.to_owned()));
                        }
                    }
                } else if key_local == b"style" {
                    style_attr = Some(val);
                }
            }
            XmlDocKind::Ncx => {
                if tag_local == b"content" && key_local == b"src" {
                    refs.push((doc_name.to_owned(), val));
                }
            }
            XmlDocKind::Svg => {
                let take_attr = matches!(
                    (tag_local.as_slice(), key_local.as_slice()),
                    (b"image" | b"use" | b"feimage" | b"a", b"href")
                        | (b"image" | b"script", b"src")
                );
                if take_attr {
                    refs.push((doc_name.to_owned(), val));
                } else if key_local == b"style" {
                    style_attr = Some(val);
                }
            }
            XmlDocKind::Smil => {
                if matches!(
                    tag_local.as_slice(),
                    b"text" | b"audio" | b"video" | b"par" | b"seq"
                ) && key_local == b"src"
                {
                    refs.push((doc_name.to_owned(), val));
                }
            }
            XmlDocKind::Container | XmlDocKind::Opf | XmlDocKind::GenericXml => {}
        }
    }

    if let Some(css) = style_attr {
        for uri in extract_css_refs(&css) {
            refs.push((doc_name.to_owned(), uri));
        }
    }
    Ok(())
}

fn validate_xml_and_collect_refs(
    name: &str,
    text: &str,
    kind: XmlDocKind,
    refs: &mut Vec<(String, String)>,
) -> Result<()> {
    let strict_xml = kind.strict_xml();
    let mut reader = Reader::from_str(strip_utf8_bom(text));
    reader.config_mut().check_end_names = strict_xml;

    let mut stack: Vec<Vec<u8>> = Vec::new();
    let mut saw_root = false;
    let mut in_script = 0usize;
    let mut in_style = 0usize;

    loop {
        match reader
            .read_event()
            .with_context(|| format!("Malformed XML/XHTML in {name}"))?
        {
            Event::Eof => break,
            Event::Start(e) => {
                if saw_root && stack.is_empty() {
                    bail!("Multiple root elements in {name}");
                }
                if !saw_root {
                    if let Some(expected) = kind.expected_root() {
                        let actual = e.local_name();
                        if !actual.as_ref().eq_ignore_ascii_case(expected) {
                            bail!(
                                "Unexpected root element <{}> in {name}",
                                String::from_utf8_lossy(actual.as_ref())
                            );
                        }
                    }
                    saw_root = true;
                }
                if in_script == 0 {
                    collect_tag_refs(name, kind, &e, refs)?;
                } else {
                    for attr_res in e.attributes() {
                        attr_res.with_context(|| format!("Malformed XML attribute in {name}"))?;
                    }
                }

                let local = e.local_name().as_ref().to_ascii_lowercase();
                if local == b"script" {
                    in_script += 1;
                } else if local == b"style" {
                    in_style += 1;
                }

                if strict_xml {
                    stack.push(e.name().as_ref().to_vec());
                } else if !is_html_void_tag(&local) {
                    stack.push(e.name().as_ref().to_ascii_lowercase());
                }
            }
            Event::Empty(e) => {
                if saw_root && stack.is_empty() {
                    bail!("Multiple root elements in {name}");
                }
                if !saw_root {
                    if let Some(expected) = kind.expected_root() {
                        let actual = e.local_name();
                        if !actual.as_ref().eq_ignore_ascii_case(expected) {
                            bail!(
                                "Unexpected root element <{}> in {name}",
                                String::from_utf8_lossy(actual.as_ref())
                            );
                        }
                    }
                    saw_root = true;
                }
                if in_script == 0 {
                    collect_tag_refs(name, kind, &e, refs)?;
                } else {
                    for attr_res in e.attributes() {
                        attr_res.with_context(|| format!("Malformed XML attribute in {name}"))?;
                    }
                }
            }
            Event::End(e) => {
                let local = e.local_name().as_ref().to_ascii_lowercase();
                if local == b"script" {
                    in_script = in_script.saturating_sub(1);
                } else if local == b"style" {
                    in_style = in_style.saturating_sub(1);
                }

                if strict_xml {
                    let expected = stack
                        .pop()
                        .ok_or_else(|| anyhow::anyhow!("Unexpected closing tag in {name}"))?;
                    if expected.as_slice() != e.name().as_ref() {
                        bail!(
                            "Mismatched closing tag </{}> in {name}",
                            String::from_utf8_lossy(e.name().as_ref())
                        );
                    }
                } else {
                    let end_low = e.name().as_ref().to_ascii_lowercase();
                    if is_html_void_tag(&local) && stack.last().is_some_and(|top| top != &end_low) {
                        continue;
                    }
                    let expected = stack
                        .pop()
                        .ok_or_else(|| anyhow::anyhow!("Unexpected closing tag in {name}"))?;
                    if expected != end_low {
                        bail!(
                            "Mismatched closing tag </{}> in {name} (expected </{}>)",
                            String::from_utf8_lossy(&end_low),
                            String::from_utf8_lossy(&expected)
                        );
                    }
                }
            }
            Event::Text(e) if in_style > 0 && in_script == 0 => {
                if let Ok(css) = std::str::from_utf8(e.as_ref()) {
                    for uri in extract_css_refs(css) {
                        refs.push((name.to_owned(), uri));
                    }
                }
            }
            Event::CData(e) if in_style > 0 && in_script == 0 => {
                if let Ok(css) = std::str::from_utf8(e.as_ref()) {
                    for uri in extract_css_refs(css) {
                        refs.push((name.to_owned(), uri));
                    }
                }
            }
            _ => {}
        }
    }

    if !saw_root || !stack.is_empty() {
        bail!("Unclosed XML/XHTML tags or empty document in {name}");
    }
    Ok(())
}

fn parse_container_rootfiles(container_xml: &str) -> Result<Vec<String>> {
    let mut unused_refs = Vec::new();
    validate_xml_and_collect_refs(
        "META-INF/container.xml",
        container_xml,
        XmlDocKind::Container,
        &mut unused_refs,
    )?;

    let mut reader = Reader::from_str(strip_utf8_bom(container_xml));
    let mut paths = Vec::new();
    loop {
        match reader.read_event()? {
            Event::Eof => break,
            Event::Empty(e) | Event::Start(e) if e.local_name().as_ref() == b"rootfile" => {
                for a in e.attributes() {
                    let a = a?;
                    if a.key.local_name().as_ref() == b"full-path" {
                        paths.push(a.unescape_value()?.into_owned());
                    }
                }
            }
            _ => {}
        }
    }
    if paths.is_empty() {
        bail!("Missing rootfile in META-INF/container.xml");
    }
    Ok(paths)
}

struct OpfValidationState<'a> {
    opf_path: &'a str,
    format: OutputFormat,
    archive_files: &'a HashSet<String>,
    in_metadata: bool,
    in_manifest: bool,
    in_spine: bool,
    in_guide: bool,
    manifest_ids: HashSet<String>,
    seen_image_hrefs: HashSet<String>,
    spine_present: bool,
    spine_toc: Option<String>,
    spine_idrefs: Vec<String>,
    cover_meta_ids: Vec<String>,
    guide_hrefs: Vec<String>,
}

impl<'a> OpfValidationState<'a> {
    fn new(opf_path: &'a str, format: OutputFormat, archive_files: &'a HashSet<String>) -> Self {
        Self {
            opf_path,
            format,
            archive_files,
            in_metadata: false,
            in_manifest: false,
            in_spine: false,
            in_guide: false,
            manifest_ids: HashSet::new(),
            seen_image_hrefs: HashSet::new(),
            spine_present: false,
            spine_toc: None,
            spine_idrefs: Vec::new(),
            cover_meta_ids: Vec::new(),
            guide_hrefs: Vec::new(),
        }
    }

    fn check_child_tag(&mut self, local: &[u8], e: &BytesStart<'_>) -> Result<()> {
        if self.in_manifest && local == b"item" {
            let mut id = None;
            let mut href = None;
            let mut media = None;
            for a in e.attributes() {
                let a = a?;
                match a.key.local_name().as_ref() {
                    b"id" => id = Some(a.unescape_value()?.into_owned()),
                    b"href" => href = Some(a.unescape_value()?.into_owned()),
                    b"media-type" => media = Some(a.unescape_value()?.into_owned()),
                    _ => {}
                }
            }
            let item_id = id
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
                .ok_or_else(|| {
                    anyhow::anyhow!("OPF manifest <item> missing id in {}", self.opf_path)
                })?;
            if !self.manifest_ids.insert(item_id.clone()) {
                bail!(
                    "Duplicate manifest item id '{item_id}' in {}",
                    self.opf_path
                );
            }
            if let Some(href) = href {
                if is_external_or_non_file_uri(&href) {
                    return Ok(());
                }
                let resolved = resources::resolve(self.opf_path, &href)
                    .ok_or_else(|| anyhow::anyhow!("Invalid or escaping path: {href}"))?;
                if !self.archive_files.contains(&resolved) {
                    bail!("Missing manifest item: {resolved}");
                }
                if self.format.matches_path(&resolved) {
                    if !self.seen_image_hrefs.insert(resolved.clone()) {
                        bail!("Duplicate image manifest item: {resolved}");
                    }
                    if media.as_deref() != Some(self.format.mime_type()) {
                        bail!(
                            "Incorrect {} MIME type for {resolved}: {:?}",
                            self.format.label(),
                            media
                        );
                    }
                }
            }
        } else if self.in_spine && local == b"itemref" {
            let mut idref = None;
            for a in e.attributes() {
                let a = a?;
                if a.key.local_name().as_ref() == b"idref" {
                    idref = Some(a.unescape_value()?.into_owned());
                }
            }
            let val = idref
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
                .ok_or_else(|| {
                    anyhow::anyhow!("OPF <itemref> missing idref in {}", self.opf_path)
                })?;
            self.spine_idrefs.push(val);
        } else if self.in_metadata && local == b"meta" {
            let mut meta_name = None;
            let mut meta_content = None;
            for a in e.attributes() {
                let a = a?;
                match a.key.local_name().as_ref() {
                    b"name" => meta_name = Some(a.unescape_value()?.into_owned()),
                    b"content" => meta_content = Some(a.unescape_value()?.into_owned()),
                    _ => {}
                }
            }
            if meta_name
                .as_deref()
                .is_some_and(|n| n.eq_ignore_ascii_case("cover"))
            {
                let cov = meta_content
                    .map(|v| v.trim().to_owned())
                    .filter(|v| !v.is_empty())
                    .ok_or_else(|| {
                        anyhow::anyhow!("OPF cover <meta> missing content in {}", self.opf_path)
                    })?;
                self.cover_meta_ids.push(cov);
            }
        } else if self.in_guide && local == b"reference" {
            for a in e.attributes() {
                let a = a?;
                if a.key.local_name().as_ref() == b"href" {
                    let href = a.unescape_value()?.into_owned();
                    if !is_external_or_non_file_uri(&href) {
                        self.guide_hrefs.push(href);
                    }
                }
            }
        }
        Ok(())
    }

    fn finish(self) -> Result<()> {
        if !self.spine_present || self.spine_idrefs.is_empty() {
            bail!("OPF {} has missing or empty <spine>", self.opf_path);
        }
        for idref in &self.spine_idrefs {
            if !self.manifest_ids.contains(idref) {
                bail!(
                    "OPF <spine> references missing manifest id '{idref}' in {}",
                    self.opf_path
                );
            }
        }
        if let Some(toc_id) = self.spine_toc {
            if !self.manifest_ids.contains(&toc_id) {
                bail!(
                    "OPF <spine toc=\"{toc_id}\"> references missing manifest id in {}",
                    self.opf_path
                );
            }
        }
        for cov_id in &self.cover_meta_ids {
            if !self.manifest_ids.contains(cov_id) {
                bail!(
                    "OPF <meta name=\"cover\" content=\"{cov_id}\"> references missing manifest id in {}",
                    self.opf_path
                );
            }
        }
        for href in &self.guide_hrefs {
            let resolved = resources::resolve(self.opf_path, href)
                .ok_or_else(|| anyhow::anyhow!("Invalid or escaping guide path: {href}"))?;
            if !self.archive_files.contains(&resolved) {
                bail!("Missing <guide> reference target: {resolved}");
            }
        }
        Ok(())
    }
}

fn validate_opf(
    opf_path: &str,
    opf_xml: &str,
    format: OutputFormat,
    archive_files: &HashSet<String>,
) -> Result<()> {
    let mut unused_refs = Vec::new();
    validate_xml_and_collect_refs(opf_path, opf_xml, XmlDocKind::Opf, &mut unused_refs)?;

    let mut reader = Reader::from_str(strip_utf8_bom(opf_xml));
    let mut state = OpfValidationState::new(opf_path, format, archive_files);

    loop {
        match reader.read_event()? {
            Event::Eof => break,
            Event::Start(e) => match e.local_name().as_ref() {
                b"metadata" => state.in_metadata = true,
                b"manifest" => state.in_manifest = true,
                b"spine" => {
                    state.in_spine = true;
                    state.spine_present = true;
                    for a in e.attributes() {
                        let a = a?;
                        if a.key.local_name().as_ref() == b"toc" {
                            let val = a.unescape_value()?.into_owned();
                            if !val.trim().is_empty() {
                                state.spine_toc = Some(val);
                            }
                        }
                    }
                }
                b"guide" => state.in_guide = true,
                local => state.check_child_tag(local, &e)?,
            },
            Event::Empty(e) => {
                let local = e.local_name();
                if local.as_ref() == b"spine" {
                    state.spine_present = true;
                }
                state.check_child_tag(local.as_ref(), &e)?;
            }
            Event::End(e) => match e.local_name().as_ref() {
                b"metadata" => state.in_metadata = false,
                b"manifest" => state.in_manifest = false,
                b"spine" => state.in_spine = false,
                b"guide" => state.in_guide = false,
                _ => {}
            },
            _ => {}
        }
    }

    state.finish()
}

pub fn validate(path: &Path, format: OutputFormat) -> Result<()> {
    let mut zip = ZipArchive::new(File::open(path)?)?;
    if zip.len() < 3 {
        bail!("EPUB has too few entries");
    }
    {
        let mut first = zip.by_index(0)?;
        if first.name() != "mimetype" || first.compression() != CompressionMethod::Stored {
            bail!("Invalid mimetype entry");
        }
        let mut s = String::new();
        first.read_to_string(&mut s)?;
        if s != "application/epub+zip" {
            bail!("Wrong EPUB MIME type");
        }
    }

    let mut archive_files = HashSet::new();
    let mut text_entries = BTreeMap::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i)?;
        let name = f.name().to_owned();
        if name.starts_with('/') || name.split('/').any(|p| p == "..") {
            bail!("Unsafe ZIP entry path: {name}");
        }
        if f.is_dir() {
            continue;
        }
        if !archive_files.insert(name.clone()) {
            bail!("Duplicate ZIP entry: {name}");
        }
        if xml_doc_kind(&name).is_some() || css_cleanup::is_css_file(&name) {
            let mut bytes = Vec::new();
            f.read_to_end(&mut bytes)?;
            let text =
                String::from_utf8(bytes).with_context(|| format!("Invalid UTF-8 in {name}"))?;
            text_entries.insert(name, text);
        }
    }

    let container_xml = text_entries
        .get("META-INF/container.xml")
        .ok_or_else(|| anyhow::anyhow!("Missing META-INF/container.xml"))?;
    let opf_paths = parse_container_rootfiles(container_xml)?;

    for opf_path in &opf_paths {
        let opf_xml = text_entries
            .get(opf_path)
            .ok_or_else(|| anyhow::anyhow!("Missing rootfile OPF: {opf_path}"))?;
        validate_opf(opf_path, opf_xml, format, &archive_files)?;
    }

    let mut collected_refs = Vec::new();
    for (name, text) in &text_entries {
        if name == "META-INF/container.xml" || name.ends_with(".opf") {
            continue;
        }
        if let Some(kind) = xml_doc_kind(name) {
            validate_xml_and_collect_refs(name, text, kind, &mut collected_refs)?;
        } else if css_cleanup::is_css_file(name) {
            for uri in extract_css_refs(text) {
                collected_refs.push((name.clone(), uri));
            }
        }
    }

    for (source_file, uri) in collected_refs {
        if is_external_or_non_file_uri(&uri) {
            continue;
        }
        let target = resources::resolve(&source_file, &uri).ok_or_else(|| {
            anyhow::anyhow!("Invalid or escaping reference '{uri}' in {source_file}")
        })?;
        if !archive_files.contains(&target) {
            bail!("Broken reference '{uri}' in {source_file}: missing '{target}'");
        }
    }
    Ok(())
}
