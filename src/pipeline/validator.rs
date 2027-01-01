use crate::{
    css_cleanup,
    errors::{error_code, ErrorCode, NuflowError},
    resources,
    types::OutputFormat,
};
use anyhow::{bail, Context, Result};
use quick_xml::{
    events::{BytesStart, Event},
    Reader, XmlVersion,
};
use std::{collections::HashSet, fs::File, io::Read, path::Path};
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

pub(crate) const MAX_XML_DEPTH: usize = 512;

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
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('?') {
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
        let image_set_len = if (b == b'i' || b == b'I')
            && i + 10 <= len
            && bytes[i..i + 10].eq_ignore_ascii_case(b"image-set(")
        {
            Some(10usize)
        } else if b == b'-'
            && i + 18 <= len
            && bytes[i..i + 18].eq_ignore_ascii_case(b"-webkit-image-set(")
        {
            Some(18usize)
        } else {
            None
        };
        if let Some(prefix_len) = image_set_len {
            let word_boundary = i == 0
                || css[..i]
                    .chars()
                    .next_back()
                    .is_none_or(|ch| !css_cleanup::is_css_ident_char(ch));
            if word_boundary {
                let mut p = i + prefix_len;
                let mut paren = 1usize;
                while p < len && paren > 0 {
                    let pb = bytes[p];
                    if pb >= 0x80 {
                        let Some(ch) = css[p..].chars().next() else {
                            break;
                        };
                        p += ch.len_utf8();
                        continue;
                    }
                    if (pb == b'u' || pb == b'U')
                        && p + 4 <= len
                        && bytes[p..p + 4].eq_ignore_ascii_case(b"url(")
                        && css[..p]
                            .chars()
                            .next_back()
                            .is_none_or(|ch| !css_cleanup::is_css_ident_char(ch))
                    {
                        let mut q = p + 4;
                        while q < len && bytes[q].is_ascii_whitespace() {
                            q += 1;
                        }
                        if q < len && (bytes[q] == b'"' || bytes[q] == b'\'') {
                            let quote = bytes[q];
                            let start = q + 1;
                            if let Some(end_after_quote) = css_cleanup::skip_quoted_string(css, q) {
                                let end = if end_after_quote > start
                                    && bytes[end_after_quote - 1] == quote
                                {
                                    end_after_quote - 1
                                } else {
                                    end_after_quote
                                };
                                if start < end {
                                    on_ref(start, end);
                                }
                                p = end_after_quote;
                                continue;
                            }
                            p = len;
                            break;
                        }
                        let start = q;
                        while q < len && !bytes[q].is_ascii_whitespace() && bytes[q] != b')' {
                            q += 1;
                        }
                        if start < q {
                            on_ref(start, q);
                        }
                        p = q;
                        continue;
                    }
                    if pb == b'"' || pb == b'\'' {
                        let quote = pb;
                        let start = p + 1;
                        if let Some(end_after_quote) = css_cleanup::skip_quoted_string(css, p) {
                            if paren == 1 {
                                let end = if end_after_quote > start
                                    && bytes[end_after_quote - 1] == quote
                                {
                                    end_after_quote - 1
                                } else {
                                    end_after_quote
                                };
                                if start < end {
                                    on_ref(start, end);
                                }
                            }
                            p = end_after_quote;
                            continue;
                        }
                        p = len;
                        break;
                    }
                    match pb {
                        b'(' => paren += 1,
                        b')' => paren -= 1,
                        _ => {}
                    }
                    p += 1;
                }
                i = p;
                continue;
            }
        }
        if b == b'@'
            && i + 7 <= len
            && bytes[i..i + 7].eq_ignore_ascii_case(b"@import")
            && bytes
                .get(i + 7)
                .is_some_and(|c| c.is_ascii_whitespace() || matches!(c, b'"' | b'\''))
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
                } else if local == b"style" && in_script == 0 {
                    in_style += 1;
                }

                // NF2-16: cap nesting so a hostile document cannot grow the
                // tag stack without bound (entry cap alone allowed ~10^7 tags).
                if stack.len() >= MAX_XML_DEPTH {
                    bail!("XML nesting deeper than {MAX_XML_DEPTH} in {name}");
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
                } else if local == b"style" && in_script == 0 {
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
                    if let Some(pos) = stack.iter().rposition(|tag| tag == &end_low) {
                        stack.truncate(pos);
                    } else {
                        bail!(
                            "Unexpected closing tag </{}> in {name}",
                            String::from_utf8_lossy(&end_low)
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

    if strict_xml {
        if !saw_root || !stack.is_empty() {
            bail!("Unclosed XML/XHTML tags or empty document in {name}");
        }
    } else {
        if !saw_root {
            bail!("Empty HTML document in {name}");
        }
        let allowed_unclosed = |tag: &[u8]| {
            matches!(
                tag,
                b"p" | b"li" | b"tr" | b"td" | b"th" | b"dt" | b"dd" | b"html" | b"body" | b"head"
            )
        };
        if !stack.iter().all(|tag| allowed_unclosed(tag)) {
            bail!("Unclosed HTML tags in {name}");
        }
    }
    Ok(())
}

fn validate_xml_and_collect_refs_and_ids(
    name: &str,
    text: &str,
    kind: XmlDocKind,
    refs: &mut Vec<(String, String)>,
    ids: &mut HashSet<String>,
) -> Result<()> {
    let strict_xml = kind.strict_xml();
    validate_xml_stream(name, text, kind, refs, |ev| {
        if let XmlTagEvent::Start(e) | XmlTagEvent::Empty(e) = ev {
            let is_a_tag = e
                .local_name()
                .as_ref()
                .as_bytes()
                .eq_ignore_ascii_case(b"a");
            for attr_res in e.attributes() {
                let attr =
                    attr_res.with_context(|| format!("Malformed XML attribute in {name}"))?;
                let key_raw = attr.key.as_ref().as_bytes();
                let is_id = if strict_xml {
                    key_raw == b"id" || key_raw == b"xml:id"
                } else {
                    key_raw.eq_ignore_ascii_case(b"id") || key_raw.eq_ignore_ascii_case(b"xml:id")
                };
                let is_name_anchor = is_a_tag && key_raw.eq_ignore_ascii_case(b"name");
                if is_id || is_name_anchor {
                    let val = attr
                        .normalized_value(XmlVersion::Implicit1_0)
                        .with_context(|| format!("Invalid XML attribute value in {name}"))?;
                    let trimmed = val.trim();
                    if !trimmed.is_empty() {
                        ids.insert(trimmed.to_owned());
                    }
                }
            }
        }
        Ok(())
    })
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

#[derive(Default)]
struct DcMetadataTracker {
    metadata_depth: usize,
    current_dc: Option<&'static str>,
    has_title: bool,
    has_identifier: bool,
    has_language: bool,
}

impl DcMetadataTracker {
    fn on_start(&mut self, local: &[u8]) -> bool {
        match local {
            b"metadata" => {
                self.metadata_depth += 1;
                true
            }
            b"title" if self.metadata_depth > 0 => {
                self.current_dc = Some("dc:title");
                true
            }
            b"identifier" if self.metadata_depth > 0 => {
                self.current_dc = Some("dc:identifier");
                true
            }
            b"language" if self.metadata_depth > 0 => {
                self.current_dc = Some("dc:language");
                true
            }
            _ => false,
        }
    }

    fn on_text(&mut self, raw: &[u8]) {
        if let Some(dc) = self.current_dc {
            if !String::from_utf8_lossy(raw).trim().is_empty() {
                match dc {
                    "dc:title" => self.has_title = true,
                    "dc:identifier" => self.has_identifier = true,
                    _ => self.has_language = true,
                }
            }
        }
    }

    fn on_end(&mut self, local: &[u8]) -> bool {
        match local {
            b"metadata" => {
                self.metadata_depth = self.metadata_depth.saturating_sub(1);
                if self.metadata_depth == 0 {
                    self.current_dc = None;
                }
                true
            }
            b"title" if self.current_dc == Some("dc:title") => {
                self.current_dc = None;
                true
            }
            b"identifier" if self.current_dc == Some("dc:identifier") => {
                self.current_dc = None;
                true
            }
            b"language" if self.current_dc == Some("dc:language") => {
                self.current_dc = None;
                true
            }
            _ => false,
        }
    }

    fn missing(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if !self.has_title {
            out.push("dc:title");
        }
        if !self.has_identifier {
            out.push("dc:identifier");
        }
        if !self.has_language {
            out.push("dc:language");
        }
        out
    }
}

struct OpfValidationState<'a> {
    opf_path: &'a str,
    format: OutputFormat,
    archive_files: &'a HashSet<String>,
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
    dc: DcMetadataTracker,
}

impl<'a> OpfValidationState<'a> {
    fn new(opf_path: &'a str, format: OutputFormat, archive_files: &'a HashSet<String>) -> Self {
        Self {
            opf_path,
            format,
            archive_files,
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
            dc: DcMetadataTracker::default(),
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
            let href = href
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "OPF manifest <item> '{item_id}' missing href in {}",
                        self.opf_path
                    )
                })?;
            let media_type = media
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "OPF manifest <item> '{item_id}' missing media-type in {}",
                        self.opf_path
                    )
                })?;
            self.manifest_media
                .insert(item_id.clone(), media_type.clone());
            if !self.manifest_ids.insert(item_id.clone()) {
                bail!(
                    "Duplicate manifest item id '{item_id}' in {}",
                    self.opf_path
                );
            }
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
                if media_type != self.format.mime_type() {
                    bail!(
                        "Incorrect {} MIME type for {resolved}: {media_type:?}",
                        self.format.label()
                    );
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
        } else if self.dc.metadata_depth > 0 && local == b"meta" {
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
        if let Some(missing) = self.dc.missing().into_iter().next() {
            bail!(
                "OPF {} missing required metadata <{missing}>",
                self.opf_path
            );
        }
        if !self.spine_present || self.spine_idrefs.is_empty() {
            bail!("OPF {} has missing or empty <spine>", self.opf_path);
        }
        for idref in &self.spine_idrefs {
            if let Some(media) = self.manifest_media.get(idref) {
                if !matches!(
                    media.as_str(),
                    "application/xhtml+xml"
                        | "image/svg+xml"
                        | "text/html"
                        | "application/x-dtbook+xml"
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
            XmlTagEvent::Start(e) => {
                let local = e.local_name();
                let local_bytes = local.as_ref().as_bytes();
                if state.dc.on_start(local_bytes) {
                    return Ok(());
                }
                match local_bytes {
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
                    other => state.check_child_tag(other, e)?,
                }
            }
            XmlTagEvent::Empty(e) => {
                let local = e.local_name();
                if local.as_ref().as_bytes() == b"spine" {
                    state.spine_present = true;
                }
                state.check_child_tag(local.as_ref().as_bytes(), e)?;
            }
            XmlTagEvent::Text(raw) => state.dc.on_text(raw),
            XmlTagEvent::End(local) => {
                if state.dc.on_end(local) {
                    return Ok(());
                }
                match local {
                    b"manifest" => state.in_manifest = false,
                    b"spine" => state.in_spine = false,
                    b"guide" => state.in_guide = false,
                    _ => {}
                }
            }
        }
        Ok(())
    })?;

    state.finish()
}

