//! URI-aware reference processing and OPF manifest reconciliation.
//! Conservative: unrecognized references never justify deletion.
use crate::{
    errors::{ErrorCode, NuflowError},
    types::{CancelToken, Entry, OutputFormat},
};
use anyhow::Result;
use quick_xml::{
    events::{attributes::Attribute, Event},
    Reader, XmlVersion,
};
use regex::Regex;
use std::{
    collections::{hash_map::DefaultHasher, HashMap, HashSet},
    hash::Hasher,
    sync::OnceLock,
};

pub(crate) fn decode_percent_lossy(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (
                crate::html_cleanup::hex_nibble(bytes[i + 1]),
                crate::html_cleanup::hex_nibble(bytes[i + 2]),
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

fn decode_percent(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if i + 2 >= b.len() {
                return None;
            }
            let hi = crate::html_cleanup::hex_nibble(b[i + 1])?;
            let lo = crate::html_cleanup::hex_nibble(b[i + 2])?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn encode_uri(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn resolve(base: &str, uri: &str) -> Option<String> {
    let raw = uri.split(['#', '?']).next()?;
    if raw.is_empty()
        || raw.starts_with('/')
        || raw.starts_with('#')
        || raw.starts_with("//")
        || raw.contains(':')
        || raw.contains('\\')
        || raw.contains('\0')
    {
        return None;
    }
    let decoded = decode_percent(raw)?;
    if decoded.contains('\0')
        || decoded.contains('\\')
        || decoded.contains(':')
        || decoded.starts_with('/')
    {
        return None;
    }
    let mut segments: Vec<&str> = base
        .rsplit_once('/')
        .map(|(p, _)| p.split('/').collect())
        .unwrap_or_default();
    for seg in decoded.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            _ => segments.push(seg),
        }
    }
    if segments.is_empty() {
        return None;
    }
    Some(segments.join("/"))
}

pub fn relative(base: &str, target: &str) -> String {
    let a: Vec<_> = base
        .rsplit_once('/')
        .map(|(p, _)| p.split('/').collect())
        .unwrap_or_default();
    let b: Vec<_> = target.split('/').collect();
    let common = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut p = vec![".."; a.len() - common];
    p.extend_from_slice(&b[common..]);
    encode_uri(&p.join("/"))
}

pub fn is_opf_file(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("opf"))
}

pub fn is_text(name: &str) -> bool {
    matches!(
        name.rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "opf" | "xhtml" | "html" | "htm" | "css" | "ncx" | "svg" | "xml" | "smil"
    )
}

fn strip_comments(text: &str) -> String {
    if !text.contains("<!--") && !text.contains("<![CDATA[") {
        return text.to_owned();
    }
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut last = 0usize;
    let mut i = 0usize;
    while i < len {
        if bytes[i] == b'<' {
            if text[i..].starts_with("<!--") {
                if let Some(next) = crate::css_cleanup::skip_markup_ignored(text, i) {
                    out.push_str(&text[last..i]);
                    out.push(' ');
                    i = next;
                    last = next;
                    continue;
                }
            } else if text[i..].starts_with("<![CDATA[") {
                if let Some(next) = crate::css_cleanup::skip_markup_ignored(text, i) {
                    i = next;
                    continue;
                }
            }
        }
        i += 1;
    }
    if last == 0 {
        return text.to_owned();
    }
    out.push_str(&text[last..]);
    out
}

fn comment_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    if !text.contains("<!--") && !text.contains("<![CDATA[") && !text.contains("<?") {
        return ranges;
    }
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    while i < len {
        if bytes[i] == b'<' {
            if let Some(next) = crate::css_cleanup::skip_markup_ignored_or_pi(text, i) {
                ranges.push((i, next));
                i = next;
                continue;
            }
        }
        i += 1;
    }
    ranges
}

fn find_opf_tag_close(
    text: &str,
    start_after_open: usize,
    comments: &[(usize, usize)],
    target_local: &[u8],
) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut pos = start_after_open;
    let mut depth = 1usize;
    while let Some(rel) = text[pos..].find('<') {
        let lt = pos + rel;
        let idx = comments.partition_point(|&(_, e)| e <= lt);
        if let Some(&(c_start, c_end)) = comments.get(idx) {
            if lt >= c_start && lt < c_end {
                pos = c_end;
                continue;
            }
        }
        if bytes.get(lt + 1) == Some(&b'/') {
            let mut after_slash = lt + 2;
            let mut scan = after_slash;
            while scan < bytes.len()
                && (bytes[scan].is_ascii_alphanumeric()
                    || matches!(bytes[scan], b'_' | b'.' | b'-'))
            {
                scan += 1;
            }
            if bytes.get(scan) == Some(&b':') && scan > after_slash {
                after_slash = scan + 1;
            }
            if let Some(tag_head) = bytes[after_slash..].get(..target_local.len()) {
                let after_tag = after_slash + target_local.len();
                let boundary_ok = bytes
                    .get(after_tag)
                    .is_some_and(|b| b.is_ascii_whitespace() || *b == b'>');
                if tag_head.eq_ignore_ascii_case(target_local) && boundary_ok {
                    if let Some(tag_end) = find_xml_tag_end(text, after_tag) {
                        depth -= 1;
                        if depth == 0 {
                            return Some(tag_end);
                        }
                        pos = tag_end;
                        continue;
                    }
                }
            }
        } else if bytes.get(lt + 1).is_some_and(|b| b.is_ascii_alphabetic()) {
            let mut after_lt = lt + 1;
            let mut scan = after_lt;
            while scan < bytes.len()
                && (bytes[scan].is_ascii_alphanumeric()
                    || matches!(bytes[scan], b'_' | b'.' | b'-'))
            {
                scan += 1;
            }
            if bytes.get(scan) == Some(&b':') && scan > after_lt {
                after_lt = scan + 1;
            }
            if let Some(tag_head) = bytes[after_lt..].get(..target_local.len()) {
                let after_tag = after_lt + target_local.len();
                let boundary_ok = bytes
                    .get(after_tag)
                    .is_some_and(|b| b.is_ascii_whitespace() || *b == b'/' || *b == b'>');
                if tag_head.eq_ignore_ascii_case(target_local) && boundary_ok {
                    if let Some(tag_end) = find_xml_tag_end(text, after_tag) {
                        if !text[lt..tag_end].trim_end().ends_with("/>") {
                            depth += 1;
                        }
                        pos = tag_end;
                        continue;
                    }
                }
            }
        }
        pos = lt + 1;
    }
    None
}

