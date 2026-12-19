use crate::{html_cleanup, resources, types::Entry};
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

pub fn is_css_file(path: &str) -> bool {
    path.rsplit('.')
        .next()
        .unwrap_or("")
        .eq_ignore_ascii_case("css")
}

fn font_family_decl_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bfont-family\s*:\s*([^;}{]+)"#).unwrap())
}

fn font_family_semi_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bfont-family\s*:\s*([^;}{]+)(;?)"#).unwrap())
}

fn style_block_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)(<style\b[^>]*>)(.*?)(</style>)"#).unwrap())
}

fn style_attr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)(\sstyle\s*=\s*)(?:"([^"]*)"|'([^']*)')"#).unwrap())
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
        Regex::new(r#"(?is)<(?:[\w.-]+:)?CipherReference\b[^>]*\bURI\s*=\s*["']([^"']+)["']"#)
            .unwrap()
    })
}

fn meta_tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)<meta\b[^>]*>"#).unwrap())
}

fn meta_name_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)\bname\s*=\s*["']([^"']+)["']"#).unwrap())
}

fn meta_content_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)\bcontent\s*=\s*["']([^"']+)["']"#).unwrap())
}

fn viewport_width_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bwidth\s*=\s*\d+"#).unwrap())
}

fn rendition_layout_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?is)(<meta\b[^>]*\bproperty\s*=\s*["']rendition:layout["'][^>]*>)\s*pre-paginated\s*(</meta>)"#)
            .unwrap()
    })
}

fn strip_font_face_blocks(css: &str, removed_families: &mut HashSet<String>) -> String {
    let family_re = font_family_decl_re();
    let lower = css.to_ascii_lowercase();
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut last = 0usize;
    let mut pos = 0usize;

    while let Some(rel_idx) = lower[pos..].find("@font-face") {
        let start = pos + rel_idx;
        let after = start + "@font-face".len();
        if let Some(rel_brace) = css[after..].find('{') {
            let brace_start = after + rel_brace;
            if let Some(brace_end) = find_matching_brace(bytes, brace_start) {
                let block_body = &css[brace_start + 1..brace_end];
                for cap in family_re.captures_iter(block_body) {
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
                out.push_str(&css[last..start]);
                last = brace_end + 1;
                pos = last;
                continue;
            }
        }
        pos = after;
    }

    if last == 0 {
        return css.to_owned();
    }
    out.push_str(&css[last..]);
    out
}

fn find_matching_brace(bytes: &[u8], open_idx: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let mut i = open_idx;
    while i < bytes.len() {
        let ch = bytes[i];
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => {}
            None if ch == b'"' || ch == b'\'' => quote = Some(ch),
            None if ch == b'{' => depth += 1,
            None if ch == b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(i);
                }
            }
            None => {}
        }
        i += 1;
    }
    None
}

fn clean_removed_font_families(css: &str, removed_families: &HashSet<String>) -> String {
    if removed_families.is_empty() {
        return css.to_owned();
    }
    let ff_re = font_family_semi_re();
    ff_re
        .replace_all(css, |c: &Captures| {
            let raw = &c[1];
            let semi = &c[2];
            let parts: Vec<&str> = raw
                .split(',')
                .map(str::trim)
                .filter(|part| {
                    let norm = part
                        .trim_matches(|ch| ch == '"' || ch == '\'')
                        .trim()
                        .to_ascii_lowercase();
                    !norm.is_empty() && !removed_families.contains(&norm)
                })
                .collect();
            if parts.is_empty() {
                String::new()
            } else {
                format!("font-family: {}{}", parts.join(", "), semi)
            }
        })
        .into_owned()
}

