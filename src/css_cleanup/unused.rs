use super::{
    scanner::{
        find_matching_brace, is_css_ident_char, is_css_ident_start, skip_css_comment,
        skip_quoted_string, split_leading_ws_and_comments, split_selector_list, strip_css_comments,
    },
    shared::{
        decode_xml_entities_basic, find_pi_end, find_tag_spans_ci, for_each_style_block,
        for_each_tag_attr_raw, is_css_file, is_dynamic_script_ext, is_markup_for_css,
        skip_markup_ignored, skip_markup_ignored_or_pi, skip_raw_tag_end, transform_style_blocks,
    },
};
use crate::{html_cleanup, resources, types::Entry};
use anyhow::Result;
use std::collections::{HashMap, HashSet};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnusedCssStats {
    pub rules_removed: usize,
    pub stylesheets_removed: usize,
}

fn strip_comments_and_cdata(markup: &str) -> String {
    if !markup.contains("<!--") && !markup.contains("<![CDATA[") {
        return markup.to_owned();
    }
    let bytes = markup.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut last = 0usize;
    let mut i = 0usize;
    while i < len {
        if bytes[i] == b'<' {
            if let Some(next) = skip_markup_ignored(markup, i) {
                out.push_str(&markup[last..i]);
                i = next;
                last = next;
                continue;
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

fn find_xml_stylesheet_pi_spans(markup: &str) -> Vec<(usize, usize)> {
    let bytes = markup.as_bytes();
    let len = bytes.len();
    let mut spans = Vec::new();
    let mut i = 0usize;
    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if let Some(next) = skip_markup_ignored(markup, i) {
            i = next;
            continue;
        }
        let prefix = b"<?xml-stylesheet";
        if i + prefix.len() < len
            && bytes[i..i + prefix.len()].eq_ignore_ascii_case(prefix)
            && bytes[i + prefix.len()].is_ascii_whitespace()
        {
            if let Some(pi_end) = find_pi_end(markup, i + prefix.len()) {
                spans.push((i, pi_end));
                i = pi_end;
                continue;
            }
            break;
        }
        i += 1;
    }
    spans
}

fn css_import_url_target(css: &str, start: usize) -> Option<(usize, usize, usize)> {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut p = start;
    while p < len && bytes[p].is_ascii_whitespace() {
        p += 1;
    }
    if p < len && (bytes[p] == b'"' || bytes[p] == b'\'') {
        let quote = bytes[p];
        let val_start = p + 1;
        let end_after = skip_quoted_string(css, p)?;
        let val_end = if end_after > val_start && bytes[end_after - 1] == quote {
            end_after - 1
        } else {
            end_after
        };
        return Some((val_start, val_end, end_after));
    }
    if p + 4 <= len && bytes[p..p + 4].eq_ignore_ascii_case(b"url(") {
        let mut q = p + 4;
        while q < len && bytes[q].is_ascii_whitespace() {
            q += 1;
        }
        if q < len && (bytes[q] == b'"' || bytes[q] == b'\'') {
            let quote = bytes[q];
            let val_start = q + 1;
            let end_after = skip_quoted_string(css, q)?;
            let val_end = if end_after > val_start && bytes[end_after - 1] == quote {
                end_after - 1
            } else {
                end_after
            };
            return Some((val_start, val_end, end_after));
        }
        let val_start = q;
        while q < len && !bytes[q].is_ascii_whitespace() && bytes[q] != b')' {
            q += 1;
        }
        if val_start < q {
            return Some((val_start, q, q));
        }
    }
    None
}

fn markup_has_script_tag(markup: &str) -> bool {
    let bytes = markup.as_bytes();
    let len = bytes.len();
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
        if html_cleanup::starts_with_tag_ci(rest, "script") {
            return true;
        }
        if html_cleanup::starts_with_tag_ci(rest, "style") {
            if let Some(next) = skip_raw_tag_end(markup, i, "style") {
                i = next;
                continue;
            }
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
    false
}

pub(crate) fn has_dynamic_script(entries: &[Entry]) -> bool {
    for (name, bytes, dir) in entries {
        if *dir {
            continue;
        }
        if is_dynamic_script_ext(name) {
            return true;
        }
        if is_markup_for_css(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                if markup_has_script_tag(text) {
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

fn record_css_ref(
    base: &str,
    raw: &str,
    all_css: &HashSet<String>,
    referenced: &mut HashSet<String>,
    queue: &mut Vec<String>,
    can_remove_files: &mut bool,
) {
    if is_external_css_ref(raw) {
        return;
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

fn collect_css_imports(
    base: &str,
    css: &str,
    referenced: &mut HashSet<String>,
    queue: &mut Vec<String>,
    all_css: &HashSet<String>,
    can_remove_files: &mut bool,
) {
    let clean = strip_css_comments(css);
    let bytes = clean.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let Some(ch) = clean[i..].chars().next() else {
                break;
            };
            i += ch.len_utf8();
            continue;
        }
        if b == b'"' || b == b'\'' {
            i = skip_quoted_string(&clean, i).unwrap_or(len);
            continue;
        }
        if b == b'@'
            && i + 7 <= len
            && bytes[i..i + 7].eq_ignore_ascii_case(b"@import")
            && bytes
                .get(i + 7)
                .is_some_and(|c| c.is_ascii_whitespace() || matches!(c, b'"' | b'\''))
        {
            if let Some((vs, ve, next)) = css_import_url_target(&clean, i + 7) {
                let raw = &clean[vs..ve];
                if !raw.is_empty() {
                    record_css_ref(base, raw, all_css, referenced, queue, can_remove_files);
                }
                i = next;
                continue;
            }
        }
        i += 1;
    }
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
        if b == b'"' || b == b'\'' {
            if let Some(end) = skip_quoted_string(sel, i) {
                i = end;
                continue;
            }
            return true;
        }
        match b {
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

const MAX_CSS_NESTING_DEPTH: usize = 128;

fn prune_unused_css_rules(
    css: &str,
    used_classes: &HashSet<String>,
    used_ids: &HashSet<String>,
) -> (String, usize) {
    prune_unused_css_rules_depth(css, used_classes, used_ids, 0)
}

fn prune_unused_css_rules_depth(
    css: &str,
    used_classes: &HashSet<String>,
    used_ids: &HashSet<String>,
    depth: usize,
) -> (String, usize) {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;
    let mut seg_start = 0usize;
    let mut rules_removed = 0usize;
    let mut paren = 0usize;
    let mut bracket = 0usize;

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
        match b {
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b'[' => bracket += 1,
            b']' => bracket = bracket.saturating_sub(1),
            b';' if paren == 0 && bracket == 0 => {
                out.push_str(&css[seg_start..=i]);
                i += 1;
                seg_start = i;
                continue;
            }
            b'{' if paren == 0 && bracket == 0 => {
                if let Some(end_brace) = find_matching_brace(css, i) {
                    let prelude = &css[seg_start..i];
                    let body = &css[i + 1..end_brace];
                    let (leading, sel_part) = split_leading_ws_and_comments(prelude);
                    let clean_header = strip_css_comments(sel_part);
                    let header_trim = clean_header.trim();

                    if header_trim.starts_with('@') {
                        if is_conditional_grouping_at_rule(header_trim)
                            && depth < MAX_CSS_NESTING_DEPTH
                        {
                            let (inner_out, inner_removed) = prune_unused_css_rules_depth(
                                body,
                                used_classes,
                                used_ids,
                                depth + 1,
                            );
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
            _ => {}
        }
        i += 1;
    }

    if seg_start < len {
        out.push_str(&css[seg_start..]);
    }
    (out, rules_removed)
}

fn harvest_classes_and_ids(markup: &str, classes: &mut HashSet<String>, ids: &mut HashSet<String>) {
    let no_comments = strip_comments_and_cdata(markup);
    let no_styles = transform_style_blocks(&no_comments, |_| String::new());
    let bytes = no_styles.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i < len {
        if bytes[i] == b'<' && bytes.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic()) {
            if let Some(tag_end) = html_cleanup::find_tag_end(&no_styles, i + 1) {
                let tag = &no_styles[i..=tag_end];
                for_each_tag_attr_raw(tag, |name, val| {
                    if name.eq_ignore_ascii_case("class") {
                        let decoded = decode_xml_entities_basic(val);
                        for tok in decoded.split_whitespace() {
                            if !tok.is_empty() {
                                classes.insert(tok.to_owned());
                            }
                        }
                    } else if name.eq_ignore_ascii_case("id") || name.eq_ignore_ascii_case("xml:id")
                    {
                        let decoded = decode_xml_entities_basic(val);
                        let tok = decoded.trim();
                        if !tok.is_empty() {
                            ids.insert(tok.to_owned());
                        }
                    }
                });
                i = tag_end + 1;
                continue;
            } else {
                break;
            }
        }
        i += 1;
    }
}

/// Experimental, fail-closed cleanup of unreferenced `.css` stylesheets and unused
/// `.class` / `#id` CSS rules across stylesheets and HTML/SVG `<style>` blocks.
/// Returns immediately with zero changes if any `.js`/`.json`/`.dtbook` file or `<script>` tag is present.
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

    if !all_css.is_empty() {
        let mut can_remove_files = true;
        let mut css_texts: HashMap<String, String> = HashMap::new();
        for (n, bytes, d) in entries.iter() {
            if *d || !all_css.contains(n) {
                continue;
            }
            if let Ok(text) = std::str::from_utf8(bytes) {
                css_texts.insert(n.clone(), text.to_owned());
            } else {
                // Fail closed: an unreadable stylesheet may contain @import references.
                can_remove_files = false;
            }
        }

        // Pass 1: discover stylesheets referenced by markup (<link>, <?xml-stylesheet?>, @import)
        let mut referenced = HashSet::new();
        let mut queue = Vec::new();

        for (name, bytes, dir) in entries.iter() {
            if *dir {
                continue;
            }
            let is_markup = is_markup_for_css(name);
            let is_xml = !is_markup && name.to_ascii_lowercase().ends_with(".xml");
            if !is_markup && !is_xml {
                continue;
            }
            let Ok(text) = std::str::from_utf8(bytes) else {
                can_remove_files = false;
                continue;
            };
            let stripped = strip_comments_and_cdata(text);

            if is_xml {
                for (start, end) in find_xml_stylesheet_pi_spans(&stripped) {
                    let pi = &stripped[start..end];
                    let mut href_val = None;
                    for_each_tag_attr_raw(pi, |attr_name, val| {
                        if attr_name.eq_ignore_ascii_case("href") && href_val.is_none() {
                            href_val = Some(val.to_owned());
                        }
                    });
                    if let Some(raw) = href_val {
                        let decoded = decode_xml_entities_basic(&raw);
                        record_css_ref(
                            name,
                            &decoded,
                            &all_css,
                            &mut referenced,
                            &mut queue,
                            &mut can_remove_files,
                        );
                    }
                }
                continue;
            }

            for (start, end) in find_tag_spans_ci(&stripped, "link") {
                let tag = &stripped[start..end];
                let mut rel_val = None;
                let mut href_val = None;
                for_each_tag_attr_raw(tag, |attr_name, val| {
                    if attr_name.eq_ignore_ascii_case("rel") && rel_val.is_none() {
                        rel_val = Some(val.to_owned());
                    } else if attr_name.eq_ignore_ascii_case("href") && href_val.is_none() {
                        href_val = Some(val.to_owned());
                    }
                });
                let is_ss = rel_val.is_some_and(|rel| {
                    rel.split_whitespace()
                        .any(|tok| tok.eq_ignore_ascii_case("stylesheet"))
                });
                if !is_ss {
                    continue;
                }
                if let Some(raw) = href_val {
                    let decoded = decode_xml_entities_basic(&raw);
                    record_css_ref(
                        name,
                        &decoded,
                        &all_css,
                        &mut referenced,
                        &mut queue,
                        &mut can_remove_files,
                    );
                } else {
                    can_remove_files = false;
                }
            }

            for (start, end) in find_xml_stylesheet_pi_spans(&stripped) {
                let pi = &stripped[start..end];
                let mut href_val = None;
                for_each_tag_attr_raw(pi, |attr_name, val| {
                    if attr_name.eq_ignore_ascii_case("href") && href_val.is_none() {
                        href_val = Some(val.to_owned());
                    }
                });
                if let Some(raw) = href_val {
                    let decoded = decode_xml_entities_basic(&raw);
                    record_css_ref(
                        name,
                        &decoded,
                        &all_css,
                        &mut referenced,
                        &mut queue,
                        &mut can_remove_files,
                    );
                }
            }

            for_each_style_block(&stripped, |css| {
                collect_css_imports(
                    name,
                    css,
                    &mut referenced,
                    &mut queue,
                    &all_css,
                    &mut can_remove_files,
                );
            });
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
                resources::remove_opf_items(entries, &removed_css)?;
                stats.stylesheets_removed = removed_css.len();
                entries.retain(|(n, _, _)| !removed_css.contains(n));
            }
        }
    }

    // Pass 2: harvest used class/id tokens and prune demonstrably unused CSS selector rules
    let mut used_classes = HashSet::new();
    let mut used_ids = HashSet::new();
    let mut non_utf8_markup = false;
    for (name, bytes, dir) in entries.iter() {
        if *dir || !is_markup_for_css(name) {
            continue;
        }
        if let Ok(text) = std::str::from_utf8(bytes) {
            harvest_classes_and_ids(text, &mut used_classes, &mut used_ids);
        } else {
            non_utf8_markup = true;
        }
    }
    if non_utf8_markup {
        return Ok(stats);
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
                let updated = transform_style_blocks(text, |css| {
                    let (cleaned, n) = prune_unused_css_rules(css, &used_classes, &used_ids);
                    local_removed += n;
                    cleaned
                });
                if local_removed > 0 {
                    stats.rules_removed += local_removed;
                    *bytes = updated.into_bytes();
                }
            }
        }
    }

    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::transform_style_blocks;

    #[test]
    fn transform_style_blocks_skips_self_closing_script_and_style() {
        let html = r#"<html><head><script src="a.js"/><style/><style>.used{color:red}</style></head></html>"#;
        let mut seen = Vec::new();
        let out = transform_style_blocks(html, |css| {
            seen.push(css.to_owned());
            ".kept{color:red}".to_owned()
        });
        assert_eq!(seen, vec![".used{color:red}"]);
        assert_eq!(
            out,
            r#"<html><head><script src="a.js"/><style/><style>.kept{color:red}</style></head></html>"#
        );
    }
}
