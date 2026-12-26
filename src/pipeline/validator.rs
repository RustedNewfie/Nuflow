use crate::{css_cleanup, html_cleanup, resources, types::OutputFormat};
use anyhow::{bail, Context, Result};
use quick_xml::{
    events::{BytesStart, Event},
    Reader, XmlVersion,
};
use std::{
    collections::{BTreeMap, HashSet},
    fs::File,
    io::Read,
    path::Path,
};
use zip::{CompressionMethod, ZipArchive};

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

fn extract_css_refs(css: &str) -> Vec<String> {
    let clean = css_cleanup::strip_css_comments(css);
    let mut out = Vec::new();
    for_each_css_ref_span(&clean, |start, end| {
        out.push(clean[start..end].to_owned());
    });
    out
}

/// Calls `on_ref(start, end)` for every `url(...)` and `@import "..."` / `@import '...'`
/// target span outside CSS comments (caller strips comments first) and outside quoted
/// CSS string literals such as `content: "url(missing.png)"`.
pub(crate) fn for_each_css_ref_span(css: &str, mut on_ref: impl FnMut(usize, usize)) {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let Some(ch) = css[i..].chars().next() else {
                break;
            };
            i += ch.len_utf8();
            continue;
        }
        if b == b'"' || b == b'\'' {
            i = css_cleanup::skip_quoted_string(css, i).unwrap_or(len);
            continue;
        }
        if (b == b'u' || b == b'U')
            && i + 4 <= len
            && bytes[i..i + 4].eq_ignore_ascii_case(b"url(")
            && (i == 0
                || css[..i]
                    .chars()
                    .next_back()
                    .is_none_or(|ch| !css_cleanup::is_css_ident_char(ch)))
        {
            let mut p = i + 4;
            while p < len && bytes[p].is_ascii_whitespace() {
                p += 1;
            }
            if p < len && (bytes[p] == b'"' || bytes[p] == b'\'') {
                let quote = bytes[p];
                let start = p + 1;
                if let Some(end_after_quote) = css_cleanup::skip_quoted_string(css, p) {
                    let end = if end_after_quote > start && bytes[end_after_quote - 1] == quote {
                        end_after_quote - 1
                    } else {
                        end_after_quote
                    };
                    if start < end {
                        on_ref(start, end);
                    }
                    i = end_after_quote;
                    continue;
                }
                break;
            }
            let start = p;
            while p < len && !bytes[p].is_ascii_whitespace() && bytes[p] != b')' {
                p += 1;
            }
            if start < p {
                on_ref(start, p);
            }
            i = p;
            continue;
        }
        if b == b'@'
            && i + 7 <= len
            && bytes[i..i + 7].eq_ignore_ascii_case(b"@import")
            && bytes.get(i + 7).is_some_and(|c| c.is_ascii_whitespace())
        {
            let mut p = i + 7;
            while p < len && bytes[p].is_ascii_whitespace() {
                p += 1;
            }
            if p < len && (bytes[p] == b'"' || bytes[p] == b'\'') {
                let quote = bytes[p];
                let start = p + 1;
                if let Some(end_after_quote) = css_cleanup::skip_quoted_string(css, p) {
                    let end = if end_after_quote > start && bytes[end_after_quote - 1] == quote {
                        end_after_quote - 1
                    } else {
                        end_after_quote
                    };
                    if start < end {
                        on_ref(start, end);
                    }
                    i = end_after_quote;
                    continue;
                }
                break;
            }
            i = p;
            continue;
        }
        i += 1;
    }
}

fn attr_value_lossy(attr: &quick_xml::events::attributes::Attribute<'_>) -> String {
    attr.normalized_value(XmlVersion::Implicit1_0)
        .map(|v| v.into_owned())
        .unwrap_or_else(|_| String::from_utf8_lossy(attr.value.as_ref().as_bytes()).into_owned())
}

