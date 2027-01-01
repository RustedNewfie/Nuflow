use crate::types::Settings;
use std::collections::BTreeMap;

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

/// Remove every `alt` attribute from `<img>` elements (opt-in, NF-04).
/// Returns `(updated_html, removed_alt_count)`.
pub fn strip_img_alt(source: &str) -> (String, usize) {
    clean_img_alt(source, true)
}

/// Default alt cleanup (NF-04): preserve meaningful alt text for accessibility;
/// remove only empty or filename-like alt values. With `strip_all`, remove all.
/// Returns `(updated_html, removed_alt_count)`.
pub fn clean_img_alt(source: &str, strip_all: bool) -> (String, usize) {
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

        // Skip HTML comments, CDATA sections, and processing instructions verbatim
        if let Some(next) = crate::css_cleanup::skip_markup_ignored_or_pi(source, i) {
            i = next;
            continue;
        }

        // Skip <script> and <style> blocks verbatim (respecting self-closing tags)
        if let Some(tag) = ["script", "style"]
            .into_iter()
            .find(|t| starts_with_tag_ci(&source[i..], t))
        {
            if let Some(tag_end) = find_tag_end(source, i + 1 + tag.len()) {
                if source[i..=tag_end].trim_end().ends_with("/>") {
                    i = tag_end + 1;
                } else if let Some(end) = find_closing_tag_ci(&source[i..], tag) {
                    i += end;
                } else {
                    break;
                }
                continue;
            }
            break;
        }

        // Match `<img` followed by ASCII whitespace, `/`, or `>`
        if starts_with_tag_ci(&source[i..], "img") {
            let tag_start = i;
            if let Some(tag_end) = find_tag_end(source, tag_start + 4) {
                let inner = &source[tag_start + 4..tag_end];
                if let Some((cleaned_inner, tag_removed)) =
                    strip_alt_from_img_inner(inner, strip_all)
                {
                    out.push_str(&source[last_copy..tag_start + 4]);
                    out.push_str(&cleaned_inner);
                    out.push('>');
                    last_copy = tag_end + 1;
                    removed_count += tag_removed;
                }
                i = tag_end + 1;
                continue;
            } else {
                break;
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

pub(crate) fn starts_with_tag_ci(slice: &str, tag: &str) -> bool {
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

pub(crate) fn starts_with_closing_tag_ci(slice: &str, tag: &str) -> bool {
    let b = slice.as_bytes();
    let t = tag.as_bytes();
    if b.len() <= 2 + t.len() || b[0] != b'<' || b[1] != b'/' {
        return false;
    }
    if !b[2..2 + t.len()].eq_ignore_ascii_case(t) {
        return false;
    }
    let next = b[2 + t.len()];
    next.is_ascii_whitespace() || next == b'/' || next == b'>'
}

/// Find the closing tag for a raw-text element (`<script>`/`<style>`),
/// ignoring apparent closing tags inside quoted strings (e.g.
/// `var s = "</script>";`) and comments, so such blocks are preserved
/// verbatim instead of being cut at the first `</script>` inside a string.
pub(crate) fn find_closing_tag_bounds_ci(slice: &str, tag: &str) -> Option<(usize, usize)> {
    fn scan(slice: &str, tag: &str, respect_quotes: bool) -> (Option<(usize, usize)>, bool) {
        let bytes = slice.as_bytes();
        let t = tag.as_bytes();
        let is_script = t.eq_ignore_ascii_case(b"script");
        let mut j = 1 + t.len();
        let mut quote: Option<u8> = None;
        while j < bytes.len() {
            let b = bytes[j];
            if let Some(q) = quote {
                if b == b'\\' {
                    j += 1;
                    if j < bytes.len() && bytes[j] != b'\n' {
                        j += 1;
                    }
                    continue;
                }
                // Single/double-quoted JS/CSS strings cannot span lines; an
                // unterminated quote (e.g. an apostrophe in text) ends here.
                if b == q || (b == b'\n' && q != b'`') {
                    quote = None;
                }
                j += 1;
                continue;
            }
            match b {
                b'"' | b'\'' if respect_quotes => {
                    quote = Some(b);
                    j += 1;
                }
                b'`' if respect_quotes && is_script => {
                    quote = Some(b);
                    j += 1;
                }
                b'/' if bytes.get(j + 1) == Some(&b'*') => {
                    // Block comment (JS and CSS): skip to `*/`.
                    j += 2;
                    while j + 1 < bytes.len() && !(bytes[j] == b'*' && bytes[j + 1] == b'/') {
                        j += 1;
                    }
                    j = (j + 2).min(bytes.len());
                }
                b'/' if is_script && bytes.get(j + 1) == Some(&b'/') => {
                    // JS line comment: skip to end of line.
                    while j < bytes.len() && bytes[j] != b'\n' {
                        j += 1;
                    }
                }
                b'<' if j + 2 + t.len() <= bytes.len()
                    && bytes[j + 1] == b'/'
                    && bytes[j + 2..j + 2 + t.len()].eq_ignore_ascii_case(t) =>
                {
                    let mut k = j + 2 + t.len();
                    while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                        k += 1;
                    }
                    if k < bytes.len() && bytes[k] == b'>' {
                        return (Some((j, k + 1)), quote.is_some());
                    }
                    j += 1;
                }
                _ => j += 1,
            }
        }
        (None, quote.is_some())
    }

    let (found, ended_in_quote) = scan(slice, tag, true);
    if found.is_some() || !ended_in_quote {
        return found;
    }
    // Unclosed quote (e.g. stray backtick in <script>): retry ignoring quotes so
    // the rest of the document is not swallowed.
    scan(slice, tag, false).0
}

pub(crate) fn find_closing_tag_ci(slice: &str, tag: &str) -> Option<usize> {
    find_closing_tag_bounds_ci(slice, tag).map(|(_, end)| end)
}

pub(crate) fn find_tag_end(source: &str, mut pos: usize) -> Option<usize> {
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

pub(crate) fn for_each_tag_attr_spans(
    tag: &str,
    stop_at_pi: bool,
    mut f: impl FnMut(&str, usize, usize),
) {
    let bytes = tag.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    if bytes.first() == Some(&b'<') {
        i = if stop_at_pi && bytes.get(1) == Some(&b'?') {
            2
        } else {
            1
        };
        while i < len
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'>' | b'/')
            && (!stop_at_pi || bytes[i] != b'?')
        {
            i += 1;
        }
    }
    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || matches!(bytes[i], b'>' | b'/') || (stop_at_pi && bytes[i] == b'?') {
            break;
        }
        let name_start = i;
        while i < len
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'=' | b'>' | b'/')
            && (!stop_at_pi || bytes[i] != b'?')
        {
            i += 1;
        }
        let name_end = i;
        if name_end == name_start {
            i += 1;
            continue;
        }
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
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let q = bytes[i];
            let val_start = i + 1;
            let mut p = val_start;
            while p < len && bytes[p] != q {
                p += 1;
            }
            if p >= len {
                break;
            }
            f(&tag[name_start..name_end], val_start, p);
            i = p + 1;
        } else {
            let val_start = i;
            let mut p = val_start;
            while p < len {
                let b = bytes[p];
                if b.is_ascii_whitespace()
                    || b == b'>'
                    || (stop_at_pi && b == b'?')
                    || (b == b'/' && tag[p + 1..].trim_start() == ">")
                {
                    break;
                }
                p += 1;
            }
            f(&tag[name_start..name_end], val_start, p);
            i = p;
        }
    }
}