fn apply_to_html_style_blocks_and_attrs<F>(html: &str, mut transform: F) -> String
where
    F: FnMut(&str, bool) -> String,
{
    let updated_blocks = style_block_re()
        .replace_all(html, |c: &Captures| {
            format!("{}{}{}", &c[1], transform(&c[2], false), &c[3])
        })
        .into_owned();

    style_attr_re()
        .replace_all(&updated_blocks, |c: &Captures| {
            let (quote, body) = if let Some(m) = c.get(2) {
                ("\"", m.as_str())
            } else if let Some(m) = c.get(3) {
                ("'", m.as_str())
            } else {
                return c[0].to_owned();
            };
            let cleaned = transform(body, true);
            if cleaned.trim().is_empty() {
                String::new()
            } else {
                format!("{}{quote}{cleaned}{quote}", &c[1])
            }
        })
        .into_owned()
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
        } else if html_cleanup::is_html_file(name) || name.to_ascii_lowercase().ends_with(".svg") {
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
            } else if html_cleanup::is_html_file(name)
                || name.to_ascii_lowercase().ends_with(".svg")
            {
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

fn split_declarations(decls: &str) -> Vec<&str> {
    let bytes = decls.as_bytes();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut quote: Option<u8> = None;
    let mut paren = 0usize;
    for (i, &ch) in bytes.iter().enumerate() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => {}
            None if ch == b'"' || ch == b'\'' => quote = Some(ch),
            None if ch == b'(' => paren += 1,
            None if ch == b')' => paren = paren.saturating_sub(1),
            None if ch == b';' && paren == 0 => {
                out.push(&decls[start..i]);
                start = i + 1;
            }
            None => {}
        }
    }
    if start < decls.len() {
        out.push(&decls[start..]);
    }
    out
}

fn is_fixed_position_decl(prop: &str, val: &str) -> bool {
    if prop != "position" {
        return false;
    }
    let clean_val = val
        .split('!')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    matches!(clean_val.as_str(), "fixed" | "absolute" | "sticky")
}

fn is_unsupported_layout_decl(prop: &str, val: &str, has_fixed_position: bool) -> bool {
    let clean_val = val
        .split('!')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    if is_fixed_position_decl(prop, val) {
        return true;
    }
    if has_fixed_position
        && matches!(
            prop,
            "top"
                | "right"
                | "bottom"
                | "left"
                | "inset"
                | "inset-block"
                | "inset-inline"
                | "z-index"
        )
    {
        return true;
    }
    if prop == "display"
        && matches!(
            clean_val.as_str(),
            "flex"
                | "inline-flex"
                | "grid"
                | "inline-grid"
                | "-webkit-box"
                | "-webkit-inline-box"
                | "-webkit-flex"
                | "-webkit-inline-flex"
                | "-ms-flexbox"
                | "-ms-grid"
        )
    {
        return true;
    }

    prop.starts_with("flex")
        || prop.starts_with("-webkit-flex")
        || prop.starts_with("-ms-flex")
        || prop.starts_with("-webkit-box-")
        || prop.starts_with("grid")
        || prop.starts_with("-ms-grid")
        || matches!(
            prop,
            "justify-content"
                | "justify-items"
                | "justify-self"
                | "align-content"
                | "align-items"
                | "align-self"
                | "place-content"
                | "place-items"
                | "place-self"
                | "gap"
                | "row-gap"
                | "column-gap"
                | "order"
        )
}

fn clean_declaration_block(block: &str) -> (String, usize) {
    let items = split_declarations(block);
    let parsed: Vec<(&str, String, String)> = items
        .into_iter()
        .filter_map(|raw| {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return None;
            }
            let (prop, val) = trimmed.split_once(':')?;
            Some((
                trimmed,
                prop.trim().to_ascii_lowercase(),
                val.trim().to_ascii_lowercase(),
            ))
        })
        .collect();

    let has_fixed_pos = parsed
        .iter()
        .any(|(_, prop, val)| is_fixed_position_decl(prop, val));

    let mut kept = Vec::new();
    let mut removed = 0usize;
    for (raw, prop, val) in parsed {
        if is_unsupported_layout_decl(&prop, &val, has_fixed_pos) {
            removed += 1;
        } else {
            kept.push(raw);
        }
    }

    if removed == 0 {
        return (block.to_owned(), 0);
    }
    if kept.is_empty() {
        (String::new(), removed)
    } else {
        (format!("{};", kept.join("; ")), removed)
    }
}