fn find_opf_tag_spans(
    text: &str,
    comments: &[(usize, usize)],
    target_local: &[u8],
) -> Vec<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = text[pos..].find('<') {
        let start = pos + rel;
        let idx = comments.partition_point(|&(_, e)| e <= start);
        if let Some(&(c_start, c_end)) = comments.get(idx) {
            if start >= c_start && start < c_end {
                pos = c_end;
                continue;
            }
        }
        let mut after_lt = start + 1;
        let mut scan = after_lt;
        while scan < bytes.len()
            && (bytes[scan].is_ascii_alphanumeric() || matches!(bytes[scan], b'_' | b'.' | b'-'))
        {
            scan += 1;
        }
        if bytes.get(scan) == Some(&b':') && scan > after_lt {
            after_lt = scan + 1;
        }
        let Some(tag_head) = bytes[after_lt..].get(..target_local.len()) else {
            pos = start + 1;
            continue;
        };
        let after_tag = after_lt + target_local.len();
        let boundary_ok = bytes
            .get(after_tag)
            .is_some_and(|b| b.is_ascii_whitespace() || *b == b'/' || *b == b'>');
        if tag_head.eq_ignore_ascii_case(target_local) && boundary_ok {
            if let Some(open_end) = find_xml_tag_end(text, after_tag) {
                let is_self_closing = text[start..open_end].trim_end().ends_with("/>");
                let end = if is_self_closing {
                    open_end
                } else {
                    find_opf_tag_close(text, open_end, comments, target_local).unwrap_or(open_end)
                };
                spans.push((start, end));
                pos = end;
                continue;
            }
            break;
        }
        pos = start + 1;
    }
    spans
}

fn find_opf_child_spans(
    text: &str,
    comments: &[(usize, usize)],
    parent_local: &[u8],
    child_local: &[u8],
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (p_start, p_end) in find_opf_tag_spans(text, comments, parent_local) {
        let Some(open_end) = find_xml_tag_end(text, p_start + 1) else {
            continue;
        };
        if open_end >= p_end {
            continue;
        }
        let inner = &text[open_end..p_end];
        let inner_comments: Vec<(usize, usize)> = comments
            .iter()
            .filter(|&&(cs, ce)| ce > open_end && cs < p_end)
            .map(|&(cs, ce)| (cs.saturating_sub(open_end), ce.min(p_end) - open_end))
            .collect();
        for (c_start, c_end) in find_opf_tag_spans(inner, &inner_comments, child_local) {
            out.push((open_end + c_start, open_end + c_end));
        }
    }
    out
}

fn find_opf_item_spans(text: &str, comments: &[(usize, usize)]) -> Vec<(usize, usize)> {
    find_opf_child_spans(text, comments, b"manifest", b"item")
}

fn opf_attr_value(attr: &Attribute<'_>) -> Option<String> {
    attr.normalized_value(XmlVersion::Implicit1_0)
        .ok()
        .map(|v| v.into_owned())
}

fn extract_decoded_attr_from_tag(tag_snippet: &str, attr_local: &[u8]) -> Option<String> {
    let mut reader = Reader::from_str(tag_snippet);
    reader.config_mut().check_end_names = false;
    loop {
        match reader.read_event().ok()? {
            Event::Start(e) | Event::Empty(e) => {
                for attr in e.attributes().flatten() {
                    if attr
                        .key
                        .local_name()
                        .as_ref()
                        .as_bytes()
                        .eq_ignore_ascii_case(attr_local)
                    {
                        return opf_attr_value(&attr);
                    }
                }
                return None;
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}

enum ManifestInsertion {
    BeforeClose(usize),
    SelfClosing { start: usize, end: usize },
}

fn find_manifest_insertion(xml: &str) -> Option<ManifestInsertion> {
    let mut reader = Reader::from_str(xml);
    let mut depth = 0usize;
    loop {
        let before = reader.buffer_position() as usize;
        match reader.read_event().ok()? {
            Event::Empty(e) if e.local_name().as_ref().as_bytes() == b"manifest" && depth == 0 => {
                let end_pos = reader.buffer_position() as usize;
                let open_rel = xml.get(before..end_pos)?.rfind('<')?;
                return Some(ManifestInsertion::SelfClosing {
                    start: before + open_rel,
                    end: end_pos,
                });
            }
            Event::Start(e) if e.local_name().as_ref().as_bytes() == b"manifest" => {
                depth += 1;
            }
            Event::End(e) if e.local_name().as_ref().as_bytes() == b"manifest" => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let end_pos = reader.buffer_position() as usize;
                    let close_pos = xml.get(..end_pos)?.rfind("</")?;
                    return Some(ManifestInsertion::BeforeClose(close_pos));
                }
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}

fn rewrite_outside_css_comments(css: &str, mut f: impl FnMut(&str) -> String) -> String {
    if !css.contains("/*") {
        return f(css);
    }
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut seg_start = 0usize;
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
            if let Some(end) = crate::css_cleanup::skip_quoted_string(css, i) {
                i = end;
            } else {
                i = len;
            }
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            out.push_str(&f(&css[seg_start..i]));
            if let Some(end) = crate::css_cleanup::skip_css_comment(css, i) {
                out.push_str(&css[i..end]);
                i = end;
                seg_start = end;
            } else {
                out.push_str(&css[i..]);
                seg_start = len;
                break;
            }
            continue;
        }
        i += 1;
    }
    if seg_start < len {
        out.push_str(&f(&css[seg_start..]));
    }
    out
}

fn href_attr_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)(?:^|\s)href\s*=\s*["']([^"']+)["']"#).unwrap())
}

fn id_attr_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)(?:^|\s)id\s*=\s*["']([^"']+)["']"#).unwrap())
}

fn upsert_tag_attr(item: &str, attr_name: &str, attr_literal: &str) -> String {
    let (open_tag, suffix) = match find_xml_tag_end(item, 1) {
        Some(end) if end < item.len() => (&item[..end], &item[end..]),
        _ => (item, ""),
    };

    let bytes = open_tag.as_bytes();
    let len = bytes.len();
    let mut i = 1usize;
    while i < len && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/' {
        i += 1;
    }
    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || bytes[i] == b'>' || bytes[i] == b'/' {
            break;
        }
        let name_start = i;
        while i < len && !bytes[i].is_ascii_whitespace() && !matches!(bytes[i], b'=' | b'>' | b'/')
        {
            i += 1;
        }
        let name_end = i;
        let is_target = open_tag[name_start..name_end].eq_ignore_ascii_case(attr_name);
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len {
            break;
        }
        let after_val = if bytes[i] == b'"' || bytes[i] == b'\'' {
            let q = bytes[i];
            let mut p = i + 1;
            while p < len && bytes[p] != q {
                p += 1;
            }
            if p >= len {
                return item.to_owned();
            }
            p + 1
        } else {
            let mut p = i;
            while p < len && !bytes[p].is_ascii_whitespace() && bytes[p] != b'>' {
                p += 1;
            }
            p
        };
        if is_target {
            let mut out = String::with_capacity(len + attr_literal.len() + suffix.len());
            out.push_str(&open_tag[..name_start]);
            out.push_str(attr_literal);
            out.push_str(&open_tag[after_val..]);
            out.push_str(suffix);
            return out;
        }
        i = after_val;
    }
    let trimmed_open = open_tag.trim_end();
    if let Some(prefix) = trimmed_open.strip_suffix("/>") {
        format!("{} {attr_literal}/>{suffix}", prefix.trim_end())
    } else if let Some(prefix) = trimmed_open.strip_suffix('>') {
        format!("{} {attr_literal}>{suffix}", prefix.trim_end())
    } else {
        item.to_owned()
    }
}