/// CRC-32 (IEEE) table for NF2-03 streaming verification; computed ourselves
/// so validation does not depend on the zip reader's CRC behaviour.
const CRC32_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut k = 0;
        while k < 8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
            k += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
};

fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        crc = CRC32_TABLE[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc
}

/// NF2-03: stream-decompress one entry fully, verifying actual length vs the
/// central-directory declaration and the stored CRC-32. Returns (head, tail)
/// samples for image sanity checks. Memory is O(chunk), never O(entry).
fn stream_verify_entry<R: Read>(
    mut reader: R,
    name: &str,
    declared: u64,
    expected_crc: u32,
    total_bytes: &mut u64,
) -> Result<([u8; 16], usize, [u8; 16], usize)> {
    let mut buf = [0u8; 64 * 1024];
    let mut actual = 0u64;
    let mut crc = 0xFFFF_FFFFu32;
    let mut head = [0u8; 16];
    let mut head_len = 0usize;
    let mut tail = [0u8; 16];
    let mut tail_len = 0usize;
    loop {
        let n = reader
            .read(&mut buf)
            .with_context(|| format!("Decompressing ZIP entry {name}"))?;
        if n == 0 {
            break;
        }
        let chunk = &buf[..n];
        actual = actual.saturating_add(n as u64);
        if actual > super::MAX_ZIP_ENTRY_BYTES {
            bail!(
                "ZIP entry exceeds size limit ({} bytes): {name}",
                super::MAX_ZIP_ENTRY_BYTES
            );
        }
        crc = crc32_update(crc, chunk);
        if head_len < head.len() {
            let take = (head.len() - head_len).min(n);
            head[head_len..head_len + take].copy_from_slice(&chunk[..take]);
            head_len += take;
        }
        if n >= tail.len() {
            tail.copy_from_slice(&chunk[n - 16..]);
            tail_len = tail.len();
        } else {
            let keep = tail_len.min(tail.len() - n);
            tail.copy_within(tail_len - keep..tail_len, 0);
            tail[keep..keep + n].copy_from_slice(chunk);
            tail_len = keep + n;
        }
    }
    if actual != declared {
        bail!("ZIP entry {name} decompressed to {actual} bytes, central directory declares {declared}");
    }
    if !crc != expected_crc {
        bail!("CRC-32 mismatch in ZIP entry {name}: data is corrupt");
    }
    *total_bytes = total_bytes
        .checked_add(actual)
        .ok_or_else(|| anyhow::anyhow!("Archive decompressed size overflow at {name}"))?;
    if *total_bytes > super::MAX_TOTAL_ARCHIVE_BYTES {
        bail!(
            "EPUB exceeds total decompressed size limit ({} bytes)",
            super::MAX_TOTAL_ARCHIVE_BYTES
        );
    }
    Ok((head, head_len, tail, tail_len))
}