/// Remove fixed, flex, and grid CSS rules from stylesheets or inline style strings.
/// Leaves normal typography, chapters, body text, and TOC untouched.
pub fn strip_unsupported_layout_css(css: &str, is_inline: bool) -> (String, usize) {
    if is_inline {
        return clean_declaration_block(css);
    }

    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;
    let mut seg_start = 0usize;
    let mut total_removed = 0usize;

    while i < len {
        // Skip comments (check ASCII bytes first so `i` never slices mid-UTF-8 character)
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            if let Some(end) = css[i + 2..].find("*/") {
                i = i + 2 + end + 2;
                continue;
            }
            break;
        }
        // Skip quotes
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let q = bytes[i];
            i += 1;
            while i < len && bytes[i] != q {
                i += 1;
            }
            if i < len {
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'{' {
            let selector = &css[seg_start..i];
            if let Some(end_brace) = find_matching_brace(bytes, i) {
                let body = &css[i + 1..end_brace];
                // At-rules like @media { ... } contain nested rules rather than declarations
                if body.contains('{') {
                    let (inner_cleaned, inner_removed) = strip_unsupported_layout_css(body, false);
                    total_removed += inner_removed;
                    if !inner_cleaned.trim().is_empty() {
                        out.push_str(selector);
                        out.push('{');
                        out.push_str(&inner_cleaned);
                        out.push('}');
                    }
                } else {
                    let (cleaned_body, removed) = clean_declaration_block(body);
                    total_removed += removed;
                    if !cleaned_body.trim().is_empty() {
                        out.push_str(selector);
                        out.push('{');
                        if removed > 0 {
                            out.push(' ');
                            out.push_str(&cleaned_body);
                            out.push(' ');
                        } else {
                            out.push_str(&cleaned_body);
                        }
                        out.push('}');
                    }
                }
                i = end_brace + 1;
                seg_start = i;
                continue;
            }
        }
        i += 1;
    }

    if seg_start < len {
        out.push_str(&css[seg_start..]);
    }
    (out, total_removed)
}

fn is_fixed_viewport_meta(tag: &str) -> bool {
    let is_viewport = meta_name_re()
        .captures(tag)
        .is_some_and(|c| c[1].trim().eq_ignore_ascii_case("viewport"));
    if !is_viewport {
        return false;
    }
    meta_content_re()
        .captures(tag)
        .is_some_and(|c| viewport_width_re().is_match(&c[1]))
}

pub fn drop_unsupported_layout(entries: &mut [Entry]) -> usize {
    let mut removed_count = 0usize;
    let rendition_re = rendition_layout_re();

    for (name, bytes, dir) in entries.iter_mut() {
        if *dir {
            continue;
        }
        if is_css_file(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let (cleaned, n) = strip_unsupported_layout_css(text, false);
                if n > 0 {
                    removed_count += n;
                    *bytes = cleaned.into_bytes();
                }
            }
        } else if html_cleanup::is_html_file(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let mut local_n = 0usize;
                let updated_styles =
                    apply_to_html_style_blocks_and_attrs(text, |css, is_inline| {
                        let (cleaned, n) = strip_unsupported_layout_css(css, is_inline);
                        local_n += n;
                        cleaned
                    });
                let mut vp_hits = 0usize;
                let updated = meta_tag_re()
                    .replace_all(&updated_styles, |c: &Captures| {
                        let tag = &c[0];
                        if is_fixed_viewport_meta(tag) {
                            vp_hits += 1;
                            String::new()
                        } else {
                            tag.to_owned()
                        }
                    })
                    .into_owned();
                local_n += vp_hits;
                if local_n > 0 {
                    removed_count += local_n;
                    *bytes = updated.into_bytes();
                }
            }
        } else if name.ends_with(".opf") {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let n = rendition_re.find_iter(text).count();
                if n > 0 {
                    removed_count += n;
                    let updated = rendition_re
                        .replace_all(text, "${1}reflowable${2}")
                        .into_owned();
                    *bytes = updated.into_bytes();
                }
            }
        }
    }

    removed_count
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnusedCssStats {
    pub rules_removed: usize,
    pub stylesheets_removed: usize,
}