fn rewrite_uri(
    base: &str,
    uri: &str,
    map: &HashMap<String, String>,
    decode_entities: bool,
) -> String {
    let key_src = if decode_entities {
        std::borrow::Cow::Owned(crate::css_cleanup::decode_xml_entities_basic(uri))
    } else {
        std::borrow::Cow::Borrowed(uri)
    };
    let Some(key) = resolve(base, &key_src) else {
        return uri.into();
    };
    let Some(target) = map.get(&key) else {
        return uri.into();
    };
    let tail = uri.find(['?', '#']).map(|i| &uri[i..]).unwrap_or("");
    format!("{}{}", relative(base, target), tail)
}

fn rewrite_css_segment(base: &str, seg: &str, map: &HashMap<String, String>) -> String {
    let mut out = String::new();
    let mut last = 0usize;
    crate::pipeline::for_each_css_ref_span(seg, |start, end| {
        let orig = &seg[start..end];
        let rewritten = rewrite_uri(base, orig, map, false);
        if rewritten != orig {
            if out.is_empty() {
                out.reserve(seg.len());
            }
            out.push_str(&seg[last..start]);
            out.push_str(&rewritten);
            last = end;
        }
    });
    if last == 0 {
        return seg.to_owned();
    }
    out.push_str(&seg[last..]);
    out
}

fn for_each_tag_attr(tag: &str, f: impl FnMut(&str, usize, usize)) {
    crate::html_cleanup::for_each_tag_attr_spans(tag, false, f);
}

