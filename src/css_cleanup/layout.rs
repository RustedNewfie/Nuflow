use super::{
    scanner::{find_matching_brace, skip_css_comment, skip_quoted_string, strip_css_comments},
    shared::{
        apply_to_html_style_blocks_and_attrs, for_each_tag_attr_raw, is_css_file,
        replace_html_tags_outside_raw,
    },
};
use crate::{resources, types::Entry};
use regex::Regex;
use std::sync::OnceLock;

fn viewport_width_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)(?:^|[\s,;])width\s*=\s*\d+"#).unwrap())
}

fn rewrite_rendition_layout(opf: &str) -> (String, usize) {
    let bytes = opf.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut last = 0usize;
    let mut i = 0usize;
    let mut count = 0usize;

    while i < len {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if let Some(next) = super::shared::skip_markup_ignored_or_pi(opf, i) {
            i = next;
            continue;
        }
        let rest = &opf[i..];
        let mut is_meta = crate::html_cleanup::starts_with_tag_ci(rest, "meta");
        let mut tag_name_len = 4usize;
        if !is_meta {
            let rb = rest.as_bytes();
            let mut colon = 1usize;
            while colon < rb.len()
                && colon < 21
                && (rb[colon].is_ascii_alphanumeric() || rb[colon] == b'_' || rb[colon] == b'-')
            {
                colon += 1;
            }
            if colon > 1
                && colon < rb.len()
                && rb[colon] == b':'
                && rb.len() > colon + 5
                && rb[colon + 1..colon + 5].eq_ignore_ascii_case(b"meta")
                && matches!(rb[colon + 5], b' ' | b'\t' | b'\n' | b'\r' | b'/' | b'>')
            {
                is_meta = true;
                tag_name_len = colon + 4;
            }
        }
        if is_meta {
            if let Some(open_end) = crate::html_cleanup::find_tag_end(opf, i + 1 + tag_name_len) {
                let open_tag = &opf[i..=open_end];
                let mut is_rendition_layout = false;
                for_each_tag_attr_raw(open_tag, |name, val| {
                    if name.eq_ignore_ascii_case("property")
                        && val.trim().eq_ignore_ascii_case("rendition:layout")
                    {
                        is_rendition_layout = true;
                    }
                });
                if !open_tag.trim_end().ends_with("/>") && is_rendition_layout {
                    let inner_start = open_end + 1;
                    if let Some(close_rel) = opf[inner_start..].find('<') {
                        let inner_end = inner_start + close_rel;
                        let inner = &opf[inner_start..inner_end];
                        if inner.trim().eq_ignore_ascii_case("pre-paginated") {
                            if let Some(end_tag_end) =
                                crate::html_cleanup::find_tag_end(opf, inner_end + 1)
                            {
                                let close_tag = &opf[inner_end..=end_tag_end];
                                let close_trimmed = close_tag
                                    .trim_start_matches("</")
                                    .trim_end_matches('>')
                                    .trim();
                                if close_trimmed.eq_ignore_ascii_case("meta")
                                    || close_trimmed
                                        .split(':')
                                        .next_back()
                                        .is_some_and(|s| s.eq_ignore_ascii_case("meta"))
                                {
                                    out.push_str(&opf[last..inner_start]);
                                    out.push_str("reflowable");
                                    last = inner_end;
                                    i = end_tag_end + 1;
                                    count += 1;
                                    continue;
                                }
                            }
                        }
                    }
                }
                i = open_end + 1;
                continue;
            } else {
                break;
            }
        }
        i += 1;
    }

    if count == 0 {
        return (opf.to_owned(), 0);
    }
    out.push_str(&opf[last..]);
    (out, count)
}