fn script_tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)<script\b"#).unwrap())
}

fn html_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?s)<!--.*?-->"#).unwrap())
}

fn link_tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)<link\b[^>]*>"#).unwrap())
}

fn xml_stylesheet_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)<\?xml-stylesheet\b[^?]*\?>"#).unwrap())
}

fn rel_attr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)\brel\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap())
}

fn href_attr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)\bhref\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap())
}

fn css_import_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?i)@import\s+(?:url\(\s*(?:"([^"]+)"|'([^']+)'|([^)\s"']+))\s*\)|"([^"]+)"|'([^']+)')"#,
        )
        .unwrap()
    })
}

fn html_open_tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?s)<[A-Za-z][^>]*>"#).unwrap())
}

fn class_attr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?is)(?:^|[\s"'/])class\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap()
    })
}

fn id_attr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?is)(?:^|[\s"'/])(?:xml:)?id\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap()
    })
}

fn is_markup_for_css(name: &str) -> bool {
    html_cleanup::is_html_file(name) || name.to_ascii_lowercase().ends_with(".svg")
}

fn has_dynamic_script(entries: &[Entry]) -> bool {
    let script_re = script_tag_re();
    for (name, bytes, dir) in entries {
        if *dir {
            continue;
        }
        if name
            .rsplit('.')
            .next()
            .unwrap_or("")
            .eq_ignore_ascii_case("js")
        {
            return true;
        }
        if is_markup_for_css(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                if script_re.is_match(text) {
                    return true;
                }
            }
        }
    }
    false
}

fn is_external_css_ref(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return true;
    }
    let lower = trimmed.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("//")
        || lower.starts_with("data:")
}

fn capture_first_group<'a>(cap: &Captures<'a>, indices: &[usize]) -> Option<&'a str> {
    indices
        .iter()
        .find_map(|&idx| cap.get(idx).map(|m| m.as_str()))
}

fn strip_css_comments(css: &str) -> String {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;
    let mut quote: Option<u8> = None;

    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let Some(ch) = css[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        match quote {
            Some(q) => {
                out.push(b as char);
                if b == b'\\' && i + 1 < len {
                    i += 1;
                    let Some(ch) = css[i..].chars().next() else {
                        break;
                    };
                    out.push(ch);
                    i += ch.len_utf8();
                    continue;
                }
                if b == q {
                    quote = None;
                }
                i += 1;
            }
            None => {
                if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
                    if let Some(end_rel) = css[i + 2..].find("*/") {
                        out.push(' ');
                        i = i + 2 + end_rel + 2;
                        continue;
                    }
                    break;
                }
                if b == b'"' || b == b'\'' {
                    quote = Some(b);
                }
                out.push(b as char);
                i += 1;
            }
        }
    }
    out
}

fn collect_css_imports(
    base: &str,
    css: &str,
    referenced: &mut HashSet<String>,
    queue: &mut Vec<String>,
    all_css: &HashSet<String>,
    can_remove_files: &mut bool,
) {
    let clean = strip_css_comments(css);
    for cap in css_import_re().captures_iter(&clean) {
        let Some(raw) = capture_first_group(&cap, &[1, 2, 3, 4, 5]) else {
            continue;
        };
        if is_external_css_ref(raw) {
            continue;
        }
        match resources::resolve(base, raw) {
            Some(resolved) => {
                if all_css.contains(&resolved) && referenced.insert(resolved.clone()) {
                    queue.push(resolved);
                }
            }
            None => *can_remove_files = false,
        }
    }
}