fn attr_value(full: &str) -> Option<&str> {
    let (_, value) = full.split_once('=')?;
    let value = value.trim();
    Some(
        value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
            .unwrap_or(value),
    )
}

pub(crate) fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn decode_html_attr_value(raw: &str) -> String {
    let decoded = crate::css_cleanup::decode_xml_entities_basic(raw);
    if decoded.contains("&nbsp;") {
        decoded.replace("&nbsp;", "\u{00A0}")
    } else {
        decoded
    }
}

/// Empty or filename-like alt carries no accessibility information.
fn is_meaningless_alt(alt: &str, src: Option<&str>) -> bool {
    let alt_decoded = decode_html_attr_value(alt);
    let alt = alt_decoded.trim();
    if alt.is_empty() {
        return true;
    }
    let lower = alt.to_ascii_lowercase();
    if !alt.chars().any(char::is_whitespace)
        && [
            ".jpg", ".jpeg", ".png", ".gif", ".webp", ".bmp", ".tif", ".tiff", ".svg",
        ]
        .iter()
        .any(|ext| lower.ends_with(ext))
    {
        return true;
    }
    if let Some(src) = src {
        let src_decoded = decode_html_attr_value(src);
        let base = src_decoded
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(&src_decoded);
        let stem = base.rsplit_once('.').map(|(s, _)| s).unwrap_or(base);
        let decoded_base = crate::resources::decode_percent_lossy(base);
        let decoded_stem = crate::resources::decode_percent_lossy(stem);
        if alt.eq_ignore_ascii_case(base)
            || alt.eq_ignore_ascii_case(stem)
            || alt.eq_ignore_ascii_case(&decoded_base)
            || alt.eq_ignore_ascii_case(&decoded_stem)
        {
            return true;
        }
    }
    false
}

