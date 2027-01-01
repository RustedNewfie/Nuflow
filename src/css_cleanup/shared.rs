use crate::html_cleanup;

pub fn is_css_file(path: &str) -> bool {
    path.rsplit('.')
        .next()
        .unwrap_or("")
        .eq_ignore_ascii_case("css")
}

pub(super) fn is_markup_for_css(name: &str) -> bool {
    html_cleanup::is_html_file(name) || name.to_ascii_lowercase().ends_with(".svg")
}

pub(crate) fn is_dynamic_script_ext(name: &str) -> bool {
    matches!(
        name.rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "js" | "json" | "dtbook"
    )
}

pub(crate) fn skip_markup_ignored(markup: &str, i: usize) -> Option<usize> {
    let rest = &markup[i..];
    let len = markup.len();
    if rest.starts_with("<!--") {
        return Some(
            rest.get(4..)
                .and_then(|s| s.find("-->"))
                .map(|rel| i + 4 + rel + 3)
                .unwrap_or(len),
        );
    }
    if rest.starts_with("<![CDATA[") {
        return Some(
            rest.get(9..)
                .and_then(|s| s.find("]]>"))
                .map(|rel| i + 9 + rel + 3)
                .unwrap_or(len),
        );
    }
    None
}

pub(crate) fn find_pi_end(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = start;
    let mut quote: Option<u8> = None;
    while i < len {
        let b = bytes[i];
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'?' && bytes.get(i + 1) == Some(&b'>') => return Some(i + 2),
            None => {}
        }
        i += 1;
    }
    None
}

pub(crate) fn skip_markup_ignored_or_pi(markup: &str, i: usize) -> Option<usize> {
    if let Some(next) = skip_markup_ignored(markup, i) {
        return Some(next);
    }
    if markup.as_bytes().get(i) == Some(&b'<') && markup.as_bytes().get(i + 1) == Some(&b'?') {
        return Some(find_pi_end(markup, i + 2).unwrap_or(markup.len()));
    }
    None
}

pub(super) fn skip_raw_tag_end(markup: &str, i: usize, tag: &str) -> Option<usize> {
    let open_end = html_cleanup::find_tag_end(markup, i + 1 + tag.len())?;
    if markup[i..=open_end].trim_end().ends_with("/>") {
        Some(open_end + 1)
    } else {
        Some(
            html_cleanup::find_closing_tag_ci(&markup[i..], tag)
                .map(|rel| i + rel)
                .unwrap_or(markup.len()),
        )
    }
}

pub(crate) fn decode_xml_entities_basic(input: &str) -> String {
    if !input.contains('&') {
        return input.to_owned();
    }
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    let bytes = input.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(rel_semi) = input[i + 1..].find(';') {
                let entity = &input[i + 1..i + 1 + rel_semi];
                let decoded = match entity {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                        u32::from_str_radix(&entity[2..], 16)
                            .ok()
                            .and_then(char::from_u32)
                    }
                    _ if entity.starts_with('#') => {
                        entity[1..].parse::<u32>().ok().and_then(char::from_u32)
                    }
                    _ => None,
                };
                if let Some(ch) = decoded {
                    out.push(ch);
                    i += rel_semi + 2;
                    continue;
                }
            }
        }
        let Some(ch) = input[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub(super) fn find_tag_spans_ci(markup: &str, tag_name: &str) -> Vec<(usize, usize)> {
    let bytes = markup.as_bytes();
    let len = bytes.len();
    let mut spans = Vec::new();
    let mut i = 0usize;
    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if let Some(next) = skip_markup_ignored_or_pi(markup, i) {
            i = next;
            continue;
        }
        let rest = &markup[i..];
        if html_cleanup::starts_with_tag_ci(rest, tag_name) {
            if let Some(tag_end) = html_cleanup::find_tag_end(markup, i + 1 + tag_name.len()) {
                spans.push((i, tag_end + 1));
                i = tag_end + 1;
                continue;
            }
            break;
        }
        if bytes.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic()) {
            if let Some(tag_end) = html_cleanup::find_tag_end(markup, i + 1) {
                i = tag_end + 1;
                continue;
            } else {
                break;
            }
        }
        i += 1;
    }
    spans
}