fn collect_tag_refs(
    doc_name: &str,
    kind: XmlDocKind,
    e: &BytesStart<'_>,
    refs: &mut Vec<(String, String)>,
) -> Result<()> {
    let tag_local = e.local_name().as_ref().as_bytes().to_ascii_lowercase();
    let mut style_attr = None;

    for attr_res in e.attributes() {
        let attr = attr_res.with_context(|| format!("Malformed XML attribute in {doc_name}"))?;
        let key_local = attr
            .key
            .local_name()
            .as_ref()
            .as_bytes()
            .to_ascii_lowercase();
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
                            | b"iframe"
                            | b"frame"
                            | b"input",
                        b"src"
                    ) | (b"video", b"poster")
                        | (b"link" | b"a" | b"area" | b"image" | b"use", b"href")
                        | (b"object", b"data")
                );
                if take_attr {
                    refs.push((doc_name.to_owned(), val));
                } else if key_local == b"srcset" || key_local == b"imagesrcset" {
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

enum XmlTagEvent<'a, 'b> {
    Start(&'a BytesStart<'b>),
    Empty(&'a BytesStart<'b>),
    End(&'a [u8]),
    Text(&'a [u8]),
}

fn handle_open_tag(
    name: &str,
    kind: XmlDocKind,
    e: &BytesStart<'_>,
    saw_root: &mut bool,
    stack: &[Vec<u8>],
    in_script: usize,
    refs: &mut Vec<(String, String)>,
) -> Result<()> {
    if *saw_root && stack.is_empty() {
        bail!("Multiple root elements in {name}");
    }
    if !*saw_root {
        if let Some(expected) = kind.expected_root() {
            let actual = e.local_name();
            if !actual.as_ref().as_bytes().eq_ignore_ascii_case(expected) {
                bail!(
                    "Unexpected root element <{}> in {name}",
                    String::from_utf8_lossy(actual.as_ref().as_bytes())
                );
            }
        }
        *saw_root = true;
    }
    if in_script == 0 {
        collect_tag_refs(name, kind, e, refs)?;
    } else {
        for attr_res in e.attributes() {
            attr_res.with_context(|| format!("Malformed XML attribute in {name}"))?;
        }
    }
    Ok(())
}

fn push_style_css_refs(name: &str, raw: &[u8], refs: &mut Vec<(String, String)>) {
    if let Ok(css) = std::str::from_utf8(raw) {
        for uri in extract_css_refs(css) {
            refs.push((name.to_owned(), uri));
        }
    }
}

fn validate_xml_stream(
    name: &str,
    text: &str,
    kind: XmlDocKind,
    refs: &mut Vec<(String, String)>,
    mut on_event: impl FnMut(XmlTagEvent<'_, '_>) -> Result<()>,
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
                handle_open_tag(name, kind, &e, &mut saw_root, &stack, in_script, refs)?;
                on_event(XmlTagEvent::Start(&e))?;

                let local = e.local_name().as_ref().as_bytes().to_ascii_lowercase();
                if local == b"script" {
                    in_script += 1;
                } else if local == b"style" {
                    in_style += 1;
                }

                if strict_xml {
                    stack.push(e.name().as_ref().as_bytes().to_vec());
                } else if !is_html_void_tag(&local) {
                    stack.push(e.name().as_ref().as_bytes().to_ascii_lowercase());
                }
            }
            Event::Empty(e) => {
                handle_open_tag(name, kind, &e, &mut saw_root, &stack, in_script, refs)?;
                on_event(XmlTagEvent::Empty(&e))?;
            }
            Event::End(e) => {
                let local = e.local_name().as_ref().as_bytes().to_ascii_lowercase();
                if local == b"script" {
                    in_script = in_script.saturating_sub(1);
                } else if local == b"style" {
                    in_style = in_style.saturating_sub(1);
                }

                if strict_xml {
                    let expected = stack
                        .pop()
                        .ok_or_else(|| anyhow::anyhow!("Unexpected closing tag in {name}"))?;
                    if expected.as_slice() != e.name().as_ref().as_bytes() {
                        bail!(
                            "Mismatched closing tag </{}> in {name}",
                            String::from_utf8_lossy(e.name().as_ref().as_bytes())
                        );
                    }
                } else {
                    let end_low = e.name().as_ref().as_bytes().to_ascii_lowercase();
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
                on_event(XmlTagEvent::End(e.local_name().as_ref().as_bytes()))?;
            }
            Event::Text(e) => {
                if in_style > 0 && in_script == 0 {
                    push_style_css_refs(name, e.as_ref().as_bytes(), refs);
                }
                on_event(XmlTagEvent::Text(e.as_ref().as_bytes()))?;
            }
            Event::CData(e) if in_style > 0 && in_script == 0 => {
                push_style_css_refs(name, e.as_ref().as_bytes(), refs);
            }
            _ => {}
        }
    }

    if !saw_root || !stack.is_empty() {
        bail!("Unclosed XML/XHTML tags or empty document in {name}");
    }
    Ok(())
}

fn validate_xml_and_collect_refs(
    name: &str,
    text: &str,
    kind: XmlDocKind,
    refs: &mut Vec<(String, String)>,
) -> Result<()> {
    validate_xml_stream(name, text, kind, refs, |_| Ok(()))
}

pub(crate) fn parse_container_rootfiles(container_xml: &str) -> Result<Vec<String>> {
    let mut unused_refs = Vec::new();
    let mut paths = Vec::new();
    validate_xml_stream(
        "META-INF/container.xml",
        container_xml,
        XmlDocKind::Container,
        &mut unused_refs,
        |ev| {
            if let XmlTagEvent::Empty(e) | XmlTagEvent::Start(e) = ev {
                if e.local_name().as_ref().as_bytes() == b"rootfile" {
                    for a in e.attributes() {
                        let a = a?;
                        if a.key.local_name().as_ref().as_bytes() == b"full-path" {
                            paths.push(a.normalized_value(XmlVersion::Implicit1_0)?.into_owned());
                        }
                    }
                }
            }
            Ok(())
        },
    )?;
    if paths.is_empty() {
        bail!("Missing rootfile in META-INF/container.xml");
    }
    Ok(paths)
}

struct OpfValidationState<'a> {
    opf_path: &'a str,
    format: OutputFormat,
    archive_files: &'a HashSet<String>,
    metadata_depth: usize,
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
    manifest_media: std::collections::HashMap<String, String>,
    dc_title: bool,
    dc_identifier: bool,
    dc_language: bool,
    current_dc: Option<&'static str>,
}

