use crate::types::Settings;
use regex::Regex;
use std::{collections::BTreeMap, sync::OnceLock};

pub fn is_html_file(name: &str) -> bool {
    matches!(
        name.rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "xhtml" | "html" | "htm"
    )
}

/// Standard cleanup: remove `alt` attributes from `<img>` elements in HTML/XHTML files
/// while preserving `src`, `style`, `class`, `id`, and all other attributes verbatim.
/// Returns `(updated_html, removed_alt_count)`.
pub fn strip_img_alt(source: &str) -> (String, usize) {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut last_copy = 0usize;
    let mut i = 0usize;
    let mut removed_count = 0usize;

    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }

        // Skip HTML comments verbatim
        if source[i..].starts_with("<!--") {
            if let Some(end) = source[i + 4..].find("-->") {
                i = i + 4 + end + 3;
            } else {
                break;
            }
            continue;
        }

        // Skip CDATA sections verbatim
        if source[i..].starts_with("<![CDATA[") {
            if let Some(end) = source[i + 9..].find("]]>") {
                i = i + 9 + end + 3;
            } else {
                break;
            }
            continue;
        }

        // Skip <script> and <style> blocks verbatim
        if starts_with_tag_ci(&source[i..], "script") {
            if let Some(end) = find_closing_tag_ci(&source[i..], "script") {
                i += end;
                continue;
            }
        } else if starts_with_tag_ci(&source[i..], "style") {
            if let Some(end) = find_closing_tag_ci(&source[i..], "style") {
                i += end;
                continue;
            }
        }

        // Match `<img` followed by ASCII whitespace, `/`, or `>`
        if starts_with_tag_ci(&source[i..], "img") {
            let tag_start = i;
            if let Some(tag_end) = find_tag_end(source, tag_start + 4) {
                let inner = &source[tag_start + 4..tag_end];
                if let Some((cleaned_inner, tag_removed)) = strip_alt_from_img_inner(inner) {
                    out.push_str(&source[last_copy..tag_start + 4]);
                    out.push_str(&cleaned_inner);
                    out.push('>');
                    last_copy = tag_end + 1;
                    removed_count += tag_removed;
                }
                i = tag_end + 1;
                continue;
            }
        }

        i += 1;
    }

    if last_copy == 0 {
        return (source.to_owned(), 0);
    }
    out.push_str(&source[last_copy..]);
    (out, removed_count)
}

fn starts_with_tag_ci(slice: &str, tag: &str) -> bool {
    let b = slice.as_bytes();
    let t = tag.as_bytes();
    if b.len() <= 1 + t.len() || b[0] != b'<' {
        return false;
    }
    if !b[1..1 + t.len()].eq_ignore_ascii_case(t) {
        return false;
    }
    let next = b[1 + t.len()];
    next.is_ascii_whitespace() || next == b'/' || next == b'>'
}

fn find_closing_tag_ci(slice: &str, tag: &str) -> Option<usize> {
    let bytes = slice.as_bytes();
    let t = tag.as_bytes();
    let mut j = 1 + t.len();
    while j + 2 + t.len() <= bytes.len() {
        if bytes[j] == b'<'
            && bytes[j + 1] == b'/'
            && bytes[j + 2..j + 2 + t.len()].eq_ignore_ascii_case(t)
        {
            let mut k = j + 2 + t.len();
            while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                k += 1;
            }
            if k < bytes.len() && bytes[k] == b'>' {
                return Some(k + 1);
            }
        }
        j += 1;
    }
    None
}

fn find_tag_end(source: &str, mut pos: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut quote: Option<u8> = None;
    while pos < bytes.len() {
        let ch = bytes[pos];
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => {}
            None if ch == b'"' || ch == b'\'' => quote = Some(ch),
            None if ch == b'>' => return Some(pos),
            None => {}
        }
        pos += 1;
    }
    None
}

fn strip_alt_from_img_inner(inner: &str) -> Option<(String, usize)> {
    let bytes = inner.as_bytes();
    let len = bytes.len();
    let mut pos = 0usize;
    let mut attrs: Vec<(&str, &str, &str)> = Vec::new();
    let mut trailing = "";

    while pos < len {
        let ws_start = pos;
        while pos < len && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let ws = &inner[ws_start..pos];
        if pos >= len {
            trailing = ws;
            break;
        }
        if bytes[pos] == b'/' {
            trailing = &inner[ws_start..];
            break;
        }

        let name_start = pos;
        while pos < len
            && !bytes[pos].is_ascii_whitespace()
            && bytes[pos] != b'='
            && bytes[pos] != b'/'
        {
            pos += 1;
        }
        let name = &inner[name_start..pos];
        let after_name = pos;

        while pos < len && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos < len && bytes[pos] == b'=' {
            pos += 1;
            while pos < len && bytes[pos].is_ascii_whitespace() {
                pos += 1;
            }
            if pos < len {
                let q = bytes[pos];
                if q == b'"' || q == b'\'' {
                    pos += 1;
                    while pos < len && bytes[pos] != q {
                        pos += 1;
                    }
                    if pos < len {
                        pos += 1;
                    }
                } else {
                    while pos < len && !bytes[pos].is_ascii_whitespace() {
                        pos += 1;
                    }
                }
            }
        } else {
            pos = after_name;
        }

        let full_attr = &inner[name_start..pos];
        attrs.push((ws, name, full_attr));
    }

    let alt_count = attrs
        .iter()
        .filter(|(_, name, _)| name.eq_ignore_ascii_case("alt"))
        .count();
    if alt_count == 0 {
        return None;
    }

    let kept: Vec<(&str, &str)> = attrs
        .into_iter()
        .filter(|(_, name, _)| !name.eq_ignore_ascii_case("alt"))
        .map(|(ws, _, full)| (ws, full))
        .collect();

    let mut rebuilt = String::with_capacity(inner.len());
    for (ws, full) in &kept {
        if ws.is_empty() {
            rebuilt.push(' ');
        } else {
            rebuilt.push_str(ws);
        }
        rebuilt.push_str(full);
    }

    if !kept.is_empty() || !trailing.trim().is_empty() {
        rebuilt.push_str(trailing);
    }

    Some((rebuilt, alt_count))
}

