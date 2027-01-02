use super::{
    scanner::{
        find_matching_brace, is_css_ident_char, skip_css_comment, skip_quoted_string,
        strip_css_comments,
    },
    shared::{apply_to_html_style_blocks_and_attrs, is_css_file, is_markup_for_css},
};
use crate::{
    errors::{ErrorCode, NuflowError},
    resources,
    types::Entry,
};
use anyhow::Result;
use quick_xml::{events::Event, Reader, XmlVersion};
use regex::Regex;
use std::{collections::HashSet, sync::OnceLock};

pub fn is_font_file(path: &str) -> bool {
    matches!(
        path.rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "ttf" | "otf" | "woff" | "woff2" | "eot" | "ttc" | "dfont"
    )
}

fn font_face_url_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?i)\burl\(\s*(?:"([^"]*)"|'([^']*)'|([^)\s"']+))\s*\)"#).unwrap()
    })
}

fn important_suffix_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\s*!\s*important\s*$").unwrap())
}

fn is_external_or_data_font_only(clean_body: &str) -> bool {
    let mut saw_url = false;
    for cap in font_face_url_re().captures_iter(clean_body) {
        let Some(raw) = cap.get(1).or_else(|| cap.get(2)).or_else(|| cap.get(3)) else {
            continue;
        };
        saw_url = true;
        let lower = raw.as_str().trim().to_ascii_lowercase();
        let is_ext = lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("//")
            || lower.starts_with("data:");
        if !is_ext {
            return false;
        }
    }
    if saw_url {
        return true;
    }
    clean_body.to_ascii_lowercase().contains("local(")
}

fn cipher_reference_matches_removed(
    e: &quick_xml::events::BytesStart<'_>,
    removed_fonts: &HashSet<String>,
) -> bool {
    for attr in e.attributes().flatten() {
        if attr
            .key
            .local_name()
            .as_ref()
            .as_bytes()
            .eq_ignore_ascii_case(b"URI")
        {
            if let Ok(val) = attr.normalized_value(XmlVersion::Implicit1_0) {
                let uri = val.as_ref();
                let root_match =
                    resources::resolve("", uri).is_some_and(|p| removed_fonts.contains(&p));
                let meta_match = resources::resolve("META-INF/encryption.xml", uri)
                    .is_some_and(|p| removed_fonts.contains(&p));
                if root_match || meta_match {
                    return true;
                }
            }
        }
    }
    false
}

fn skip_doctype_decl(xml: &str, i: usize) -> Option<usize> {
    let rest = xml.get(i..)?;
    if rest.len() < 9 || !rest.as_bytes()[..9].eq_ignore_ascii_case(b"<!DOCTYPE") {
        return None;
    }
    let bytes = xml.as_bytes();
    let mut p = i + 9;
    let mut quote: Option<u8> = None;
    let mut bracket_depth = 0usize;
    while p < bytes.len() {
        let b = bytes[p];
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'[' => bracket_depth += 1,
            None if b == b']' => bracket_depth = bracket_depth.saturating_sub(1),
            None if b == b'>' && bracket_depth == 0 => return Some(p + 1),
            None => {}
        }
        p += 1;
    }
    Some(xml.len())
}

