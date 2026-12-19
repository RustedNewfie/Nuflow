use super::shared::{is_css_file, style_block_re};
use crate::{html_cleanup, resources, types::Entry};
use anyhow::Result;
use regex::{Captures, Regex};
use std::{collections::HashSet, sync::OnceLock};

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