impl<'a> OpfValidationState<'a> {
    fn new(opf_path: &'a str, format: OutputFormat, archive_files: &'a HashSet<String>) -> Self {
        Self {
            opf_path,
            format,
            archive_files,
            metadata_depth: 0,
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
            manifest_media: std::collections::HashMap::new(),
            dc_title: false,
            dc_identifier: false,
            dc_language: false,
            current_dc: None,
        }
    }

    fn check_child_tag(&mut self, local: &[u8], e: &BytesStart<'_>) -> Result<()> {
        if self.in_manifest && local == b"item" {
            let mut id = None;
            let mut href = None;
            let mut media = None;
            for a in e.attributes() {
                let a = a?;
                match a.key.local_name().as_ref().as_bytes() {
                    b"id" => id = Some(a.normalized_value(XmlVersion::Implicit1_0)?.into_owned()),
                    b"href" => {
                        href = Some(a.normalized_value(XmlVersion::Implicit1_0)?.into_owned())
                    }
                    b"media-type" => {
                        media = Some(a.normalized_value(XmlVersion::Implicit1_0)?.into_owned())
                    }
                    _ => {}
                }
            }
            let item_id = id
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
                .ok_or_else(|| {
                    anyhow::anyhow!("OPF manifest <item> missing id in {}", self.opf_path)
                })?;
            if let Some(media_type) = &media {
                self.manifest_media
                    .insert(item_id.clone(), media_type.clone());
            }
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
                if a.key.local_name().as_ref().as_bytes() == b"idref" {
                    idref = Some(a.normalized_value(XmlVersion::Implicit1_0)?.into_owned());
                }
            }
            let val = idref
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
                .ok_or_else(|| {
                    anyhow::anyhow!("OPF <itemref> missing idref in {}", self.opf_path)
                })?;
            self.spine_idrefs.push(val);
        } else if self.metadata_depth > 0 && local == b"meta" {
            let mut meta_name = None;
            let mut meta_content = None;
            for a in e.attributes() {
                let a = a?;
                match a.key.local_name().as_ref().as_bytes() {
                    b"name" => {
                        meta_name = Some(a.normalized_value(XmlVersion::Implicit1_0)?.into_owned())
                    }
                    b"content" => {
                        meta_content =
                            Some(a.normalized_value(XmlVersion::Implicit1_0)?.into_owned())
                    }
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
                if a.key.local_name().as_ref().as_bytes() == b"href" {
                    let href = a.normalized_value(XmlVersion::Implicit1_0)?.into_owned();
                    if !is_external_or_non_file_uri(&href) {
                        self.guide_hrefs.push(href);
                    }
                }
            }
        }
        Ok(())
    }