fn rewrite_srcset_value(base: &str, value: &str, map: &HashMap<String, String>) -> String {
    value
        .split(',')
        .map(|part| {
            let trimmed = part.trim();
            let mut it = trimmed.splitn(2, char::is_whitespace);
            let url = it.next().unwrap_or("");
            let desc = it.next().unwrap_or("");
            format!(
                "{}{}{}",
                rewrite_uri(base, url, map, true),
                if desc.is_empty() { "" } else { " " },
                desc
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn is_uri_attr_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("href")
        || name.eq_ignore_ascii_case("src")
        || name.eq_ignore_ascii_case("poster")
        || name.eq_ignore_ascii_case("xlink:href")
        || name.eq_ignore_ascii_case("data")
}

fn rewrite_tag_attrs(
    base: &str,
    tag: &str,
    map: &HashMap<String, String>,
    treat_style_as_css: bool,
) -> Option<String> {
    let mut out = String::new();
    let mut last = 0usize;
    for_each_tag_attr(tag, |name, val_start, val_end| {
        let orig = &tag[val_start..val_end];
        let rewritten = if is_uri_attr_name(name) {
            Some(rewrite_uri(base, orig, map, true))
        } else if name.eq_ignore_ascii_case("srcset") || name.eq_ignore_ascii_case("imagesrcset") {
            Some(rewrite_srcset_value(base, orig, map))
        } else if treat_style_as_css && name.eq_ignore_ascii_case("style") {
            Some(rewrite_outside_css_comments(orig, |seg| {
                rewrite_css_segment(base, seg, map)
            }))
        } else {
            None
        };
        if let Some(updated) = rewritten {
            if updated != orig {
                if out.is_empty() {
                    out.reserve(tag.len());
                }
                out.push_str(&tag[last..val_start]);
                out.push_str(&updated);
                last = val_end;
            }
        }
    });
    if last == 0 {
        None
    } else {
        out.push_str(&tag[last..]);
        Some(out)
    }
}

fn rewrite_markup(
    base: &str,
    text: &str,
    map: &HashMap<String, String>,
    treat_style_as_css: bool,
) -> String {
    if !text.contains('<') {
        return text.to_owned();
    }
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut last = 0usize;
    let mut i = 0usize;

    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if let Some(next) = crate::css_cleanup::skip_markup_ignored_or_pi(text, i) {
            i = next;
            continue;
        }
        let rest = &text[i..];
        if crate::html_cleanup::starts_with_tag_ci(rest, "script") {
            let Some(open_end) = crate::html_cleanup::find_tag_end(text, i + 7) else {
                break;
            };
            let open_tag = &text[i..=open_end];
            if let Some(updated_tag) = rewrite_tag_attrs(base, open_tag, map, treat_style_as_css) {
                out.push_str(&text[last..i]);
                out.push_str(&updated_tag);
                last = open_end + 1;
            }
            if open_tag.trim_end().ends_with("/>") {
                i = open_end + 1;
            } else if let Some(close_end) = crate::html_cleanup::find_closing_tag_ci(rest, "script")
            {
                i += close_end;
            } else {
                break;
            }
            continue;
        }
        if treat_style_as_css && crate::html_cleanup::starts_with_tag_ci(rest, "style") {
            let Some(open_end) = crate::html_cleanup::find_tag_end(text, i + 6) else {
                break;
            };
            let open_tag = &text[i..=open_end];
            if let Some(updated_tag) = rewrite_tag_attrs(base, open_tag, map, treat_style_as_css) {
                out.push_str(&text[last..i]);
                out.push_str(&updated_tag);
                last = open_end + 1;
            }
            if open_tag.trim_end().ends_with("/>") {
                i = open_end + 1;
                continue;
            }
            if let Some((close_rel, close_end_rel)) =
                crate::html_cleanup::find_closing_tag_bounds_ci(rest, "style")
            {
                let inner_start = open_end + 1;
                let inner_end = i + close_rel;
                if inner_start <= inner_end {
                    let inner_css = &text[inner_start..inner_end];
                    let rewritten_css = rewrite_outside_css_comments(inner_css, |seg| {
                        rewrite_css_segment(base, seg, map)
                    });
                    if rewritten_css != inner_css {
                        out.push_str(&text[last..inner_start]);
                        out.push_str(&rewritten_css);
                        last = inner_end;
                    }
                    i += close_end_rel;
                    continue;
                }
            }
            break;
        }
        if bytes.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic()) {
            if let Some(tag_end) = crate::html_cleanup::find_tag_end(text, i + 1) {
                let tag = &text[i..=tag_end];
                if let Some(updated_tag) = rewrite_tag_attrs(base, tag, map, treat_style_as_css) {
                    out.push_str(&text[last..i]);
                    out.push_str(&updated_tag);
                    last = tag_end + 1;
                }
                i = tag_end + 1;
                continue;
            } else {
                break;
            }
        }
        if matches!(bytes.get(i + 1), Some(b'/') | Some(b'!')) {
            if let Some(tag_end) = find_xml_tag_end(text, i + 2) {
                i = tag_end;
                continue;
            } else {
                break;
            }
        }
        i += 1;
    }

    if last == 0 {
        return text.to_owned();
    }
    out.push_str(&text[last..]);
    out
}

pub fn rewrite(base: &str, text: &str, map: &HashMap<String, String>) -> String {
    if map.is_empty() {
        return text.to_owned();
    }
    if crate::css_cleanup::is_css_file(base) {
        return rewrite_outside_css_comments(text, |seg| rewrite_css_segment(base, seg, map));
    }
    let treat_style_as_css =
        crate::html_cleanup::is_html_file(base) || base.to_ascii_lowercase().ends_with(".svg");
    rewrite_markup(base, text, map, treat_style_as_css)
}

fn collect_refs_in_tag(
    base: &str,
    tag: &str,
    treat_style_as_css: bool,
    found: &mut HashSet<String>,
) {
    for_each_tag_attr(tag, |name, val_start, val_end| {
        let val = &tag[val_start..val_end];
        if is_uri_attr_name(name) {
            let decoded = crate::css_cleanup::decode_xml_entities_basic(val);
            if let Some(path) = resolve(base, &decoded) {
                found.insert(path);
            }
        } else if name.eq_ignore_ascii_case("srcset") || name.eq_ignore_ascii_case("imagesrcset") {
            for item in val.split(',') {
                if let Some(url) = item.split_whitespace().next() {
                    let decoded = crate::css_cleanup::decode_xml_entities_basic(url);
                    if let Some(path) = resolve(base, &decoded) {
                        found.insert(path);
                    }
                }
            }
        } else if treat_style_as_css && name.eq_ignore_ascii_case("style") {
            let clean = crate::css_cleanup::strip_css_comments(val);
            crate::pipeline::for_each_css_ref_span(&clean, |start, end| {
                if let Some(path) = resolve(base, &clean[start..end]) {
                    found.insert(path);
                }
            });
        }
    });
}

fn collect_refs(base: &str, text: &str, css_comments_stripped: bool) -> HashSet<String> {
    let mut found = HashSet::new();
    if crate::css_cleanup::is_css_file(base) {
        let clean = if css_comments_stripped {
            std::borrow::Cow::Borrowed(text)
        } else {
            std::borrow::Cow::Owned(crate::css_cleanup::strip_css_comments(text))
        };
        crate::pipeline::for_each_css_ref_span(&clean, |start, end| {
            if let Some(path) = resolve(base, &clean[start..end]) {
                found.insert(path);
            }
        });
        return found;
    }

    let treat_style_as_css =
        crate::html_cleanup::is_html_file(base) || base.to_ascii_lowercase().ends_with(".svg");
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if let Some(next) = crate::css_cleanup::skip_markup_ignored_or_pi(text, i) {
            i = next;
            continue;
        }
        let rest = &text[i..];
        if crate::html_cleanup::starts_with_tag_ci(rest, "script") {
            let Some(open_end) = crate::html_cleanup::find_tag_end(text, i + 7) else {
                break;
            };
            let open_tag = &text[i..=open_end];
            collect_refs_in_tag(base, open_tag, treat_style_as_css, &mut found);
            if open_tag.trim_end().ends_with("/>") {
                i = open_end + 1;
            } else if let Some(close_end) = crate::html_cleanup::find_closing_tag_ci(rest, "script")
            {
                i += close_end;
            } else {
                break;
            }
            continue;
        }
        if treat_style_as_css && crate::html_cleanup::starts_with_tag_ci(rest, "style") {
            let Some(open_end) = crate::html_cleanup::find_tag_end(text, i + 6) else {
                break;
            };
            let open_tag = &text[i..=open_end];
            collect_refs_in_tag(base, open_tag, treat_style_as_css, &mut found);
            if open_tag.trim_end().ends_with("/>") {
                i = open_end + 1;
                continue;
            }
            if let Some((close_rel, close_end_rel)) =
                crate::html_cleanup::find_closing_tag_bounds_ci(rest, "style")
            {
                let inner_start = open_end + 1;
                let inner_end = i + close_rel;
                if inner_start <= inner_end {
                    let clean =
                        crate::css_cleanup::strip_css_comments(&text[inner_start..inner_end]);
                    crate::pipeline::for_each_css_ref_span(&clean, |start, end| {
                        if let Some(path) = resolve(base, &clean[start..end]) {
                            found.insert(path);
                        }
                    });
                    i += close_end_rel;
                    continue;
                }
            }
            break;
        }
        if bytes.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic()) {
            if let Some(tag_end) = crate::html_cleanup::find_tag_end(text, i + 1) {
                collect_refs_in_tag(base, &text[i..=tag_end], treat_style_as_css, &mut found);
                i = tag_end + 1;
                continue;
            } else {
                break;
            }
        }
        if matches!(bytes.get(i + 1), Some(b'/') | Some(b'!')) {
            if let Some(tag_end) = find_xml_tag_end(text, i + 2) {
                i = tag_end;
                continue;
            } else {
                break;
            }
        }
        i += 1;
    }

    found
}

struct ManifestEntry {
    path: String,
    id: Option<String>,
    properties: String,
}