/// NF2-03: cheap head/tail sanity for images validation does not decode
/// (preserved animated/multi-page/CMYK files included): magic must match the
/// extension family and the format trailer must be present, so a truncated
/// or corrupt-beyond-header image cannot pass as "validated".
fn check_image_head_tail(name: &str, len: u64, head: &[u8], tail: &[u8]) -> Result<()> {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let bad = |what: &str| anyhow::anyhow!("Corrupt image {name}: {what}");
    match ext.as_str() {
        "jpg" | "jpeg" => {
            if !head.starts_with(&[0xFF, 0xD8]) {
                return Err(bad("missing JPEG SOI marker"));
            }
            if len < 4 || !tail.ends_with(&[0xFF, 0xD9]) {
                return Err(bad("missing JPEG EOI marker (truncated?)"));
            }
        }
        "png" => {
            if !head.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
                return Err(bad("missing PNG signature"));
            }
            // IEND chunk: length 0, "IEND", CRC AE426082.
            if !tail.ends_with(&[0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82]) {
                return Err(bad("missing PNG IEND chunk (truncated?)"));
            }
        }
        "gif" => {
            if !(head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a")) {
                return Err(bad("missing GIF header"));
            }
            if tail.last() != Some(&0x3B) {
                return Err(bad("missing GIF trailer (truncated?)"));
            }
        }
        "webp" => {
            if head.len() < 12 || &head[0..4] != b"RIFF" || &head[8..12] != b"WEBP" {
                return Err(bad("missing RIFF/WEBP header"));
            }
            let riff_len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as u64;
            if riff_len + 8 != len {
                return Err(bad("RIFF size does not match entry length (truncated?)"));
            }
        }
        "bmp" => {
            if head.len() < 14 || &head[0..2] != b"BM" {
                return Err(bad("missing or truncated BMP header"));
            }
            let file_size = u32::from_le_bytes([head[2], head[3], head[4], head[5]]) as u64;
            if file_size < 14 || len < file_size {
                return Err(bad("BMP file size truncated compared to header"));
            }
        }
        "tif" | "tiff" => {
            if head.len() < 8 || !(head.starts_with(b"II*\0") || head.starts_with(b"MM\0*")) {
                return Err(bad("missing TIFF header"));
            }
            let ifd_offset = if &head[0..2] == b"II" {
                u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as u64
            } else {
                u32::from_be_bytes([head[4], head[5], head[6], head[7]]) as u64
            };
            if ifd_offset < 8 || ifd_offset.saturating_add(2) > len {
                return Err(bad("TIFF IFD offset outside image bounds (truncated?)"));
            }
        }
        _ => {}
    }
    Ok(())
}