    fn finish(self) -> Result<()> {
        // NF-09: required OPF metadata (EPUB spec: title, identifier, language).
        for (present, name) in [
            (self.dc_title, "dc:title"),
            (self.dc_identifier, "dc:identifier"),
            (self.dc_language, "dc:language"),
        ] {
            if !present {
                bail!("OPF {} missing required metadata <{name}>", self.opf_path);
            }
        }
        if !self.spine_present || self.spine_idrefs.is_empty() {
            bail!("OPF {} has missing or empty <spine>", self.opf_path);
        }
        for idref in &self.spine_idrefs {
            if let Some(media) = self.manifest_media.get(idref) {
                if !matches!(
                    media.as_str(),
                    "application/xhtml+xml" | "image/svg+xml" | "text/html"
                ) {
                    bail!(
                        "OPF <spine> item '{idref}' has non-content media-type '{media}' in {}",
                        self.opf_path
                    );
                }
            }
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
    let mut state = OpfValidationState::new(opf_path, format, archive_files);

    validate_xml_stream(opf_path, opf_xml, XmlDocKind::Opf, &mut unused_refs, |ev| {
        match ev {
            XmlTagEvent::Start(e) => match e.local_name().as_ref().as_bytes() {
                b"metadata" => state.metadata_depth += 1,
                b"manifest" => state.in_manifest = true,
                b"spine" => {
                    state.in_spine = true;
                    state.spine_present = true;
                    for a in e.attributes() {
                        let a = a?;
                        if a.key.local_name().as_ref().as_bytes() == b"toc" {
                            let val = a.normalized_value(XmlVersion::Implicit1_0)?.into_owned();
                            if !val.trim().is_empty() {
                                state.spine_toc = Some(val);
                            }
                        }
                    }
                }
                b"guide" => state.in_guide = true,
                b"title" if state.metadata_depth > 0 => state.current_dc = Some("title"),
                b"identifier" if state.metadata_depth > 0 => state.current_dc = Some("identifier"),
                b"language" if state.metadata_depth > 0 => state.current_dc = Some("language"),
                local => state.check_child_tag(local, e)?,
            },
            XmlTagEvent::Empty(e) => {
                let local = e.local_name();
                if local.as_ref().as_bytes() == b"spine" {
                    state.spine_present = true;
                }
                state.check_child_tag(local.as_ref().as_bytes(), e)?;
            }
            XmlTagEvent::Text(raw) => {
                if let Some(dc) = state.current_dc {
                    if !String::from_utf8_lossy(raw).trim().is_empty() {
                        match dc {
                            "title" => state.dc_title = true,
                            "identifier" => state.dc_identifier = true,
                            _ => state.dc_language = true,
                        }
                    }
                }
            }
            XmlTagEvent::End(local) => match local {
                b"title" if state.current_dc == Some("title") => state.current_dc = None,
                b"identifier" if state.current_dc == Some("identifier") => state.current_dc = None,
                b"language" if state.current_dc == Some("language") => state.current_dc = None,
                b"metadata" => {
                    state.metadata_depth = state.metadata_depth.saturating_sub(1);
                    if state.metadata_depth == 0 {
                        state.current_dc = None;
                    }
                }
                b"manifest" => state.in_manifest = false,
                b"spine" => state.in_spine = false,
                b"guide" => state.in_guide = false,
                _ => {}
            },
        }
        Ok(())
    })?;

    state.finish()
}

pub fn validate(path: &Path, format: OutputFormat) -> Result<()> {
    let mut zip = ZipArchive::new(File::open(path)?)?;
    if zip.len() < 3 {
        bail!("EPUB has too few entries");
    }
    if zip.len() > super::MAX_ARCHIVE_ENTRIES {
        bail!(
            "Archive has too many entries ({} > {})",
            zip.len(),
            super::MAX_ARCHIVE_ENTRIES
        );
    }
    {
        let first = zip.by_index(0)?;
        if first.is_dir()
            || first.name()? != "mimetype"
            || first.compression() != CompressionMethod::Stored
        {
            bail!("Invalid mimetype entry");
        }
        let mut mime_bytes = Vec::new();
        first.take(257).read_to_end(&mut mime_bytes)?;
        if mime_bytes.len() > 256 || mime_bytes.as_slice() != b"application/epub+zip" {
            bail!("Wrong EPUB MIME type");
        }
    }

    let mut seen_entries = HashSet::new();
    let mut archive_files = HashSet::new();
    let mut archive_file_keys = HashSet::new();
    let mut text_entries = BTreeMap::new();
    let mut total_bytes = 0u64;
    let mut declared_total = 0u64;
    for i in 0..zip.len() {
        let f = zip.by_index(i)?;
        let name = f.name()?.into_owned();
        if name.len() > super::MAX_ENTRY_NAME_BYTES {
            bail!(
                "ZIP entry name exceeds length limit ({} bytes > {})",
                name.len(),
                super::MAX_ENTRY_NAME_BYTES
            );
        }
        if super::is_unsafe_zip_entry_path(&name) {
            bail!("Unsafe ZIP entry path: {name}");
        }
        if !seen_entries.insert(name.clone())
            || !archive_file_keys.insert(crate::types::collision_key(&name))
        {
            bail!("Duplicate ZIP entry: {name}");
        }
        if f.is_dir() {
            continue;
        }
        super::check_declared_limits(&name, f.size(), f.compressed_size(), &mut declared_total)?;
        archive_files.insert(name.clone());
        if xml_doc_kind(&name).is_some() || css_cleanup::is_css_file(&name) {
            let compressed_size = f.compressed_size();
            let bytes = super::read_zip_entry_bounded(
                f,
                &name,
                compressed_size,
                super::MAX_ZIP_ENTRY_BYTES,
                &mut total_bytes,
                super::MAX_TOTAL_ARCHIVE_BYTES,
            )?;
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
        if name == "META-INF/container.xml" || resources::is_opf_file(name) {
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

    // NF-09: fragment (#id) targets must exist in the target document.
    let mut doc_ids: std::collections::HashMap<String, HashSet<String>> = Default::default();
    for (name, text) in &text_entries {
        if xml_doc_kind(name).is_some() {
            doc_ids.insert(name.clone(), collect_element_ids(text));
        }
    }
    for (source_file, uri) in collected_refs {
        let fragment = uri.split_once('#').map(|(_, f)| f.to_owned());
        if uri.trim_start().starts_with('#') {
            if let Some(fragment) = fragment.filter(|f| !f.is_empty()) {
                let decoded = percent_decode_fragment(&fragment);
                if !doc_ids
                    .get(&source_file)
                    .is_some_and(|ids| ids.contains(&decoded))
                {
                    bail!("Broken fragment '#{fragment}' in {source_file}: no such id");
                }
            }
            continue;
        }
        if is_external_or_non_file_uri(&uri) {
            continue;
        }
        let target = resources::resolve(&source_file, &uri).ok_or_else(|| {
            anyhow::anyhow!("Invalid or escaping reference '{uri}' in {source_file}")
        })?;
        if !archive_files.contains(&target) {
            bail!("Broken reference '{uri}' in {source_file}: missing '{target}'");
        }
        if let Some(fragment) = fragment.filter(|f| !f.is_empty()) {
            if let Some(ids) = doc_ids.get(&target) {
                let decoded = percent_decode_fragment(&fragment);
                if !ids.contains(&decoded) {
                    bail!("Broken fragment '#{fragment}' in {source_file}: no such id in {target}");
                }
            }
        }
    }
    Ok(())
}

fn collect_element_ids(text: &str) -> HashSet<String> {
    let mut ids = HashSet::new();
    let mut reader = Reader::from_str(strip_utf8_bom(text));
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                for attr in e.attributes().flatten() {
                    if attr.key.local_name().as_ref().as_bytes() == b"id" {
                        if let Ok(v) = attr.normalized_value(XmlVersion::Implicit1_0) {
                            ids.insert(v.into_owned());
                        }
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    ids
}

fn percent_decode_fragment(fragment: &str) -> String {
    let bytes = fragment.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (
                html_cleanup::hex_nibble(bytes[i + 1]),
                html_cleanup::hex_nibble(bytes[i + 2]),
            ) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Required dc metadata present in an OPF document (NF-09 preflight helper).
pub(crate) fn missing_required_metadata(opf_xml: &str) -> Vec<&'static str> {
    let mut found = HashSet::new();
    let mut reader = Reader::from_str(strip_utf8_bom(opf_xml));
    let mut metadata_depth = 0usize;
    let mut current: Option<&'static str> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let local = e.local_name();
                if local.as_ref().as_bytes() == b"metadata" {
                    metadata_depth += 1;
                } else if metadata_depth > 0 {
                    current = match local.as_ref().as_bytes() {
                        b"title" => Some("dc:title"),
                        b"identifier" => Some("dc:identifier"),
                        b"language" => Some("dc:language"),
                        _ => current,
                    };
                }
            }
            Ok(Event::Text(e)) => {
                if let Some(dc) = current {
                    if !String::from_utf8_lossy(e.as_ref().as_bytes())
                        .trim()
                        .is_empty()
                    {
                        found.insert(dc);
                    }
                }
            }
            Ok(Event::End(e)) => {
                let local = e.local_name();
                match local.as_ref().as_bytes() {
                    b"metadata" => {
                        metadata_depth = metadata_depth.saturating_sub(1);
                        if metadata_depth == 0 {
                            current = None;
                        }
                    }
                    b"title" if current == Some("dc:title") => current = None,
                    b"identifier" if current == Some("dc:identifier") => current = None,
                    b"language" if current == Some("dc:language") => current = None,
                    _ => {}
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    ["dc:title", "dc:identifier", "dc:language"]
        .into_iter()
        .filter(|name| !found.contains(name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::missing_required_metadata;

    #[test]
    fn missing_required_metadata_scopes_to_metadata_and_matches_end_tags() {
        let outside_only = r#"<package><manifest><item id="a"/><title>Outside</title><identifier>urn:x</identifier><language>en</language></manifest><metadata/></package>"#;
        assert_eq!(
            missing_required_metadata(outside_only),
            vec!["dc:title", "dc:identifier", "dc:language"]
        );

        let nested_in_metadata = r#"<package><metadata><dc:title><span/>My Book</dc:title><dc:identifier>urn:1</dc:identifier><dc:language>pl</dc:language></metadata></package>"#;
        assert!(missing_required_metadata(nested_in_metadata).is_empty());
    }
}