fn manifest_items(opf: &str, text: &str) -> (Vec<ManifestEntry>, bool) {
    let mut reader = Reader::from_str(text);
    reader.config_mut().check_end_names = false;
    let mut out = Vec::new();
    let mut manifest_depth = 0usize;
    let mut parse_err = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) if e.local_name().as_ref().as_bytes() == b"manifest" => {
                manifest_depth += 1;
            }
            Ok(Event::End(e)) if e.local_name().as_ref().as_bytes() == b"manifest" => {
                manifest_depth = manifest_depth.saturating_sub(1);
            }
            Ok(Event::Start(e) | Event::Empty(e))
                if manifest_depth > 0 && e.local_name().as_ref().as_bytes() == b"item" =>
            {
                let mut href = None;
                let mut id = None;
                let mut properties = String::new();
                for attr in e.attributes().flatten() {
                    match attr.key.local_name().as_ref().as_bytes() {
                        b"href" => href = opf_attr_value(&attr),
                        b"id" => id = opf_attr_value(&attr),
                        b"properties" => {
                            properties = opf_attr_value(&attr).unwrap_or_default();
                        }
                        _ => {}
                    }
                }
                if let Some(h) = href {
                    if let Some(path) = resolve(opf, &h) {
                        out.push(ManifestEntry {
                            path,
                            id,
                            properties,
                        });
                    }
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => {
                parse_err = true;
                break;
            }
        }
    }
    (out, parse_err)
}

fn collect_guide_covers(opf: &str, text: &str) -> HashSet<String> {
    let comments = comment_ranges(text);
    let mut covers = HashSet::new();
    for (start, end) in find_opf_child_spans(text, &comments, b"guide", b"reference") {
        let tag = &text[start..end];
        let is_cover = extract_decoded_attr_from_tag(tag, b"type")
            .is_some_and(|t| t.eq_ignore_ascii_case("cover"));
        if is_cover {
            if let Some(h) =
                extract_decoded_attr_from_tag(tag, b"href").and_then(|v| resolve(opf, &v))
            {
                covers.insert(h);
            }
        }
    }
    covers
}

/// Returns number of duplicate and unused image resources removed.
/// Fail closed: skip deletion if a manifest is malformed or resources may be referenced by unknown text.
pub fn optimize(
    entries: &mut Vec<Entry>,
    format: OutputFormat,
    duplicates: bool,
    unused: bool,
) -> Result<(usize, usize)> {
    optimize_spooled(
        entries,
        format,
        duplicates,
        unused,
        &HashMap::new(),
        &CancelToken::new(),
    )
}