fn clean_encryption_xml(xml: &str, removed_fonts: &HashSet<String>) -> Result<Option<String>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().check_end_names = true;
    let mut depth = 0usize;
    let mut block_start = 0usize;
    let mut drop_block = false;
    let mut drop_ranges: Vec<(usize, usize)> = Vec::new();
    let mut remaining = 0usize;

    loop {
        let before = reader.buffer_position() as usize;
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let local = e.local_name();
                if local
                    .as_ref()
                    .as_bytes()
                    .eq_ignore_ascii_case(b"EncryptedData")
                {
                    if depth == 0 {
                        let mut p = before;
                        while p < xml.len() {
                            if let Some(rel) = xml[p..].find('<') {
                                let lt = p + rel;
                                if let Some(next) = super::shared::skip_markup_ignored_or_pi(
                                    xml, lt,
                                )
                                .or_else(|| skip_doctype_decl(xml, lt))
                                {
                                    p = next;
                                    continue;
                                }
                                block_start = lt;
                                break;
                            }
                            block_start = before;
                            break;
                        }
                        drop_block = false;
                    }
                    depth += 1;
                } else if depth > 0
                    && local
                        .as_ref()
                        .as_bytes()
                        .eq_ignore_ascii_case(b"CipherReference")
                    && cipher_reference_matches_removed(&e, removed_fonts)
                {
                    drop_block = true;
                }
            }
            Ok(Event::Empty(e)) => {
                let local = e.local_name();
                if local
                    .as_ref()
                    .as_bytes()
                    .eq_ignore_ascii_case(b"EncryptedData")
                    && depth == 0
                {
                    remaining += 1;
                } else if depth > 0
                    && local
                        .as_ref()
                        .as_bytes()
                        .eq_ignore_ascii_case(b"CipherReference")
                    && cipher_reference_matches_removed(&e, removed_fonts)
                {
                    drop_block = true;
                }
            }
            Ok(Event::End(e)) => {
                if e.local_name()
                    .as_ref()
                    .as_bytes()
                    .eq_ignore_ascii_case(b"EncryptedData")
                    && depth > 0
                {
                    depth -= 1;
                    if depth == 0 {
                        let end = reader.buffer_position() as usize;
                        if drop_block {
                            drop_ranges.push((block_start, end));
                        } else {
                            remaining += 1;
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(NuflowError::new(
                    ErrorCode::ValidationFailed,
                    format!("Malformed META-INF/encryption.xml: {e}"),
                )
                .into())
            }
            _ => {}
        }
    }

    if remaining == 0 {
        return Ok(None);
    }
    if drop_ranges.is_empty() {
        return Ok(Some(xml.to_owned()));
    }
    let mut out = String::with_capacity(xml.len());
    let mut last = 0usize;
    for (s, e) in drop_ranges {
        out.push_str(&xml[last..s]);
        last = e;
    }
    out.push_str(&xml[last..]);
    Ok(Some(out))
}

fn is_generic_or_css_wide_font_family(norm: &str) -> bool {
    matches!(
        norm,
        "serif"
            | "sans-serif"
            | "monospace"
            | "cursive"
            | "fantasy"
            | "system-ui"
            | "ui-serif"
            | "ui-sans-serif"
            | "ui-monospace"
            | "ui-rounded"
            | "emoji"
            | "math"
            | "fangsong"
            | "inherit"
            | "initial"
            | "unset"
            | "revert"
            | "revert-layer"
    )
}

fn collect_font_face_families(raw_body: &str, out: &mut HashSet<String>) {
    for decl in super::layout::split_declarations(raw_body) {
        let Some((prop, val)) = decl.split_once(':') else {
            continue;
        };
        if !strip_css_comments(prop)
            .trim()
            .eq_ignore_ascii_case("font-family")
        {
            continue;
        }
        let clean_val = strip_css_comments(val);
        let val_no_imp = important_suffix_re().replace(&clean_val, "");
        for fam in split_css_commas(&val_no_imp) {
            let cleaned = fam
                .trim()
                .trim_matches(|c| c == '"' || c == '\'')
                .trim()
                .to_ascii_lowercase();
            if !cleaned.is_empty() {
                out.insert(cleaned);
            }
        }
    }
}