fn find_matching_brace_safe(css: &str, open_idx: usize) -> Option<usize> {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let mut i = open_idx;

    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let ch = css[i..].chars().next()?;
            i += ch.len_utf8();
            continue;
        }
        match quote {
            Some(q) => {
                if b == b'\\' && i + 1 < len {
                    i += 1;
                    let ch = css[i..].chars().next()?;
                    i += ch.len_utf8();
                    continue;
                }
                if b == q {
                    quote = None;
                }
                i += 1;
            }
            None => {
                if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
                    if let Some(end_rel) = css[i + 2..].find("*/") {
                        i = i + 2 + end_rel + 2;
                        continue;
                    }
                    return None;
                }
                if b == b'"' || b == b'\'' {
                    quote = Some(b);
                } else if b == b'{' {
                    depth += 1;
                } else if b == b'}' {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(i);
                    }
                }
                i += 1;
            }
        }
    }
    None
}

fn split_leading_ws_and_comments(prelude: &str) -> (&str, &str) {
    let bytes = prelude.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            break;
        }
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            if let Some(end_rel) = prelude[i + 2..].find("*/") {
                i = i + 2 + end_rel + 2;
                continue;
            }
            return (prelude, "");
        }
        break;
    }
    (&prelude[..i], &prelude[i..])
}

fn split_selector_list(selectors: &str) -> Vec<&str> {
    let bytes = selectors.as_bytes();
    let len = bytes.len();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    let mut quote: Option<u8> = None;
    let mut paren = 0usize;
    let mut bracket = 0usize;

    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let Some(ch) = selectors[i..].chars().next() else {
                break;
            };
            i += ch.len_utf8();
            continue;
        }
        match quote {
            Some(q) => {
                if b == b'\\' && i + 1 < len {
                    i += 1;
                    let Some(ch) = selectors[i..].chars().next() else {
                        break;
                    };
                    i += ch.len_utf8();
                    continue;
                }
                if b == q {
                    quote = None;
                }
                i += 1;
            }
            None => {
                if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
                    if let Some(end_rel) = selectors[i + 2..].find("*/") {
                        i = i + 2 + end_rel + 2;
                        continue;
                    }
                    break;
                }
                match b {
                    b'"' | b'\'' => quote = Some(b),
                    b'(' => paren += 1,
                    b')' => paren = paren.saturating_sub(1),
                    b'[' => bracket += 1,
                    b']' => bracket = bracket.saturating_sub(1),
                    b',' if paren == 0 && bracket == 0 => {
                        out.push(&selectors[start..i]);
                        start = i + 1;
                    }
                    _ => {}
                }
                i += 1;
            }
        }
    }
    if start < len {
        out.push(&selectors[start..]);
    }
    out
}

fn is_css_ident_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_' || ch == '-' || ch >= '\u{80}'
}

fn is_css_ident_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch >= '\u{80}'
}

fn has_conservative_selector_syntax(sel: &str) -> bool {
    if sel.contains('\\') {
        return true;
    }
    let lower = sel.to_ascii_lowercase();
    lower.contains("[class")
        || lower.contains("[id")
        || lower.contains(":not(")
        || lower.contains(":is(")
        || lower.contains(":where(")
        || lower.contains(":has(")
}