fn token_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)<[^>]*>|[^<]+").unwrap())
}

fn entity_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"&(nbsp|amp|lt|gt|quot|apos)([^A-Za-z0-9;]|$)").unwrap())
}

fn spaced_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[ \t]{2,}").unwrap())
}

fn has_tag_boundary(low: &str, prefix: &str) -> bool {
    let Some(rest) = low.strip_prefix(prefix) else {
        return false;
    };
    rest.as_bytes()
        .first()
        .is_some_and(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/')
}

fn is_protected_open(part: &str, low: &str) -> bool {
    if part.trim_end().ends_with("/>") {
        return false;
    }
    ["<pre", "<code", "<script", "<style"]
        .iter()
        .any(|p| has_tag_boundary(low, p))
}

fn is_protected_close(low: &str) -> bool {
    ["</pre", "</code", "</script", "</style"]
        .iter()
        .any(|p| has_tag_boundary(low, p))
}

/// Experimental text-node cleanup: operates on text nodes only, preserving tags,
/// attributes, and nested `<pre>`, `<code>`, `<script>`, `<style>` blocks.
pub fn transform_html(source: &str, settings: Settings) -> (String, BTreeMap<String, usize>) {
    let token = token_regex();
    let entity = entity_regex();
    let spaced = spaced_regex();
    let mut result = String::with_capacity(source.len());
    let mut pos = 0;
    let mut protected_depth = 0usize;
    let mut counts = BTreeMap::new();

    for m in token.find_iter(source) {
        result.push_str(&source[pos..m.start()]);
        let part = m.as_str();
        if part.starts_with('<') {
            let low = part.to_ascii_lowercase();
            if is_protected_close(&low) {
                protected_depth = protected_depth.saturating_sub(1);
            }
            result.push_str(part);
            if is_protected_open(part, &low) {
                protected_depth += 1;
            }
        } else if protected_depth > 0 {
            result.push_str(part);
        } else {
            let mut text = part.to_owned();
            if settings.repair {
                let n = entity.find_iter(&text).count();
                if n > 0 {
                    *counts
                        .entry("HTML: missing entity semicolon".to_string())
                        .or_insert(0) += n;
                    text = entity.replace_all(&text, "&$1;$2").into_owned();
                }
            }
            if settings.clean {
                if settings.categories[0] {
                    for (ch, label) in [
                        ('\u{200B}', "U+200B zero-width space"),
                        ('\u{200C}', "U+200C zero-width non-joiner"),
                        ('\u{200D}', "U+200D zero-width joiner"),
                        ('\u{2060}', "U+2060 word joiner"),
                        ('\u{FEFF}', "U+FEFF BOM"),
                    ] {
                        let n = text.matches(ch).count();
                        if n > 0 {
                            *counts.entry(label.to_string()).or_insert(0) += n;
                            text = text.replace(ch, "");
                        }
                    }
                }
                if settings.categories[1] {
                    let ch = '\u{00AD}';
                    let n = text.matches(ch).count();
                    if n > 0 {
                        *counts.entry("U+00AD soft hyphen".to_string()).or_insert(0) += n;
                        text = text.replace(ch, "");
                    }
                }
                if settings.categories[2] {
                    for (from, to) in [
                        ("ﬁ", "fi"),
                        ("ﬂ", "fl"),
                        ("ﬀ", "ff"),
                        ("ﬃ", "ffi"),
                        ("ﬄ", "ffl"),
                        ("ﬅ", "st"),
                        ("ﬆ", "st"),
                    ] {
                        let n = text.matches(from).count();
                        if n > 0 {
                            *counts.entry(format!("Ligature {from} → {to}")).or_insert(0) += n;
                            text = text.replace(from, to);
                        }
                    }
                }
                if settings.categories[3] {
                    let n = spaced.find_iter(&text).count();
                    if n > 0 {
                        *counts
                            .entry("Repeated spaces/tabs".to_string())
                            .or_insert(0) += n;
                        text = spaced.replace_all(&text, " ").into_owned();
                    }
                }
                if settings.categories[4] {
                    let ch = '\u{00A0}';
                    let n = text.matches(ch).count();
                    if n > 0 {
                        *counts
                            .entry("U+00A0 non-breaking space".to_string())
                            .or_insert(0) += n;
                        text = text.replace(ch, " ");
                    }
                }
            }
            result.push_str(&text);
        }
        pos = m.end();
    }
    result.push_str(&source[pos..]);
    (result, counts)
}