/// NF-01: duplicate detection hashes/compares spooled entries by streaming
/// their temp files in chunks instead of materializing them.
pub(crate) fn optimize_spooled(
    entries: &mut Vec<Entry>,
    format: OutputFormat,
    duplicates: bool,
    unused: bool,
    spool: &HashMap<String, tempfile::TempPath>,
    cancel: &CancelToken,
) -> Result<(usize, usize)> {
    let mut image_paths: Vec<String> = entries
        .iter()
        .filter(|(n, _, d)| !*d && format.matches_path(n))
        .map(|e| e.0.clone())
        .collect();
    image_paths.sort();

    let mut redirects = HashMap::<String, String>::new();
    if duplicates {
        let path_to_idx: HashMap<&str, usize> = entries
            .iter()
            .enumerate()
            .filter(|(_, (_, _, d))| !*d)
            .map(|(i, (n, _, _))| (n.as_str(), i))
            .collect();
        // Content key (length, hash) computed identically for in-RAM and
        // spooled entries; equality is verified chunk-wise when spooled.
        fn content_key(
            entries: &[Entry],
            spool: &HashMap<String, tempfile::TempPath>,
            idx: usize,
            cancel: &CancelToken,
        ) -> Result<(u64, u64)> {
            use std::io::Read;
            let (name, bytes, _) = &entries[idx];
            let mut hasher = DefaultHasher::new();
            let len = match spool.get(name) {
                Some(path) => {
                    let mut reader = std::fs::File::open(path)?;
                    let mut buf = [0u8; 64 * 1024];
                    let mut len = 0u64;
                    loop {
                        cancel.check()?;
                        match reader.read(&mut buf) {
                            Ok(0) => break,
                            Ok(n) => {
                                hasher.write(&buf[..n]);
                                len += n as u64;
                            }
                            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                            Err(e) => return Err(e.into()),
                        }
                    }
                    len
                }
                None => {
                    hasher.write(bytes);
                    bytes.len() as u64
                }
            };
            Ok((len, hasher.finish()))
        }
        fn content_equal(
            entries: &[Entry],
            spool: &HashMap<String, tempfile::TempPath>,
            a: usize,
            b: usize,
            cancel: &CancelToken,
        ) -> Result<bool> {
            use std::io::Read;
            // Only same-length, same-hash candidates reach equality, and
            // spooled images above the threshold are rare; a chunked compare
            // keeps the common path streaming.
            let (na, _, _) = &entries[a];
            let (nb, _, _) = &entries[b];
            if !spool.contains_key(na) && !spool.contains_key(nb) {
                return Ok(entries[a].1 == entries[b].1);
            }
            let mut ra: Box<dyn Read> = match spool.get(na) {
                Some(path) => Box::new(std::fs::File::open(path)?),
                None => Box::new(std::io::Cursor::new(entries[a].1.as_slice())),
            };
            let mut rb: Box<dyn Read> = match spool.get(nb) {
                Some(path) => Box::new(std::fs::File::open(path)?),
                None => Box::new(std::io::Cursor::new(entries[b].1.as_slice())),
            };
            fn read_chunk_full<R: Read>(r: &mut R, buf: &mut [u8]) -> std::io::Result<usize> {
                let mut total = 0;
                while total < buf.len() {
                    match r.read(&mut buf[total..]) {
                        Ok(0) => break,
                        Ok(n) => total += n,
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(e) => return Err(e),
                    }
                }
                Ok(total)
            }
            let mut ba = [0u8; 64 * 1024];
            let mut bb = [0u8; 64 * 1024];
            loop {
                cancel.check()?;
                let na_read = read_chunk_full(&mut ra, &mut ba)?;
                let nb_read = read_chunk_full(&mut rb, &mut bb)?;
                if na_read != nb_read || ba[..na_read] != bb[..nb_read] {
                    return Ok(false);
                }
                if na_read == 0 {
                    return Ok(true);
                }
            }
        }
        // NF2-12: bucket by length first (cheap: RAM len / spool metadata);
        // only length-colliding candidates are hashed. Unique-length images
        // (the common case) skip hashing entirely.
        let mut entry_lens: HashMap<usize, u64> = HashMap::new();
        let mut length_counts: HashMap<u64, usize> = HashMap::new();
        for path in &image_paths {
            if let Some(&idx) = path_to_idx.get(path.as_str()) {
                let len = {
                    let (name, bytes, _) = &entries[idx];
                    match spool.get(name) {
                        Some(path) => std::fs::metadata(path)
                            .map_err(|e| {
                                NuflowError::new(
                                    ErrorCode::Io,
                                    format!("Reading spooled image metadata for {name}: {e}"),
                                )
                            })?
                            .len(),
                        None => bytes.len() as u64,
                    }
                };
                entry_lens.insert(idx, len);
                *length_counts.entry(len).or_insert(0) += 1;
            }
        }
        let mut buckets: HashMap<(u64, u64), Vec<usize>> = HashMap::new();
        for path in &image_paths {
            cancel.check()?;
            let Some(&idx) = path_to_idx.get(path.as_str()) else {
                continue;
            };
            let len = entry_lens.get(&idx).copied().unwrap_or(0);
            if length_counts.get(&len).copied().unwrap_or(0) < 2 {
                continue;
            }
            let key = content_key(entries, spool, idx, cancel)?;
            let bucket = buckets.entry(key).or_default();
            let mut canonical = None;
            for &i in bucket.iter() {
                if content_equal(entries, spool, i, idx, cancel)? {
                    canonical = Some(i);
                    break;
                }
            }
            if let Some(canonical_idx) = canonical {
                redirects.insert(path.clone(), entries[canonical_idx].0.clone());
            } else {
                bucket.push(idx);
            }
        }
    }

    let mut uncertain = false;
    let opfs: Vec<_> = entries
        .iter()
        .filter(|(n, _, d)| !*d && is_opf_file(n))
        .filter_map(|(n, b, _)| match std::str::from_utf8(b) {
            Ok(xml) => Some((n.clone(), strip_comments(xml))),
            Err(_) => {
                uncertain = true;
                None
            }
        })
        .collect();
    if opfs.is_empty() && !uncertain {
        return Err(NuflowError::new(ErrorCode::MissingOpf, "Missing OPF manifest").into());
    }

    let mut declared = HashSet::new();
    let mut protected = HashSet::new();

    for (name, xml) in &opfs {
        let (items, manifest_err) = manifest_items(name, xml);
        if manifest_err {
            uncertain = true;
        }
        let mut id_to_path = HashMap::new();
        for item in &items {
            if let Some(ref item_id) = item.id {
                id_to_path.insert(item_id.clone(), item.path.clone());
            }
            if item
                .properties
                .split_whitespace()
                .any(|x| x == "cover-image" || x == "nav")
            {
                protected.insert(item.path.clone());
            }
            declared.insert(item.path.clone());
        }
        protected.extend(collect_guide_covers(name, xml));

        let comments = comment_ranges(xml);
        for (start, end) in find_opf_child_spans(xml, &comments, b"metadata", b"meta") {
            let tag = &xml[start..end];
            if !extract_decoded_attr_from_tag(tag, b"name")
                .is_some_and(|n| n.eq_ignore_ascii_case("cover"))
            {
                continue;
            }
            if let Some(cid) = extract_decoded_attr_from_tag(tag, b"content") {
                if let Some(path) = id_to_path.get(&cid) {
                    protected.insert(path.clone());
                } else {
                    // Unresolved legacy EPUB2 cover ID -> fail closed.
                    uncertain = true;
                }
            } else {
                uncertain = true;
            }
        }
    }

    // Unknown resource formats, inline/external scripts, or non-UTF-8 text files can contain
    // dynamic image references. Determine uncertainty before rewriting duplicate references.
    if crate::css_cleanup::has_dynamic_script(entries) {
        uncertain = true;
    } else {
        for (name, bytes, dir) in entries.iter() {
            if *dir {
                continue;
            }
            if is_text(name) && std::str::from_utf8(bytes).is_err() {
                uncertain = true;
                break;
            }
        }
    }

    let effective_redirects: HashMap<String, String> = if uncertain {
        HashMap::new()
    } else {
        redirects
            .into_iter()
            .filter(|(old, target)| {
                !protected.contains(old) && declared.contains(old) && declared.contains(target)
            })
            .collect()
    };

    // Rewrite only references with correctly resolved full paths; never basename-substitute.
    if !effective_redirects.is_empty() {
        for (name, bytes, dir) in entries.iter_mut() {
            if *dir || !is_text(name) {
                continue;
            }
            if let Ok(text) = std::str::from_utf8(bytes) {
                let rewritten = rewrite(name, text, &effective_redirects);
                if rewritten != text {
                    *bytes = rewritten.into_bytes();
                }
            }
        }
    }

    let mut referenced = HashSet::new();
    // NF-01: basename-mention index instead of concatenating every text
    // entry into one giant String. A basename counts as mentioned when it
    // (or its percent-encoded form) occurs in any single text entry, which
    // matches the former substring-over-concatenation check for any basename
    // that does not span an entry boundary (basenames contain no newline).
    let mut mentioned_basenames: HashSet<String> = HashSet::new();
    let candidate_basenames: Vec<(String, String)> = if unused {
        let mut seen = HashSet::new();
        image_paths
            .iter()
            .filter_map(|name| {
                let base = name.rsplit('/').next().unwrap_or(name);
                if seen.insert(base) {
                    let encoded = encode_uri(base);
                    Some((base.to_owned(), encoded))
                } else {
                    None
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    let basename_matchers: Option<Vec<(regex::RegexSet, Vec<usize>)>> =
        if unused && !candidate_basenames.is_empty() {
            const REGEX_SET_BATCH: usize = 256;
            let mut flat: Vec<(&str, usize)> = Vec::with_capacity(candidate_basenames.len());
            for (idx, (base, encoded)) in candidate_basenames.iter().enumerate() {
                flat.push((base.as_str(), idx));
                if encoded != base {
                    flat.push((encoded.as_str(), idx));
                }
            }
            let mut batches = Vec::new();
            for chunk in flat.chunks(REGEX_SET_BATCH) {
                let patterns: Vec<String> = chunk.iter().map(|(s, _)| regex::escape(s)).collect();
                let pat_to_cand: Vec<usize> = chunk.iter().map(|(_, idx)| *idx).collect();
                match regex::RegexSet::new(&patterns) {
                    Ok(set) => batches.push((set, pat_to_cand)),
                    Err(_) => {
                        batches.clear();
                        break;
                    }
                }
            }
            if batches.is_empty() {
                None
            } else {
                Some(batches)
            }
        } else {
            None
        };
    for (name, bytes, dir) in entries.iter() {
        if *dir || !is_text(name) || is_opf_file(name) {
            continue;
        }
        cancel.check()?;
        if let Ok(text) = std::str::from_utf8(bytes) {
            let is_css = crate::css_cleanup::is_css_file(name);
            let clean = if is_css {
                crate::css_cleanup::strip_css_comments(text)
            } else {
                strip_comments(text)
            };
            referenced.extend(collect_refs(name, &clean, is_css));
            if unused && mentioned_basenames.len() < candidate_basenames.len() {
                if let Some(ref batches) = basename_matchers {
                    for (set, pat_to_cand) in batches {
                        for pat_idx in set.matches(&clean) {
                            let base = &candidate_basenames[pat_to_cand[pat_idx]].0;
                            if !mentioned_basenames.contains(base.as_str()) {
                                mentioned_basenames.insert(base.clone());
                            }
                        }
                    }
                } else {
                    for (basename, encoded_basename) in &candidate_basenames {
                        if !mentioned_basenames.contains(basename.as_str())
                            && (clean.contains(basename.as_str())
                                || clean.contains(encoded_basename.as_str()))
                        {
                            mentioned_basenames.insert(basename.clone());
                        }
                    }
                }
            }
        } else {
            uncertain = true;
        }
    }

    let mut removed = HashSet::new();
    let mut dup_count = 0;
    for old in effective_redirects.keys() {
        removed.insert(old.clone());
        dup_count += 1;
    }

    let mut unused_count = 0;
    if unused && !uncertain {
        for name in &image_paths {
            let basename = name.rsplit('/').next().unwrap_or(name);
            if !removed.contains(name)
                && declared.contains(name)
                && !referenced.contains(name)
                && !protected.contains(name)
                && !name.to_ascii_lowercase().contains("cover")
                && !mentioned_basenames.contains(basename)
            {
                removed.insert(name.clone());
                unused_count += 1;
            }
        }
    }

    // Remove manifest entries by resolving each item's href against its OPF directory.
    remove_opf_items(entries, &removed)?;
    entries.retain(|(n, _, _)| !removed.contains(n));
    Ok((dup_count, unused_count))
}

/// Find the byte index immediately after the closing `>` of an XML tag starting at `start`,
/// respecting single- and double-quoted attribute values so `title="a > b"` does not truncate.
fn find_xml_tag_end(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = start;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) => {
                if b == q {
                    quote = None;
                }
            }
            None => match b {
                b'"' | b'\'' => quote = Some(b),
                b'>' => return Some(i + 1),
                _ => {}
            },
        }
        i += 1;
    }
    None
}

/// Remove `<item>` manifest entries from all `.opf` files whose resolved `href` is in `removed_paths`.
pub fn remove_opf_items(entries: &mut [Entry], removed_paths: &HashSet<String>) -> Result<()> {
    if removed_paths.is_empty() {
        return Ok(());
    }
    let href = href_attr_regex();
    for (name, bytes, dir) in entries.iter_mut() {
        if *dir || !is_opf_file(name) {
            continue;
        }
        let updated = {
            let text = std::str::from_utf8(bytes).map_err(|_| {
                NuflowError::new(
                    ErrorCode::UnsupportedEncoding,
                    format!("Invalid UTF-8 in OPF manifest {name}"),
                )
            })?;
            let comments = comment_ranges(text);
            let mut out = String::with_capacity(text.len());
            let mut last = 0usize;
            let mut changed = false;
            for (start, end) in find_opf_item_spans(text, &comments) {
                let item = &text[start..end];
                let drop = extract_decoded_attr_from_tag(item, b"href")
                    .or_else(|| href.captures(item).map(|h| h[1].to_owned()))
                    .and_then(|h| resolve(name, &h))
                    .is_some_and(|p| removed_paths.contains(&p));
                if drop {
                    out.push_str(&text[last..start]);
                    last = end;
                    changed = true;
                }
            }
            if changed {
                out.push_str(&text[last..]);
                Some(out)
            } else {
                None
            }
        };
        if let Some(out) = updated {
            *bytes = out.into_bytes();
        }
    }
    Ok(())
}

/// Reconcile converted image archive members with OPF manifest after image renames/removals.
/// Preserves existing item IDs (prioritizing cover/toc targets) and properties,
/// drops repeated href/id entries, removes missing image manifest items, and inserts missing image resources.
pub fn reconcile_manifest(entries: &mut [Entry], format: OutputFormat) -> Result<()> {
    let images: HashSet<String> = entries
        .iter()
        .filter(|(n, _, d)| !*d && format.matches_path(n))
        .map(|e| e.0.clone())
        .collect();
    let opfs: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| !e.2 && is_opf_file(&e.0))
        .map(|(i, _)| i)
        .collect();
    if opfs.is_empty() {
        return Err(NuflowError::new(ErrorCode::MissingOpf, "No OPF to reconcile").into());
    }

    let href = href_attr_regex();
    let id = id_attr_regex();
    let target_mime = format.mime_type();
    let media_attr = format!("media-type=\"{target_mime}\"");

    let mut claimed = HashSet::new();
    let container_primary_opf = entries
        .iter()
        .find(|(n, _, d)| !*d && n == "META-INF/container.xml")
        .and_then(|(_, bytes, _)| std::str::from_utf8(bytes).ok())
        .and_then(|xml| crate::pipeline::parse_container_rootfiles(xml).ok())
        .and_then(|paths| paths.into_iter().next())
        .and_then(|primary| opfs.iter().copied().find(|&idx| entries[idx].0 == primary));
    let first_opf = container_primary_opf.unwrap_or(opfs[0]);

    for index in opfs {
        let name = entries[index].0.clone();
        let xml = std::str::from_utf8(&entries[index].1)
            .map_err(|_| {
                NuflowError::new(
                    ErrorCode::UnsupportedEncoding,
                    format!("Invalid UTF-8 in OPF manifest {name}"),
                )
            })?
            .to_owned();
        let comments = comment_ranges(&xml);

        // Collect referenced cover/toc IDs so duplicate href cleanup never discards an active ID.
        let mut preferred_ids = HashSet::new();
        for (start, end) in find_opf_child_spans(&xml, &comments, b"metadata", b"meta") {
            let tag = &xml[start..end];
            if !extract_decoded_attr_from_tag(tag, b"name")
                .is_some_and(|n| n.eq_ignore_ascii_case("cover"))
            {
                continue;
            }
            if let Some(id_val) = extract_decoded_attr_from_tag(tag, b"content") {
                preferred_ids.insert(id_val);
            }
        }
        for (start, end) in find_opf_tag_spans(&xml, &comments, b"spine") {
            let tag = &xml[start..end];
            if let Some(toc_id) = extract_decoded_attr_from_tag(tag, b"toc") {
                preferred_ids.insert(toc_id);
            }
        }

        let item_spans = find_opf_item_spans(&xml, &comments);
        let mut canonical_item_pos: HashMap<String, (usize, bool)> = HashMap::new();
        let mut ids = HashSet::new();
        let mut reserved_image_ids = HashSet::new();
        for &(start, end) in &item_spans {
            let item = &xml[start..end];
            let item_id = extract_decoded_attr_from_tag(item, b"id")
                .or_else(|| id.captures(item).map(|c| c[1].to_owned()));
            let Some(path) = extract_decoded_attr_from_tag(item, b"href")
                .or_else(|| href.captures(item).map(|h| h[1].to_owned()))
                .and_then(|h| resolve(&name, &h))
            else {
                // Record unresolved/external manifest item IDs so generated IDs never collide.
                if let Some(key) = item_id {
                    ids.insert(key);
                }
                continue;
            };
            if !format.matches_path(&path) {
                // Seed IDs from non-image items first so any colliding image item is renamed.
                if let Some(key) = item_id {
                    ids.insert(key);
                }
                continue;
            }
            if !images.contains(&path) {
                continue;
            }
            if let Some(ref key) = item_id {
                reserved_image_ids.insert(key.clone());
            }
            let is_preferred = item_id
                .as_deref()
                .is_some_and(|key| preferred_ids.contains(key));
            canonical_item_pos
                .entry(path)
                .and_modify(|(existing_pos, existing_pref)| {
                    if is_preferred && !*existing_pref {
                        *existing_pos = start;
                        *existing_pref = true;
                    }
                })
                .or_insert((start, is_preferred));
        }

        let mut next_added_id = 0usize;
        let mut seen = HashSet::new();
        let mut out = String::with_capacity(xml.len());
        let mut last = 0usize;
        for &(start, end) in &item_spans {
            let item = &xml[start..end];
            let Some(path) = extract_decoded_attr_from_tag(item, b"href")
                .or_else(|| href.captures(item).map(|h| h[1].to_owned()))
                .and_then(|h| resolve(&name, &h))
            else {
                continue;
            };
            let item_id = extract_decoded_attr_from_tag(item, b"id")
                .or_else(|| id.captures(item).map(|c| c[1].to_owned()));
            if format.matches_path(&path) {
                if !images.contains(&path)
                    || canonical_item_pos.get(&path).map(|(pos, _)| *pos) != Some(start)
                    || !seen.insert(path.clone())
                {
                    out.push_str(&xml[last..start]);
                    last = end;
                    continue;
                }
                claimed.insert(path);
                let mut updated_item = item.to_owned();
                if item_id.as_ref().is_some_and(|key| !ids.insert(key.clone())) {
                    let new_id = loop {
                        let candidate = format!("img_added_{next_added_id}");
                        next_added_id += 1;
                        if !ids.contains(&candidate) && !reserved_image_ids.contains(&candidate) {
                            break candidate;
                        }
                    };
                    ids.insert(new_id.clone());
                    updated_item =
                        upsert_tag_attr(&updated_item, "id", &format!("id=\"{new_id}\""));
                }
                updated_item = upsert_tag_attr(&updated_item, "media-type", &media_attr);
                if updated_item != item {
                    out.push_str(&xml[last..start]);
                    out.push_str(&updated_item);
                    last = end;
                }
            }
        }
        out.push_str(&xml[last..]);
        let cleaned = out;

        let mut missing: Vec<_> = images.difference(&claimed).cloned().collect();
        missing.sort();

        // In multiple-rendition books only add missing images to the first package;
        // subsequent package files retain their own resource inventories.
        let mut additions = String::new();
        if !missing.is_empty() && index == first_opf {
            for path in &missing {
                let key = loop {
                    let candidate = format!("img_added_{next_added_id}");
                    next_added_id += 1;
                    if !ids.contains(&candidate) && !reserved_image_ids.contains(&candidate) {
                        break candidate;
                    }
                };
                ids.insert(key.clone());
                additions.push_str(&format!(
                    "<item id=\"{key}\" href=\"{}\" media-type=\"{target_mime}\"/>",
                    relative(&name, path)
                ));
                claimed.insert(path.clone());
            }
        }

        let updated = match find_manifest_insertion(&cleaned) {
            Some(ManifestInsertion::BeforeClose(pos)) => {
                let mut out = cleaned;
                out.insert_str(pos, &additions);
                out
            }
            Some(ManifestInsertion::SelfClosing { start, end }) => {
                if additions.is_empty() {
                    cleaned
                } else {
                    let tag = &cleaned[start..end];
                    let before_slash = tag
                        .strip_suffix('>')
                        .and_then(|s| s.trim_end().strip_suffix('/'))
                        .map(str::trim_end)
                        .unwrap_or(tag);
                    let qname_end = tag[1..]
                        .find(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>')
                        .map(|rel| 1 + rel)
                        .unwrap_or(tag.len());
                    let qname = &tag[1..qname_end];
                    let mut out =
                        String::with_capacity(cleaned.len() + additions.len() + qname.len() + 4);
                    out.push_str(&cleaned[..start]);
                    out.push_str(before_slash);
                    out.push('>');
                    out.push_str(&additions);
                    out.push_str("</");
                    out.push_str(qname);
                    out.push('>');
                    out.push_str(&cleaned[end..]);
                    out
                }
            }
            None => {
                return Err(NuflowError::new(
                    ErrorCode::ValidationFailed,
                    format!("Missing </manifest> in {name}"),
                )
                .into());
            }
        };
        entries[index].1 = updated.into_bytes();
    }
    Ok(())
}

/// Returns `true` for OS-generated junk entries inside an EPUB ZIP archive
/// (macOS `__MACOSX/` folders & metadata, AppleDouble `._*` files, `.DS_Store`,
/// and Windows `Thumbs.db` / `desktop.ini`), matched case-insensitively.
pub fn is_os_artifact(path: &str) -> bool {
    let trimmed = path.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return false;
    }
    let segments: Vec<&str> = trimmed
        .split(['/', '\\'])
        .filter(|s| !s.is_empty())
        .collect();
    if segments
        .iter()
        .any(|seg| seg.eq_ignore_ascii_case("__macosx"))
    {
        return true;
    }
    let Some(base) = segments.last() else {
        return false;
    };
    base.eq_ignore_ascii_case(".ds_store")
        || base.eq_ignore_ascii_case("thumbs.db")
        || base.eq_ignore_ascii_case("desktop.ini")
        || (base.starts_with("._") && base.len() > 2)
}

/// Remove OS-generated junk archive entries and any stray OPF manifest items pointing to them.
/// Returns the number of removed archive entries.
pub fn remove_os_artifacts(entries: &mut Vec<Entry>) -> Result<usize> {
    let removed: HashSet<String> = entries
        .iter()
        .filter(|(name, _, _)| is_os_artifact(name))
        .map(|(name, _, _)| name.clone())
        .collect();
    if removed.is_empty() {
        return Ok(0);
    }
    entries.retain(|(name, _, _)| !removed.contains(name));
    remove_opf_items(entries, &removed)?;
    Ok(removed.len())
}