fn selector_is_potentially_used(
    raw_sel: &str,
    used_classes: &HashSet<String>,
    used_ids: &HashSet<String>,
) -> bool {
    let clean = strip_css_comments(raw_sel);
    let sel = clean.trim();
    if sel.is_empty() {
        return false;
    }
    if has_conservative_selector_syntax(sel) {
        return true;
    }

    let bytes = sel.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut quote: Option<u8> = None;
    let mut bracket = 0usize;
    let mut paren = 0usize;

    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let Some(ch) = sel[i..].chars().next() else {
                break;
            };
            i += ch.len_utf8();
            continue;
        }
        match quote {
            Some(q) => {
                if b == q {
                    quote = None;
                }
                i += 1;
            }
            None => match b {
                b'"' | b'\'' => {
                    quote = Some(b);
                    i += 1;
                }
                b'[' => {
                    bracket += 1;
                    i += 1;
                }
                b']' => {
                    bracket = bracket.saturating_sub(1);
                    i += 1;
                }
                b'(' => {
                    paren += 1;
                    i += 1;
                }
                b')' => {
                    paren = paren.saturating_sub(1);
                    i += 1;
                }
                b'.' | b'#' if bracket == 0 && paren == 0 => {
                    let is_class = b == b'.';
                    let ident_start = i + 1;
                    let Some(first) = sel[ident_start..].chars().next() else {
                        i += 1;
                        continue;
                    };
                    if !is_css_ident_start(first) {
                        i += 1;
                        continue;
                    }
                    let mut end = ident_start + first.len_utf8();
                    while let Some(next_ch) = sel[end..].chars().next() {
                        if is_css_ident_char(next_ch) {
                            end += next_ch.len_utf8();
                        } else {
                            break;
                        }
                    }
                    let token = &sel[ident_start..end];
                    let present = if is_class {
                        used_classes.contains(token)
                    } else {
                        used_ids.contains(token)
                    };
                    if !present {
                        return false;
                    }
                    i = end;
                }
                _ => i += 1,
            },
        }
    }

    true
}

fn is_conditional_grouping_at_rule(header: &str) -> bool {
    let Some(after_at) = header.strip_prefix('@') else {
        return false;
    };
    let name: String = after_at
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect::<String>()
        .to_ascii_lowercase();
    matches!(
        name.as_str(),
        "media" | "supports" | "layer" | "container" | "scope" | "document" | "-moz-document"
    )
}

fn prune_unused_css_rules(
    css: &str,
    used_classes: &HashSet<String>,
    used_ids: &HashSet<String>,
) -> (String, usize) {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;
    let mut seg_start = 0usize;
    let mut quote: Option<u8> = None;
    let mut rules_removed = 0usize;

    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let Some(ch) = css[i..].chars().next() else {
                break;
            };
            i += ch.len_utf8();
            continue;
        }
        match quote {
            Some(q) => {
                if b == b'\\' && i + 1 < len {
                    i += 1;
                    let Some(ch) = css[i..].chars().next() else {
                        break;
                    };
                    i += ch.len_utf8();
                    continue;
                }
                if b == q {
                    quote = None;
                }
                i += 1;
            }
            None => {
                if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
                    if let Some(end_rel) = css[i + 2..].find("*/") {
                        i = i + 2 + end_rel + 2;
                        continue;
                    }
                    break;
                }
                if b == b'"' || b == b'\'' {
                    quote = Some(b);
                    i += 1;
                    continue;
                }
                if b == b';' {
                    out.push_str(&css[seg_start..=i]);
                    i += 1;
                    seg_start = i;
                    continue;
                }
                if b == b'{' {
                    if let Some(end_brace) = find_matching_brace_safe(css, i) {
                        let prelude = &css[seg_start..i];
                        let body = &css[i + 1..end_brace];
                        let (leading, sel_part) = split_leading_ws_and_comments(prelude);
                        let clean_header = strip_css_comments(sel_part);
                        let header_trim = clean_header.trim();

                        if header_trim.starts_with('@') {
                            if is_conditional_grouping_at_rule(header_trim) {
                                let (inner_out, inner_removed) =
                                    prune_unused_css_rules(body, used_classes, used_ids);
                                rules_removed += inner_removed;
                                if inner_removed > 0 {
                                    if !strip_css_comments(&inner_out).trim().is_empty() {
                                        out.push_str(prelude);
                                        out.push('{');
                                        out.push_str(&inner_out);
                                        out.push('}');
                                    }
                                } else {
                                    out.push_str(&css[seg_start..=end_brace]);
                                }
                            } else {
                                out.push_str(&css[seg_start..=end_brace]);
                            }
                        } else {
                            let selectors = split_selector_list(sel_part);
                            let mut kept = Vec::new();
                            let mut dropped_any = false;
                            for sel in selectors {
                                if selector_is_potentially_used(sel, used_classes, used_ids) {
                                    kept.push(sel.trim());
                                } else {
                                    dropped_any = true;
                                }
                            }
                            if !dropped_any {
                                out.push_str(&css[seg_start..=end_brace]);
                            } else if kept.is_empty() {
                                rules_removed += 1;
                            } else {
                                rules_removed += 1;
                                out.push_str(leading);
                                out.push_str(&kept.join(", "));
                                out.push_str(" {");
                                out.push_str(body);
                                out.push('}');
                            }
                        }

                        i = end_brace + 1;
                        seg_start = i;
                        continue;
                    }
                    // Unbalanced brace: emit remainder untouched to stay safe.
                    break;
                }
                i += 1;
            }
        }
    }

    if seg_start < len {
        out.push_str(&css[seg_start..]);
    }
    (out, rules_removed)
}