fn strip_font_face_blocks(
    css: &str,
    removed_families: &mut HashSet<String>,
    kept_families: &mut HashSet<String>,
) -> String {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut last = 0usize;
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
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            if let Some(end) = skip_css_comment(css, i) {
                i = end;
                continue;
            }
            break;
        }
        if b == b'"' || b == b'\'' {
            if let Some(end) = skip_quoted_string(css, i) {
                i = end;
                continue;
            }
            break;
        }
        if b == b'@'
            && bytes
                .get(i..i + 10)
                .is_some_and(|s| s.eq_ignore_ascii_case(b"@font-face"))
        {
            let after = i + 10;
            let boundary_ok = css[after..]
                .chars()
                .next()
                .is_none_or(|c| !is_css_ident_char(c));
            if boundary_ok {
                let mut scan = after;
                let mut brace_start = None;
                while scan < len {
                    let sb = bytes[scan];
                    if sb >= 0x80 {
                        let Some(ch) = css[scan..].chars().next() else {
                            break;
                        };
                        scan += ch.len_utf8();
                        continue;
                    }
                    if sb == b'/' && bytes.get(scan + 1) == Some(&b'*') {
                        if let Some(end) = skip_css_comment(css, scan) {
                            scan = end;
                            continue;
                        }
                        break;
                    }
                    if sb == b'{' {
                        brace_start = Some(scan);
                        break;
                    }
                    if sb == b';' || sb == b'}' {
                        break;
                    }
                    scan += 1;
                }
                if let Some(bs) = brace_start {
                    if let Some(brace_end) = find_matching_brace(css, bs) {
                        let raw_body = &css[bs + 1..brace_end];
                        let clean_body = strip_css_comments(raw_body);
                        if is_external_or_data_font_only(&clean_body) {
                            collect_font_face_families(raw_body, kept_families);
                            i = brace_end + 1;
                            continue;
                        }
                        collect_font_face_families(raw_body, removed_families);
                        out.push_str(&css[last..i]);
                        last = brace_end + 1;
                        i = last;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }

    if last == 0 {
        return css.to_owned();
    }
    out.push_str(&css[last..]);
    out
}

fn split_css_commas(value: &str) -> Vec<&str> {
    let bytes = value.as_bytes();
    let len = bytes.len();
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    let mut paren = 0usize;
    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let Some(ch) = value[i..].chars().next() else {
                break;
            };
            i += ch.len_utf8();
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            if let Some(end) = skip_css_comment(value, i) {
                i = end;
                continue;
            }
            break;
        }
        if b == b'"' || b == b'\'' {
            if let Some(end) = skip_quoted_string(value, i) {
                i = end;
                continue;
            }
            break;
        }
        match b {
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b',' if paren == 0 => {
                parts.push(&value[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if start < len {
        parts.push(&value[start..]);
    }
    parts
}

fn clean_removed_font_families(css: &str, removed_families: &HashSet<String>) -> String {
    if removed_families.is_empty() {
        return css.to_owned();
    }
    let imp_re = important_suffix_re();
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut last = 0usize;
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
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            let end = skip_css_comment(css, i).unwrap_or(len);
            i = end;
            continue;
        }
        if b == b'"' || b == b'\'' {
            let end = skip_quoted_string(css, i).unwrap_or(len);
            i = end;
            continue;
        }
        if (b == b'f' || b == b'F')
            && bytes
                .get(i..i + 11)
                .is_some_and(|s| s.eq_ignore_ascii_case(b"font-family"))
        {
            let prev_is_ident = css[..i].chars().next_back().is_some_and(is_css_ident_char);
            if !prev_is_ident {
                let mut scan = i + 11;
                while scan < len {
                    if bytes[scan].is_ascii_whitespace() {
                        scan += 1;
                    } else if bytes[scan] == b'/' && bytes.get(scan + 1) == Some(&b'*') {
                        if let Some(end) = skip_css_comment(css, scan) {
                            scan = end;
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
                }
                if scan < len && bytes[scan] == b':' {
                    let val_start = scan + 1;
                    let mut v_end = val_start;
                    let mut has_semi = false;
                    let mut paren = 0usize;
                    while v_end < len {
                        let vb = bytes[v_end];
                        if vb >= 0x80 {
                            let Some(ch) = css[v_end..].chars().next() else {
                                break;
                            };
                            v_end += ch.len_utf8();
                            continue;
                        }
                        if vb == b'/' && bytes.get(v_end + 1) == Some(&b'*') {
                            v_end = skip_css_comment(css, v_end).unwrap_or(len);
                            continue;
                        }
                        if vb == b'"' || vb == b'\'' {
                            v_end = skip_quoted_string(css, v_end).unwrap_or(len);
                            continue;
                        }
                        match vb {
                            b'(' => paren += 1,
                            b')' => paren = paren.saturating_sub(1),
                            b';' if paren == 0 => {
                                has_semi = true;
                                break;
                            }
                            b'}' | b'{' if paren == 0 => break,
                            _ => {}
                        }
                        v_end += 1;
                    }
                    let raw = &css[val_start..v_end];
                    let raw_no_comments = strip_css_comments(raw);
                    let is_important = imp_re.is_match(&raw_no_comments);
                    let value_no_imp = if is_important {
                        imp_re.replace(&raw_no_comments, "")
                    } else {
                        std::borrow::Cow::Borrowed(raw_no_comments.as_str())
                    };
                    let all_parts: Vec<&str> = split_css_commas(&value_no_imp)
                        .into_iter()
                        .map(str::trim)
                        .filter(|part| !part.is_empty())
                        .collect();
                    let parts: Vec<&str> = all_parts
                        .iter()
                        .copied()
                        .filter(|part| {
                            let norm = part
                                .trim_matches(|ch| ch == '"' || ch == '\'')
                                .trim()
                                .to_ascii_lowercase();
                            !removed_families.contains(&norm)
                        })
                        .collect();
                    let decl_end = if has_semi { v_end + 1 } else { v_end };
                    if parts.len() == all_parts.len() {
                        i = decl_end;
                        continue;
                    }
                    out.push_str(&css[last..i]);
                    if !parts.is_empty() {
                        let semi = if has_semi { ";" } else { "" };
                        if is_important {
                            out.push_str(&format!(
                                "font-family: {} !important{semi}",
                                parts.join(", ")
                            ));
                        } else {
                            out.push_str(&format!("font-family: {}{semi}", parts.join(", ")));
                        }
                    }
                    last = decl_end;
                    i = decl_end;
                    continue;
                }
            }
        }
        i += 1;
    }

    if last == 0 {
        return css.to_owned();
    }
    out.push_str(&css[last..]);
    out
}

/// Remove embedded font files, their OPF manifest items, any font-only encryption entries,
/// and `@font-face` / custom `font-family` declarations in CSS and HTML `<style>` blocks.
/// Returns number of removed font files.
pub fn remove_embedded_fonts(entries: &mut Vec<Entry>) -> Result<usize> {
    let removed_fonts: HashSet<String> = entries
        .iter()
        .filter(|(n, _, d)| !*d && is_font_file(n))
        .map(|(n, _, _)| n.clone())
        .collect();

    if removed_fonts.is_empty() {
        return Ok(0);
    }

    let font_count = removed_fonts.len();
    entries.retain(|(n, _, _)| !removed_fonts.contains(n));

    // Clean OPF manifest items referencing removed font files
    resources::remove_opf_items(entries, &removed_fonts)?;

    // Clean META-INF/encryption.xml entries pointing to removed obfuscated fonts
    if let Some(enc_idx) = entries
        .iter()
        .position(|(n, _, d)| !*d && n == "META-INF/encryption.xml")
    {
        let xml = std::str::from_utf8(&entries[enc_idx].1).map_err(|_| {
            NuflowError::new(
                ErrorCode::UnsupportedEncoding,
                "Invalid UTF-8 in META-INF/encryption.xml",
            )
        })?;
        match clean_encryption_xml(xml, &removed_fonts)? {
            None => {
                entries.remove(enc_idx);
            }
            Some(cleaned_xml) => {
                entries[enc_idx].1 = cleaned_xml.into_bytes();
            }
        }
    }

    // Pass 1: strip @font-face blocks and collect removed vs kept font-family names
    let mut removed_families = HashSet::new();
    let mut kept_families = HashSet::new();
    for (name, bytes, dir) in entries.iter_mut() {
        if *dir {
            continue;
        }
        if is_css_file(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let updated =
                    strip_font_face_blocks(text, &mut removed_families, &mut kept_families);
                if updated != text {
                    *bytes = updated.into_bytes();
                }
            }
        } else if is_markup_for_css(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let updated = apply_to_html_style_blocks_and_attrs(text, |css, is_inline| {
                    if is_inline {
                        css.to_owned()
                    } else {
                        strip_font_face_blocks(css, &mut removed_families, &mut kept_families)
                    }
                });
                if updated != text {
                    *bytes = updated.into_bytes();
                }
            }
        }
    }

    // Never strip CSS generic/wide keywords or families still declared by a kept
    // external or data-URI @font-face rule.
    removed_families
        .retain(|fam| !is_generic_or_css_wide_font_family(fam) && !kept_families.contains(fam));

    // Pass 2: remove references to deleted custom font-family names across CSS & HTML
    if !removed_families.is_empty() {
        for (name, bytes, dir) in entries.iter_mut() {
            if *dir {
                continue;
            }
            if is_css_file(name) {
                if let Ok(text) = std::str::from_utf8(bytes) {
                    let updated = clean_removed_font_families(text, &removed_families);
                    if updated != text {
                        *bytes = updated.into_bytes();
                    }
                }
            } else if is_markup_for_css(name) {
                if let Ok(text) = std::str::from_utf8(bytes) {
                    let updated = apply_to_html_style_blocks_and_attrs(text, |css, _| {
                        clean_removed_font_families(css, &removed_families)
                    });
                    if updated != text {
                        *bytes = updated.into_bytes();
                    }
                }
            }
        }
    }

    Ok(font_count)
}
