use super::{
    scanner::{
        find_matching_brace, is_css_ident_char, skip_css_comment, skip_quoted_string,
        strip_css_comments,
    },
    shared::{apply_to_html_style_blocks_and_attrs, is_css_file, is_markup_for_css},
};
use crate::{resources, types::Entry};
use anyhow::Result;
use regex::{Captures, Regex};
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

fn font_family_decl_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bfont-family\s*:\s*([^;}{]+)"#).unwrap())
}

fn important_suffix_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\s*!\s*important\s*$").unwrap())
}

fn enc_data_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?is)<(?:[\w.-]+:)?EncryptedData\b[^>]*>.*?</(?:[\w.-]+:)?EncryptedData>"#)
            .unwrap()
    })
}

fn cipher_uri_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?is)<(?:[\w.-]+:)?CipherReference\b[^>]*[\s"'/]URI\s*=\s*["']([^"']+)["']"#)
            .unwrap()
    })
}

fn strip_font_face_blocks(css: &str, removed_families: &mut HashSet<String>) -> String {
    let family_re = font_family_decl_re();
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
                        let clean_body = strip_css_comments(&css[bs + 1..brace_end]);
                        for cap in family_re.captures_iter(&clean_body) {
                            for fam in cap[1].split(',') {
                                let cleaned = fam
                                    .trim()
                                    .trim_matches(|c| c == '"' || c == '\'')
                                    .trim()
                                    .to_ascii_lowercase();
                                if !cleaned.is_empty() {
                                    removed_families.insert(cleaned);
                                }
                            }
                        }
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
        if b == b',' {
            parts.push(&value[start..i]);
            start = i + 1;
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
                while scan < len && bytes[scan].is_ascii_whitespace() {
                    scan += 1;
                }
                if scan < len && bytes[scan] == b':' {
                    let val_start = scan + 1;
                    let mut v_end = val_start;
                    let mut has_semi = false;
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
                        if vb == b';' {
                            has_semi = true;
                            break;
                        }
                        if vb == b'}' || vb == b'{' {
                            break;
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
        let xml = String::from_utf8_lossy(&entries[enc_idx].1).into_owned();
        let cleaned_xml = enc_data_re()
            .replace_all(&xml, |c: &Captures| {
                let block = &c[0];
                let drop = cipher_uri_re().captures(block).is_some_and(|u| {
                    let root_match =
                        resources::resolve("", &u[1]).is_some_and(|p| removed_fonts.contains(&p));
                    let meta_match = resources::resolve("META-INF/encryption.xml", &u[1])
                        .is_some_and(|p| removed_fonts.contains(&p));
                    root_match || meta_match
                });
                if drop {
                    String::new()
                } else {
                    block.to_owned()
                }
            })
            .into_owned();

        if !cleaned_xml.to_ascii_lowercase().contains("encrypteddata") {
            entries.remove(enc_idx);
        } else {
            entries[enc_idx].1 = cleaned_xml.into_bytes();
        }
    }

    // Pass 1: strip @font-face blocks and collect removed font-family names
    let mut removed_families = HashSet::new();
    for (name, bytes, dir) in entries.iter_mut() {
        if *dir {
            continue;
        }
        if is_css_file(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                *bytes = strip_font_face_blocks(text, &mut removed_families).into_bytes();
            }
        } else if is_markup_for_css(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let updated = apply_to_html_style_blocks_and_attrs(text, |css, is_inline| {
                    if is_inline {
                        css.to_owned()
                    } else {
                        strip_font_face_blocks(css, &mut removed_families)
                    }
                });
                *bytes = updated.into_bytes();
            }
        }
    }

    // Pass 2: remove references to deleted custom font-family names across CSS & HTML
    if !removed_families.is_empty() {
        for (name, bytes, dir) in entries.iter_mut() {
            if *dir {
                continue;
            }
            if is_css_file(name) {
                if let Ok(text) = std::str::from_utf8(bytes) {
                    *bytes = clean_removed_font_families(text, &removed_families).into_bytes();
                }
            } else if is_markup_for_css(name) {
                if let Ok(text) = std::str::from_utf8(bytes) {
                    let updated = apply_to_html_style_blocks_and_attrs(text, |css, _| {
                        clean_removed_font_families(css, &removed_families)
                    });
                    *bytes = updated.into_bytes();
                }
            }
        }
    }

    Ok(font_count)
}