pub(super) fn for_each_tag_attr_raw(tag: &str, mut f: impl FnMut(&str, &str)) {
    let bytes = tag.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    if bytes.first() == Some(&b'<') {
        // Processing instructions (<?xml-stylesheet ...?>) carry attributes
        // after the PI target name; skip the '?' so they are parsed too.
        i = if bytes.get(1) == Some(&b'?') { 2 } else { 1 };
        while i < len && !bytes[i].is_ascii_whitespace() && !matches!(bytes[i], b'>' | b'/' | b'?')
        {
            i += 1;
        }
    }
    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || matches!(bytes[i], b'>' | b'/' | b'?') {
            break;
        }
        let name_start = i;
        while i < len
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'=' | b'>' | b'/' | b'?')
        {
            i += 1;
        }
        let name_end = i;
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
            if name_end > name_start {
                f(&tag[name_start..name_end], &tag[val_start..p]);
            }
            i = p + 1;
        } else {
            let val_start = i;
            let mut p = val_start;
            while p < len {
                let b = bytes[p];
                if b.is_ascii_whitespace()
                    || matches!(b, b'>' | b'?')
                    || (b == b'/' && tag[p + 1..].trim_start() == ">")
                {
                    break;
                }
                p += 1;
            }
            if name_end > name_start {
                f(&tag[name_start..name_end], &tag[val_start..p]);
            }
            i = p;
        }
    }
}

/// Visit every `<style>...</style>` block outside HTML comments, CDATA sections,
/// and `<script>` blocks, replacing each block's inner CSS with the value returned by `f`.
pub(crate) fn transform_style_blocks(markup: &str, mut f: impl FnMut(&str) -> String) -> String {
    let bytes = markup.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;
    let mut last = 0usize;

    while i < len {
        if bytes[i] == b'<' {
            if let Some(next) = skip_markup_ignored_or_pi(markup, i) {
                i = next;
                continue;
            }
            let rest = &markup[i..];
            if html_cleanup::starts_with_tag_ci(rest, "script") {
                if let Some(next) = skip_raw_tag_end(markup, i, "script") {
                    i = next;
                    continue;
                }
            }
            if html_cleanup::starts_with_tag_ci(rest, "style") {
                if let Some(open_end) = html_cleanup::find_tag_end(markup, i + 6) {
                    if markup[i..=open_end].trim_end().ends_with("/>") {
                        i = open_end + 1;
                        continue;
                    }
                    let inner_start = open_end + 1;
                    if let Some((close_rel, close_end_rel)) =
                        html_cleanup::find_closing_tag_bounds_ci(rest, "style")
                    {
                        let inner_end = i + close_rel;
                        let block_end = i + close_end_rel;
                        if inner_start <= inner_end {
                            let inner = &markup[inner_start..inner_end];
                            let replaced = f(inner);
                            out.push_str(&markup[last..inner_start]);
                            out.push_str(&replaced);
                            last = inner_end;
                            i = block_end;
                            continue;
                        }
                    }
                    // Fail closed on unclosed <style> block.
                    break;
                }
            }
        }
        i += 1;
    }

    if last == 0 {
        return markup.to_owned();
    }
    out.push_str(&markup[last..]);
    out
}

/// Calls `f` with the inner text of each closed `<style>...</style>` block
/// outside comments/CDATA/PIs and `<script>` blocks without allocating a copy.
pub(super) fn for_each_style_block(markup: &str, mut f: impl FnMut(&str)) {
    let bytes = markup.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i < len {
        if bytes[i] == b'<' {
            if let Some(next) = skip_markup_ignored_or_pi(markup, i) {
                i = next;
                continue;
            }
            let rest = &markup[i..];
            if html_cleanup::starts_with_tag_ci(rest, "script") {
                if let Some(next) = skip_raw_tag_end(markup, i, "script") {
                    i = next;
                    continue;
                }
            }
            if html_cleanup::starts_with_tag_ci(rest, "style") {
                if let Some(open_end) = html_cleanup::find_tag_end(markup, i + 6) {
                    if markup[i..=open_end].trim_end().ends_with("/>") {
                        i = open_end + 1;
                        continue;
                    }
                    let inner_start = open_end + 1;
                    if let Some((close_rel, close_end_rel)) =
                        html_cleanup::find_closing_tag_bounds_ci(rest, "style")
                    {
                        let inner_end = i + close_rel;
                        let block_end = i + close_end_rel;
                        if inner_start <= inner_end {
                            f(&markup[inner_start..inner_end]);
                            i = block_end;
                            continue;
                        }
                    }
                    // Fail closed on unclosed <style> block.
                    break;
                }
            }
        }
        i += 1;
    }
}