pub(super) fn split_declarations(decls: &str) -> Vec<&str> {
    let bytes = decls.as_bytes();
    let len = bytes.len();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    let mut paren = 0usize;
    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let Some(ch) = decls[i..].chars().next() else {
                break;
            };
            i += ch.len_utf8();
            continue;
        }
        if b == b'"' || b == b'\'' {
            if let Some(end) = skip_quoted_string(decls, i) {
                i = end;
                continue;
            }
            break;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            if let Some(end) = skip_css_comment(decls, i) {
                i = end;
                continue;
            }
            break;
        }
        match b {
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b';' if paren == 0 => {
                out.push(&decls[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if start < len {
        out.push(&decls[start..]);
    }
    out
}

fn normalize_decl_value(val: &str) -> String {
    let stripped = strip_css_comments(val);
    stripped
        .split('!')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}

fn is_fixed_position_decl(prop: &str, val: &str) -> bool {
    if prop != "position" {
        return false;
    }
    matches!(
        normalize_decl_value(val).as_str(),
        "fixed" | "absolute" | "sticky"
    )
}

fn is_unsupported_layout_decl(prop: &str, val: &str, has_fixed_position: bool) -> bool {
    let clean_val = normalize_decl_value(val);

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

fn is_important_decl(val: &str) -> bool {
    let stripped = strip_css_comments(val);
    let mut parts = stripped.rsplit('!');
    let Some(after_bang) = parts.next() else {
        return false;
    };
    parts.next().is_some() && after_bang.trim().eq_ignore_ascii_case("important")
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
            let clean_prop = strip_css_comments(prop).trim().to_ascii_lowercase();
            let clean_val = strip_css_comments(val).trim().to_ascii_lowercase();
            Some((trimmed, clean_prop, clean_val))
        })
        .collect();

    let mut effective_fixed_pos = false;
    let mut effective_pos_important = false;
    for (_, prop, val) in &parsed {
        if prop == "position" {
            let imp = is_important_decl(val);
            if imp || !effective_pos_important {
                effective_pos_important = imp;
                effective_fixed_pos = is_fixed_position_decl(prop, val);
            }
        }
    }

    let mut kept = Vec::new();
    let mut removed = 0usize;
    for (raw, prop, val) in parsed {
        if is_unsupported_layout_decl(&prop, &val, effective_fixed_pos) {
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

fn has_unescaped_brace(css: &str) -> bool {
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
        if b == b'{' {
            return true;
        }
        i += 1;
    }
    false
}

const MAX_CSS_NESTING_DEPTH: usize = 128;

/// Remove fixed, flex, and grid CSS rules from stylesheets or inline style strings.
/// Leaves normal typography, chapters, body text, and TOC untouched.
pub fn strip_unsupported_layout_css(css: &str, is_inline: bool) -> (String, usize) {
    strip_unsupported_layout_css_depth(css, is_inline, 0)
}

fn strip_unsupported_layout_css_depth(css: &str, is_inline: bool, depth: usize) -> (String, usize) {
    if is_inline {
        return clean_declaration_block(css);
    }

    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;
    let mut seg_start = 0usize;
    let mut total_removed = 0usize;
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
                seg_start = i + 1;
            }
            b'{' if paren == 0 && bracket == 0 => {
                let selector = &css[seg_start..i];
                if let Some(end_brace) = find_matching_brace(css, i) {
                    let body = &css[i + 1..end_brace];
                    // At-rules like @media { ... } contain nested rules rather than declarations
                    if has_unescaped_brace(body) {
                        if depth >= MAX_CSS_NESTING_DEPTH {
                            out.push_str(&css[seg_start..=end_brace]);
                        } else {
                            let (inner_cleaned, inner_removed) =
                                strip_unsupported_layout_css_depth(body, false, depth + 1);
                            total_removed += inner_removed;
                            if !strip_css_comments(&inner_cleaned).trim().is_empty() {
                                out.push_str(selector);
                                out.push('{');
                                out.push_str(&inner_cleaned);
                                out.push('}');
                            }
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
                // Unbalanced brace: fail closed and preserve the remainder verbatim.
                out.push_str(&css[seg_start..]);
                seg_start = len;
                break;
            }
            _ => {}
        }
        i += 1;
    }

    if seg_start < len {
        out.push_str(&css[seg_start..]);
    }
    (out, total_removed)
}

fn is_fixed_viewport_meta(tag: &str) -> bool {
    let mut is_viewport = false;
    let mut has_width = false;
    for_each_tag_attr_raw(tag, |name, val| {
        if name.eq_ignore_ascii_case("name") && val.trim().eq_ignore_ascii_case("viewport") {
            is_viewport = true;
        } else if name.eq_ignore_ascii_case("content") && viewport_width_re().is_match(val) {
            has_width = true;
        }
    });
    is_viewport && has_width
}

pub fn drop_unsupported_layout(entries: &mut [Entry]) -> usize {
    let mut removed_count = 0usize;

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
        } else if super::shared::is_markup_for_css(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let mut local_n = 0usize;
                let updated_styles =
                    apply_to_html_style_blocks_and_attrs(text, |css, is_inline| {
                        let (cleaned, n) = strip_unsupported_layout_css(css, is_inline);
                        local_n += n;
                        cleaned
                    });
                let mut vp_hits = 0usize;
                let updated = replace_html_tags_outside_raw(&updated_styles, "meta", |tag| {
                    if is_fixed_viewport_meta(tag) {
                        vp_hits += 1;
                        String::new()
                    } else {
                        tag.to_owned()
                    }
                });
                local_n += vp_hits;
                if local_n > 0 {
                    removed_count += local_n;
                    *bytes = updated.into_bytes();
                }
            }
        } else if resources::is_opf_file(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let (out, local_n) = rewrite_rendition_layout(text);
                if local_n > 0 {
                    removed_count += local_n;
                    *bytes = out.into_bytes();
                }
            }
        }
    }

    removed_count
}