fn strip_alt_from_img_inner(inner: &str, strip_all: bool) -> Option<(String, usize)> {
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
            let eq_end = pos + 1;
            pos = eq_end;
            while pos < len && bytes[pos].is_ascii_whitespace() {
                pos += 1;
            }
            let had_ws_after_eq = pos > eq_end;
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
                    let val_start = pos;
                    while pos < len
                        && !bytes[pos].is_ascii_whitespace()
                        && !(bytes[pos] == b'/' && inner[pos + 1..].trim_start().is_empty())
                    {
                        pos += 1;
                    }
                    if had_ws_after_eq && inner[val_start..pos].contains('=') {
                        pos = eq_end;
                    }
                }
            }
        } else {
            pos = after_name;
        }

        let full_attr = &inner[name_start..pos];
        attrs.push((ws, name, full_attr));
    }

    let src = attrs
        .iter()
        .find(|(_, name, _)| name.eq_ignore_ascii_case("src"))
        .and_then(|(_, _, full)| attr_value(full));
    let remove_alt = |name: &str, full: &str| {
        name.eq_ignore_ascii_case("alt")
            && (strip_all || is_meaningless_alt(attr_value(full).unwrap_or(""), src))
    };
    let alt_count = attrs
        .iter()
        .filter(|(_, name, full)| remove_alt(name, full))
        .count();
    if alt_count == 0 {
        return None;
    }

    let kept: Vec<(&str, &str)> = attrs
        .into_iter()
        .filter(|(_, name, full)| !remove_alt(name, full))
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