fn harvest_classes_and_ids(markup: &str, classes: &mut HashSet<String>, ids: &mut HashSet<String>) {
    let no_comments = html_comment_re().replace_all(markup, "");
    let no_styles = style_block_re().replace_all(&no_comments, "");
    let class_re = class_attr_re();
    let id_re = id_attr_re();

    for m in html_open_tag_re().find_iter(&no_styles) {
        let tag = m.as_str();
        for cap in class_re.captures_iter(tag) {
            if let Some(val) = capture_first_group(&cap, &[1, 2]) {
                for tok in val.split_whitespace() {
                    if !tok.is_empty() {
                        classes.insert(tok.to_owned());
                    }
                }
            }
        }
        for cap in id_re.captures_iter(tag) {
            if let Some(val) = capture_first_group(&cap, &[1, 2]) {
                let tok = val.trim();
                if !tok.is_empty() {
                    ids.insert(tok.to_owned());
                }
            }
        }
    }
}

/// Experimental, fail-closed cleanup of unreferenced `.css` stylesheets and unused
/// `.class` / `#id` CSS rules across stylesheets and HTML/SVG `<style>` blocks.
/// Returns immediately with zero changes if any `.js` file or `<script>` tag is present.
pub fn remove_unused_css(entries: &mut Vec<Entry>) -> Result<UnusedCssStats> {
    if has_dynamic_script(entries) {
        return Ok(UnusedCssStats::default());
    }

    let all_css: HashSet<String> = entries
        .iter()
        .filter(|(n, _, d)| !*d && is_css_file(n))
        .map(|(n, _, _)| n.clone())
        .collect();
    let mut stats = UnusedCssStats::default();
    let comment_re = html_comment_re();
    let style_re = style_block_re();

    if !all_css.is_empty() {
        let css_texts: std::collections::HashMap<String, String> = entries
            .iter()
            .filter(|(n, _, d)| !*d && all_css.contains(n))
            .filter_map(|(n, bytes, _)| {
                std::str::from_utf8(bytes)
                    .ok()
                    .map(|s| (n.clone(), s.to_owned()))
            })
            .collect();

        // Pass 1: discover stylesheets referenced by markup (<link>, <?xml-stylesheet?>, @import)
        let mut referenced = HashSet::new();
        let mut queue = Vec::new();
        let mut can_remove_files = true;
        let link_re = link_tag_re();
        let xml_ss_re = xml_stylesheet_re();
        let rel_re = rel_attr_re();
        let href_re = href_attr_re();

        for (name, bytes, dir) in entries.iter() {
            if *dir || !is_markup_for_css(name) {
                continue;
            }
            let Ok(text) = std::str::from_utf8(bytes) else {
                can_remove_files = false;
                continue;
            };
            let stripped = comment_re.replace_all(text, "");

            for m in link_re.find_iter(&stripped) {
                let tag = m.as_str();
                let is_ss = rel_re
                    .captures(tag)
                    .and_then(|c| capture_first_group(&c, &[1, 2]))
                    .is_some_and(|rel| {
                        rel.split_whitespace()
                            .any(|tok| tok.eq_ignore_ascii_case("stylesheet"))
                    });
                if !is_ss {
                    continue;
                }
                let Some(raw) = href_re
                    .captures(tag)
                    .and_then(|c| capture_first_group(&c, &[1, 2]))
                else {
                    can_remove_files = false;
                    continue;
                };
                if is_external_css_ref(raw) {
                    continue;
                }
                match resources::resolve(name, raw) {
                    Some(resolved) => {
                        if all_css.contains(&resolved) && referenced.insert(resolved.clone()) {
                            queue.push(resolved);
                        }
                    }
                    None => can_remove_files = false,
                }
            }

            for m in xml_ss_re.find_iter(&stripped) {
                let pi = m.as_str();
                let Some(raw) = href_re
                    .captures(pi)
                    .and_then(|c| capture_first_group(&c, &[1, 2]))
                else {
                    continue;
                };
                if is_external_css_ref(raw) {
                    continue;
                }
                match resources::resolve(name, raw) {
                    Some(resolved) => {
                        if all_css.contains(&resolved) && referenced.insert(resolved.clone()) {
                            queue.push(resolved);
                        }
                    }
                    None => can_remove_files = false,
                }
            }

            for cap in style_re.captures_iter(&stripped) {
                collect_css_imports(
                    name,
                    &cap[2],
                    &mut referenced,
                    &mut queue,
                    &all_css,
                    &mut can_remove_files,
                );
            }
        }

        while let Some(css_path) = queue.pop() {
            if let Some(css_text) = css_texts.get(&css_path) {
                collect_css_imports(
                    &css_path,
                    css_text,
                    &mut referenced,
                    &mut queue,
                    &all_css,
                    &mut can_remove_files,
                );
            }
        }

        if can_remove_files {
            let removed_css: HashSet<String> = all_css.difference(&referenced).cloned().collect();
            if !removed_css.is_empty() {
                stats.stylesheets_removed = removed_css.len();
                entries.retain(|(n, _, _)| !removed_css.contains(n));
                resources::remove_opf_items(entries, &removed_css)?;
            }
        }
    }

    // Pass 2: harvest used class/id tokens and prune demonstrably unused CSS selector rules
    let mut used_classes = HashSet::new();
    let mut used_ids = HashSet::new();
    for (name, bytes, dir) in entries.iter() {
        if *dir || !is_markup_for_css(name) {
            continue;
        }
        if let Ok(text) = std::str::from_utf8(bytes) {
            harvest_classes_and_ids(text, &mut used_classes, &mut used_ids);
        }
    }

    for (name, bytes, dir) in entries.iter_mut() {
        if *dir {
            continue;
        }
        if is_css_file(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let (cleaned, removed) = prune_unused_css_rules(text, &used_classes, &used_ids);
                if removed > 0 {
                    stats.rules_removed += removed;
                    *bytes = cleaned.into_bytes();
                }
            }
        } else if is_markup_for_css(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let mut local_removed = 0usize;
                let updated = style_re
                    .replace_all(text, |c: &Captures| {
                        let (cleaned, n) = prune_unused_css_rules(&c[2], &used_classes, &used_ids);
                        local_removed += n;
                        format!("{}{}{}", &c[1], cleaned, &c[3])
                    })
                    .into_owned();
                if local_removed > 0 {
                    stats.rules_removed += local_removed;
                    *bytes = updated.into_bytes();
                }
            }
        }
    }

    Ok(stats)
}