fn read_text_entry(zip: &mut ZipArchive<File>, index: usize, name: &str) -> Result<String> {
    let f = zip.by_index(index)?;
    let compressed_size = f.compressed_size();
    let mut total = 0u64;
    let bytes = super::read_zip_entry_bounded(
        f,
        name,
        compressed_size,
        super::MAX_ZIP_ENTRY_BYTES,
        &mut total,
        super::MAX_TOTAL_ARCHIVE_BYTES,
    )?;
    String::from_utf8(bytes).with_context(|| format!("Invalid UTF-8 in {name}"))
}

/// Validate an EPUB output. NF2-09: failures always carry a typed
/// `ErrorCode` (untyped internals are mapped to `ValidationFailed` here, at
/// the boundary, with the original detail preserved).
pub fn validate(path: &Path, format: OutputFormat) -> Result<()> {
    validate_inner(path, format).map_err(|e| {
        if error_code(&e).is_some() {
            e
        } else {
            anyhow::Error::new(NuflowError::new(
                ErrorCode::ValidationFailed,
                format!("{e:#}"),
            ))
        }
    })
}

fn validate_inner(path: &Path, format: OutputFormat) -> Result<()> {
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
            || first.size() != 20
            || first.compressed_size() != 20
        {
            bail!("Invalid mimetype entry");
        }
        let mut mime_bytes = Vec::new();
        first.take(21).read_to_end(&mut mime_bytes)?;
        if mime_bytes.as_slice() != b"application/epub+zip" {
            bail!("Wrong EPUB MIME type");
        }
    }

    // Pass 1 (NF2-02/NF2-03): metadata checks plus full streaming
    // decompression of EVERY entry (binary included) verifying length and
    // CRC-32. No entry payload is retained; text documents are re-read one
    // at a time in pass 2, so validator RAM is O(largest document), not
    // O(all text).
    let mut seen_entries = HashSet::new();
    let mut archive_files = HashSet::new();
    let mut archive_file_keys = HashSet::new();
    let mut text_indices: Vec<(usize, String)> = Vec::new();
    let mut container_index: Option<usize> = None;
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
        let declared = f.size();
        let crc = f.crc32();
        super::check_declared_limits(&name, declared, f.compressed_size(), &mut declared_total)?;
        archive_files.insert(name.clone());
        let (head, head_len, tail, tail_len) =
            stream_verify_entry(f, &name, declared, crc, &mut total_bytes)?;
        check_image_head_tail(&name, declared, &head[..head_len], &tail[..tail_len])?;
        if name == "META-INF/container.xml" {
            container_index = Some(i);
        }
        if xml_doc_kind(&name).is_some() || css_cleanup::is_css_file(&name) {
            text_indices.push((i, name));
        }
    }

    // Pass 2: container + OPF(s), then each remaining text document alone.
    let container_index =
        container_index.ok_or_else(|| anyhow::anyhow!("Missing META-INF/container.xml"))?;
    let container_xml = read_text_entry(&mut zip, container_index, "META-INF/container.xml")?;
    let opf_paths = parse_container_rootfiles(&container_xml)?;
    drop(container_xml);

    let index_of = |target: &str| {
        text_indices
            .iter()
            .find(|(_, n)| n == target)
            .map(|(i, _)| *i)
    };
    for opf_path in &opf_paths {
        let idx = index_of(opf_path)
            .ok_or_else(|| anyhow::anyhow!("Missing rootfile OPF: {opf_path}"))?;
        let opf_xml = read_text_entry(&mut zip, idx, opf_path)?;
        validate_opf(opf_path, &opf_xml, format, &archive_files)?;
    }

    let mut collected_refs = Vec::new();
    // NF-09: fragment (#id) targets must exist in the target document.
    let mut doc_ids: std::collections::HashMap<String, HashSet<String>> = Default::default();
    for (idx, name) in &text_indices {
        if name == "META-INF/container.xml" || resources::is_opf_file(name) {
            continue;
        }
        let text = read_text_entry(&mut zip, *idx, name)?;
        if let Some(kind) = xml_doc_kind(name) {
            let mut ids = HashSet::new();
            validate_xml_and_collect_refs_and_ids(
                name,
                &text,
                kind,
                &mut collected_refs,
                &mut ids,
            )?;
            doc_ids.insert(name.clone(), ids);
        } else if css_cleanup::is_css_file(name) {
            for uri in extract_css_refs(&text) {
                collected_refs.push((name.clone(), uri));
            }
        }
    }
    for (source_file, uri) in collected_refs {
        let fragment = uri
            .split_once('#')
            .map(|(_, f)| f.split('?').next().unwrap_or(f).to_owned());
        if uri.trim_start().starts_with('#') {
            if let Some(fragment) = fragment.filter(|f| !f.is_empty()) {
                let decoded = resources::decode_percent_lossy(&fragment);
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
                let decoded = resources::decode_percent_lossy(&fragment);
                if !ids.contains(&decoded) {
                    bail!("Broken fragment '#{fragment}' in {source_file}: no such id in {target}");
                }
            }
        }
    }
    Ok(())
}

/// Required dc metadata present in an OPF document (NF-09 preflight helper).
/// Returns an error if the OPF XML is malformed instead of misreporting missing metadata.
pub(crate) fn check_required_metadata(opf_xml: &str) -> Result<Vec<&'static str>> {
    let mut dc = DcMetadataTracker::default();
    let mut reader = Reader::from_str(strip_utf8_bom(opf_xml));
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let local = e.local_name();
                let _ = dc.on_start(local.as_ref().as_bytes());
            }
            Ok(Event::Text(e)) => dc.on_text(e.as_ref().as_bytes()),
            Ok(Event::End(e)) => {
                let local = e.local_name();
                let _ = dc.on_end(local.as_ref().as_bytes());
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(err).context("Malformed OPF XML"),
            _ => {}
        }
    }
    Ok(dc.missing())
}

/// Required dc metadata present in an OPF document (NF-09 preflight helper).
#[cfg(test)]
pub(crate) fn missing_required_metadata(opf_xml: &str) -> Vec<&'static str> {
    check_required_metadata(opf_xml).unwrap_or_else(|_| DcMetadataTracker::default().missing())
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