#[cfg(test)]
mod tests {
    use super::{rewrite_rendition_layout, strip_unsupported_layout_css, MAX_CSS_NESTING_DEPTH};

    #[test]
    fn r01_multibyte_utf8_after_rendition_layout_does_not_panic() {
        let opf = r#"<meta property="rendition:layout">pre-paginated</meta>ééééééé"#;
        let (out, count) = rewrite_rendition_layout(opf);
        assert_eq!(count, 1);
        assert!(out.contains("reflowable</meta>"), "{out}");

        let non_closing = r#"<meta property="rendition:layout">pre-paginated<ééééééé"#;
        let (out2, count2) = rewrite_rendition_layout(non_closing);
        assert_eq!(count2, 0);
        assert_eq!(out2, non_closing);
    }

    #[test]
    fn utf8_tag_with_later_colon_does_not_panic_in_rendition_layout() {
        let opf =
            r#"<ééé title="a:b"><opf:meta property="rendition:layout">pre-paginated</opf:meta>"#;
        let (out, count) = rewrite_rendition_layout(opf);
        assert_eq!(count, 1);
        assert!(out.contains("reflowable</opf:meta>"), "{out}");

        let bad_ns = r#"<é:meta property="rendition:layout">pre-paginated</é:meta>"#;
        let (out2, count2) = rewrite_rendition_layout(bad_ns);
        assert_eq!(count2, 0);
        assert_eq!(out2, bad_ns);
    }

    #[test]
    fn deep_css_nesting_respects_depth_limit_and_stays_safe() {
        let depth = MAX_CSS_NESTING_DEPTH + 40;
        let mut css = String::new();
        for _ in 0..depth {
            css.push_str("@media all { ");
        }
        css.push_str(".a { position: fixed; color: red; }");
        for _ in 0..depth {
            css.push('}');
        }
        let (out, removed) = strip_unsupported_layout_css(&css, false);
        assert_eq!(removed, 0);
        assert!(out.contains("position: fixed"), "{out}");
    }
}