fn repair_missing_entities(input: &str) -> (std::borrow::Cow<'_, str>, usize) {
    if !input.contains('&') {
        return (std::borrow::Cow::Borrowed(input), 0);
    }
    const NAMES: &[&str] = &["nbsp", "amp", "lt", "gt", "quot", "apos"];
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;
    let mut count = 0usize;

    while i < len {
        // Leave http:// and https:// URL query parameters (e.g. ?a=1&lt=2) untouched.
        if (bytes[i] == b'h' || bytes[i] == b'H')
            && (bytes[i..]
                .get(..7)
                .is_some_and(|s| s.eq_ignore_ascii_case(b"http://"))
                || bytes[i..]
                    .get(..8)
                    .is_some_and(|s| s.eq_ignore_ascii_case(b"https://")))
        {
            let start = i;
            while i < len
                && !bytes[i].is_ascii_whitespace()
                && !matches!(bytes[i], b'<' | b'>' | b'"' | b'\'')
            {
                i += 1;
            }
            out.push_str(&input[start..i]);
            continue;
        }
        if bytes[i] == b'&' {
            let mut matched = None;
            for &name in NAMES {
                let end = i + 1 + name.len();
                if end <= len && bytes[i + 1..end].eq_ignore_ascii_case(name.as_bytes()) {
                    let next = bytes.get(end).copied();
                    let needs_semi = match next {
                        None => true,
                        Some(b) => !b.is_ascii_alphanumeric() && b != b'_' && b != b';',
                    };
                    if needs_semi {
                        matched = Some((name, end));
                    }
                    break;
                }
            }
            if let Some((name, end)) = matched {
                out.push('&');
                out.push_str(name);
                out.push(';');
                count += 1;
                // Advance only past the entity name so consecutive `&amp&amp` both repair.
                i = end;
                continue;
            }
        }
        if bytes[i] < 0x80 {
            out.push(bytes[i] as char);
            i += 1;
        } else {
            let Some(ch) = input[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    if count == 0 {
        (std::borrow::Cow::Borrowed(input), 0)
    } else {
        (std::borrow::Cow::Owned(out), count)
    }
}

fn transform_text_node(
    part: &str,
    settings: Settings,
    counts: &mut BTreeMap<String, usize>,
) -> String {
    let repaired = if settings.repair {
        let (rep, n) = repair_missing_entities(part);
        if n > 0 {
            *counts
                .entry("HTML: missing entity semicolon".to_string())
                .or_insert(0) += n;
        }
        rep
    } else {
        std::borrow::Cow::Borrowed(part)
    };
    if !settings.clean {
        return repaired.into_owned();
    }

    let cats = settings.categories;
    if !cats.invisible
        && !cats.soft_hyphen
        && !cats.ligatures
        && !cats.repeated_spaces
        && !cats.nbsp
    {
        return repaired.into_owned();
    }

    let src = repaired.as_ref();
    let mut out: Option<String> = None;
    let mut hspace_count = 0usize;
    let mut hspace_start = 0usize;
    let mut first_hspace = ' ';

    let flush_hspace = |out: &mut String,
                        hspace_count: &mut usize,
                        first_hspace: char,
                        counts: &mut BTreeMap<String, usize>| {
        if *hspace_count >= 2 {
            *counts
                .entry("Repeated spaces/tabs".to_string())
                .or_insert(0) += 1;
            out.push(' ');
        } else if *hspace_count == 1 {
            out.push(first_hspace);
        }
        *hspace_count = 0;
    };

    for (idx, ch) in src.char_indices() {
        if cats.invisible {
            let label = match ch {
                '\u{200B}' => Some("U+200B zero-width space"),
                '\u{200C}' => Some("U+200C zero-width non-joiner"),
                '\u{200D}' => Some("U+200D zero-width joiner"),
                '\u{2060}' => Some("U+2060 word joiner"),
                '\u{FEFF}' => Some("U+FEFF BOM"),
                _ => None,
            };
            if let Some(label) = label {
                *counts.entry(label.to_string()).or_insert(0) += 1;
                if out.is_none() {
                    let prefix_end = if hspace_count > 0 { hspace_start } else { idx };
                    let mut buf = String::with_capacity(src.len());
                    buf.push_str(&src[..prefix_end]);
                    out = Some(buf);
                }
                continue;
            }
        }
        if cats.soft_hyphen && ch == '\u{00AD}' {
            *counts.entry("U+00AD soft hyphen".to_string()).or_insert(0) += 1;
            if out.is_none() {
                let prefix_end = if hspace_count > 0 { hspace_start } else { idx };
                let mut buf = String::with_capacity(src.len());
                buf.push_str(&src[..prefix_end]);
                out = Some(buf);
            }
            continue;
        }
        if cats.repeated_spaces && (ch == ' ' || ch == '\t') {
            if hspace_count == 0 {
                hspace_start = idx;
                first_hspace = ch;
                hspace_count = 1;
            } else {
                hspace_count += 1;
                if out.is_none() {
                    let mut buf = String::with_capacity(src.len());
                    buf.push_str(&src[..hspace_start]);
                    out = Some(buf);
                }
            }
            continue;
        }

        let ligature = if cats.ligatures {
            match ch {
                'ﬁ' => Some(("Ligature ﬁ → fi", "fi")),
                'ﬂ' => Some(("Ligature ﬂ → fl", "fl")),
                'ﬀ' => Some(("Ligature ﬀ → ff", "ff")),
                'ﬃ' => Some(("Ligature ﬃ → ffi", "ffi")),
                'ﬄ' => Some(("Ligature ﬄ → ffl", "ffl")),
                'ﬅ' => Some(("Ligature ﬅ → st", "st")),
                'ﬆ' => Some(("Ligature ﬆ → st", "st")),
                _ => None,
            }
        } else {
            None
        };
        if let Some((label, replacement)) = ligature {
            *counts.entry(label.to_string()).or_insert(0) += 1;
            let buf = out.get_or_insert_with(|| {
                let prefix_end = if hspace_count > 0 { hspace_start } else { idx };
                let mut b = String::with_capacity(src.len());
                b.push_str(&src[..prefix_end]);
                b
            });
            flush_hspace(buf, &mut hspace_count, first_hspace, counts);
            buf.push_str(replacement);
            continue;
        }

        if cats.nbsp && ch == '\u{00A0}' {
            *counts
                .entry("U+00A0 non-breaking space".to_string())
                .or_insert(0) += 1;
            let buf = out.get_or_insert_with(|| {
                let prefix_end = if hspace_count > 0 { hspace_start } else { idx };
                let mut b = String::with_capacity(src.len());
                b.push_str(&src[..prefix_end]);
                b
            });
            flush_hspace(buf, &mut hspace_count, first_hspace, counts);
            buf.push(' ');
            continue;
        }

        if let Some(buf) = out.as_mut() {
            flush_hspace(buf, &mut hspace_count, first_hspace, counts);
            buf.push(ch);
        } else {
            hspace_count = 0;
        }
    }

    if let Some(mut buf) = out {
        flush_hspace(&mut buf, &mut hspace_count, first_hspace, counts);
        buf
    } else {
        repaired.into_owned()
    }
}

/// Experimental text-node cleanup: operates on text nodes only, preserving tags,
/// attributes, HTML comments, CDATA sections, `<script>`/`<style>` raw blocks,
/// and nested `<pre>`/`<code>` elements.
pub fn transform_html(source: &str, settings: Settings) -> (String, BTreeMap<String, usize>) {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut result = String::with_capacity(len);
    let mut counts = BTreeMap::new();
    let mut i = 0usize;
    let mut text_start = 0usize;
    let mut protected_stack: Vec<u8> = Vec::new();

    let flush_text = |end: usize,
                      start: &mut usize,
                      is_protected: bool,
                      out: &mut String,
                      cnts: &mut BTreeMap<String, usize>| {
        if *start < end {
            let slice = &source[*start..end];
            if is_protected {
                out.push_str(slice);
            } else {
                out.push_str(&transform_text_node(slice, settings, cnts));
            }
            *start = end;
        }
    };

    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        let rest = &source[i..];

        // Comments verbatim
        if rest.starts_with("<!--") {
            flush_text(
                i,
                &mut text_start,
                !protected_stack.is_empty(),
                &mut result,
                &mut counts,
            );
            let end = rest
                .get(4..)
                .and_then(|s| s.find("-->"))
                .map(|rel| i + 4 + rel + 3)
                .unwrap_or(len);
            result.push_str(&source[i..end]);
            i = end;
            text_start = end;
            continue;
        }

        // CDATA verbatim
        if rest.starts_with("<![CDATA[") {
            flush_text(
                i,
                &mut text_start,
                !protected_stack.is_empty(),
                &mut result,
                &mut counts,
            );
            let end = rest
                .get(9..)
                .and_then(|s| s.find("]]>"))
                .map(|rel| i + 9 + rel + 3)
                .unwrap_or(len);
            result.push_str(&source[i..end]);
            i = end;
            text_start = end;
            continue;
        }

        // <script> and <style> blocks verbatim (including raw JS/CSS containing `<`, `>`, etc.)
        if starts_with_tag_ci(rest, "script") {
            if let Some(tag_end) = find_tag_end(source, i + 7) {
                flush_text(
                    i,
                    &mut text_start,
                    !protected_stack.is_empty(),
                    &mut result,
                    &mut counts,
                );
                let open_tag = &source[i..=tag_end];
                if open_tag.trim_end().ends_with("/>") {
                    result.push_str(open_tag);
                    i = tag_end + 1;
                } else {
                    let end = find_closing_tag_ci(rest, "script")
                        .map(|rel| i + rel)
                        .unwrap_or(len);
                    result.push_str(&source[i..end]);
                    i = end;
                }
                text_start = i;
                continue;
            }
        } else if starts_with_tag_ci(rest, "style") {
            if let Some(tag_end) = find_tag_end(source, i + 6) {
                flush_text(
                    i,
                    &mut text_start,
                    !protected_stack.is_empty(),
                    &mut result,
                    &mut counts,
                );
                let open_tag = &source[i..=tag_end];
                if open_tag.trim_end().ends_with("/>") {
                    result.push_str(open_tag);
                    i = tag_end + 1;
                } else {
                    let end = find_closing_tag_ci(rest, "style")
                        .map(|rel| i + rel)
                        .unwrap_or(len);
                    result.push_str(&source[i..end]);
                    i = end;
                }
                text_start = i;
                continue;
            }
        }

        // Real markup tag: quote-aware end detection
        let starts_like_tag = bytes
            .get(i + 1)
            .is_some_and(|b| b.is_ascii_alphabetic() || matches!(b, b'/' | b'!' | b'?'));
        if starts_like_tag {
            if let Some(tag_end) = find_tag_end(source, i + 1) {
                flush_text(
                    i,
                    &mut text_start,
                    !protected_stack.is_empty(),
                    &mut result,
                    &mut counts,
                );
                let tag = &source[i..=tag_end];
                let close_kind = if starts_with_closing_tag_ci(tag, "pre") {
                    Some(b'p')
                } else if starts_with_closing_tag_ci(tag, "code") {
                    Some(b'c')
                } else if starts_with_closing_tag_ci(tag, "textarea") {
                    Some(b't')
                } else if starts_with_closing_tag_ci(tag, "kbd") {
                    Some(b'k')
                } else if starts_with_closing_tag_ci(tag, "samp") {
                    Some(b's')
                } else if starts_with_closing_tag_ci(tag, "var") {
                    Some(b'v')
                } else if starts_with_closing_tag_ci(tag, "xmp") {
                    Some(b'x')
                } else {
                    None
                };
                if let Some(kind) = close_kind {
                    if let Some(pos) = protected_stack.iter().rposition(|&k| k == kind) {
                        protected_stack.remove(pos);
                    }
                }
                result.push_str(tag);
                if !tag.trim_end().ends_with("/>") {
                    if starts_with_tag_ci(tag, "pre") {
                        protected_stack.push(b'p');
                    } else if starts_with_tag_ci(tag, "code") {
                        protected_stack.push(b'c');
                    } else if starts_with_tag_ci(tag, "textarea") {
                        protected_stack.push(b't');
                    } else if starts_with_tag_ci(tag, "kbd") {
                        protected_stack.push(b'k');
                    } else if starts_with_tag_ci(tag, "samp") {
                        protected_stack.push(b's');
                    } else if starts_with_tag_ci(tag, "var") {
                        protected_stack.push(b'v');
                    } else if starts_with_tag_ci(tag, "xmp") {
                        protected_stack.push(b'x');
                    }
                }
                if starts_with_tag_ci(tag, "section")
                    || starts_with_tag_ci(tag, "article")
                    || starts_with_tag_ci(tag, "body")
                    || starts_with_closing_tag_ci(tag, "body")
                    || starts_with_closing_tag_ci(tag, "html")
                {
                    protected_stack.clear();
                } else if starts_with_tag_ci(tag, "p")
                    || starts_with_tag_ci(tag, "div")
                    || starts_with_tag_ci(tag, "h1")
                    || starts_with_tag_ci(tag, "h2")
                    || starts_with_tag_ci(tag, "h3")
                    || starts_with_tag_ci(tag, "h4")
                    || starts_with_tag_ci(tag, "h5")
                    || starts_with_tag_ci(tag, "h6")
                {
                    protected_stack.retain(|&k| !matches!(k, b'c' | b'k' | b's' | b'v'));
                }
                i = tag_end + 1;
                text_start = i;
                continue;
            } else {
                break;
            }
        }

        i += 1;
    }

    flush_text(
        len,
        &mut text_start,
        !protected_stack.is_empty(),
        &mut result,
        &mut counts,
    );
    (result, counts)
}