fn transform_style_attr_in_tag<F>(tag: &str, transform: &mut F) -> Option<String>
where
    F: FnMut(&str, bool) -> String,
{
    let bytes = tag.as_bytes();
    let len = bytes.len();
    let mut i = 1usize;
    // Skip element name.
    while i < len && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/' {
        i += 1;
    }
    let mut out = String::new();
    let mut last = 0usize;
    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || bytes[i] == b'>' || bytes[i] == b'/' {
            break;
        }
        let attr_ws_start = if last == 0 {
            let mut ws = i;
            while ws > 0 && bytes[ws - 1].is_ascii_whitespace() {
                ws -= 1;
            }
            ws
        } else {
            let mut ws = i;
            while ws > last && bytes[ws - 1].is_ascii_whitespace() {
                ws -= 1;
            }
            ws
        };
        let name_start = i;
        while i < len && !bytes[i].is_ascii_whitespace() && !matches!(bytes[i], b'=' | b'>' | b'/')
        {
            i += 1;
        }
        let name_end = i;
        let is_style = tag[name_start..name_end].eq_ignore_ascii_case("style");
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
        let (val_start, val_end, after_val, quote) = if bytes[i] == b'"' || bytes[i] == b'\'' {
            let q = bytes[i];
            let vs = i + 1;
            let mut p = vs;
            while p < len && bytes[p] != q {
                p += 1;
            }
            if p >= len {
                return None;
            }
            (vs, p, p + 1, Some(q as char))
        } else {
            let vs = i;
            let mut p = vs;
            while p < len && !bytes[p].is_ascii_whitespace() && bytes[p] != b'>' {
                p += 1;
            }
            (vs, p, p, None)
        };
        if is_style {
            let Some(q) = quote else {
                i = after_val;
                continue;
            };
            let body = &tag[val_start..val_end];
            let cleaned = transform(body, true);
            if cleaned != body {
                if out.is_empty() {
                    out.reserve(len);
                }
                if cleaned.trim().is_empty() {
                    out.push_str(&tag[last..attr_ws_start]);
                } else {
                    out.push_str(&tag[last..val_start - 1]);
                    out.push(q);
                    out.push_str(&cleaned);
                    out.push(q);
                }
                last = after_val;
            }
        }
        i = after_val;
    }
    if last == 0 {
        None
    } else {
        out.push_str(&tag[last..]);
        Some(out)
    }
}

pub(super) fn apply_to_html_style_blocks_and_attrs<F>(html: &str, mut transform: F) -> String
where
    F: FnMut(&str, bool) -> String,
{
    let bytes = html.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut last_copy = 0usize;
    let mut i = 0usize;

    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if let Some(next) = skip_markup_ignored_or_pi(html, i) {
            i = next;
            continue;
        }
        let rest = &html[i..];
        if html_cleanup::starts_with_tag_ci(rest, "script") {
            if let Some(next) = skip_raw_tag_end(html, i, "script") {
                i = next;
                continue;
            }
        }
        if html_cleanup::starts_with_tag_ci(rest, "style") {
            if let Some(tag_end) = html_cleanup::find_tag_end(html, i + 6) {
                if html[i..=tag_end].trim_end().ends_with("/>") {
                    i = tag_end + 1;
                    continue;
                }
                if let Some((close_rel, close_end_rel)) =
                    html_cleanup::find_closing_tag_bounds_ci(rest, "style")
                {
                    let body_start = tag_end + 1;
                    let body_end = i + close_rel;
                    if body_start <= body_end {
                        let cleaned = transform(&html[body_start..body_end], false);
                        out.push_str(&html[last_copy..body_start]);
                        out.push_str(&cleaned);
                        out.push_str(&html[body_end..i + close_end_rel]);
                        i += close_end_rel;
                        last_copy = i;
                        continue;
                    }
                }
                break;
            }
        }

        if bytes.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic()) {
            if let Some(tag_end) = html_cleanup::find_tag_end(html, i + 1) {
                let tag = &html[i..=tag_end];
                if let Some(updated_tag) = transform_style_attr_in_tag(tag, &mut transform) {
                    out.push_str(&html[last_copy..i]);
                    out.push_str(&updated_tag);
                    last_copy = tag_end + 1;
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
        return html.to_owned();
    }
    out.push_str(&html[last_copy..]);
    out
}

pub(super) fn replace_html_tags_outside_raw<F>(html: &str, tag_name: &str, mut f: F) -> String
where
    F: FnMut(&str) -> String,
{
    let bytes = html.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut last_copy = 0usize;
    let mut i = 0usize;

    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if let Some(next) = skip_markup_ignored_or_pi(html, i) {
            i = next;
            continue;
        }
        let rest = &html[i..];
        if html_cleanup::starts_with_tag_ci(rest, "script") {
            if let Some(next) = skip_raw_tag_end(html, i, "script") {
                i = next;
                continue;
            }
        }
        if html_cleanup::starts_with_tag_ci(rest, "style") {
            if let Some(next) = skip_raw_tag_end(html, i, "style") {
                i = next;
                continue;
            }
        }
        if html_cleanup::starts_with_tag_ci(rest, tag_name) {
            if let Some(tag_end) = html_cleanup::find_tag_end(html, i + 1 + tag_name.len()) {
                let tag = &html[i..=tag_end];
                let replacement = f(tag);
                if replacement != tag {
                    out.push_str(&html[last_copy..i]);
                    out.push_str(&replacement);
                    last_copy = tag_end + 1;
                }
                i = tag_end + 1;
                continue;
            }
        }

        i += 1;
    }

    if last_copy == 0 {
        return html.to_owned();
    }
    out.push_str(&html[last_copy..]);
    out
}
