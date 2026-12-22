use crate::html_cleanup;
use regex::{Captures, Regex};
use std::sync::OnceLock;

pub fn is_css_file(path: &str) -> bool {
    path.rsplit('.')
        .next()
        .unwrap_or("")
        .eq_ignore_ascii_case("css")
}

pub(super) fn is_markup_for_css(name: &str) -> bool {
    html_cleanup::is_html_file(name) || name.to_ascii_lowercase().ends_with(".svg")
}

pub(super) fn style_block_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)(<style\b[^>]*>)(.*?)(</style>)"#).unwrap())
}

pub(super) fn style_attr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)(\sstyle\s*=\s*)(?:"([^"]*)"|'([^']*)')"#).unwrap())
}

pub(super) fn apply_to_html_style_blocks_and_attrs<F>(html: &str, mut transform: F) -> String
where
    F: FnMut(&str, bool) -> String,
{
    let attr_re = style_attr_re();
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
        let rest = &html[i..];

        if rest.starts_with("<!--") {
            i = rest
                .get(4..)
                .and_then(|s| s.find("-->"))
                .map(|rel| i + 4 + rel + 3)
                .unwrap_or(len);
            continue;
        }
        if rest.starts_with("<![CDATA[") {
            i = rest
                .get(9..)
                .and_then(|s| s.find("]]>"))
                .map(|rel| i + 9 + rel + 3)
                .unwrap_or(len);
            continue;
        }
        if html_cleanup::starts_with_tag_ci(rest, "script") {
            if let Some(tag_end) = html_cleanup::find_tag_end(html, i + 7) {
                if html[i..=tag_end].trim_end().ends_with("/>") {
                    i = tag_end + 1;
                } else {
                    i = html_cleanup::find_closing_tag_ci(rest, "script")
                        .map(|rel| i + rel)
                        .unwrap_or(len);
                }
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
                if attr_re.is_match(tag) {
                    let updated_tag = attr_re
                        .replace_all(tag, |c: &Captures| {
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
                        .into_owned();
                    out.push_str(&html[last_copy..i]);
                    out.push_str(&updated_tag);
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
        let rest = &html[i..];

        if rest.starts_with("<!--") {
            i = rest
                .get(4..)
                .and_then(|s| s.find("-->"))
                .map(|rel| i + 4 + rel + 3)
                .unwrap_or(len);
            continue;
        }
        if rest.starts_with("<![CDATA[") {
            i = rest
                .get(9..)
                .and_then(|s| s.find("]]>"))
                .map(|rel| i + 9 + rel + 3)
                .unwrap_or(len);
            continue;
        }
        if html_cleanup::starts_with_tag_ci(rest, "script") {
            if let Some(tag_end) = html_cleanup::find_tag_end(html, i + 7) {
                if html[i..=tag_end].trim_end().ends_with("/>") {
                    i = tag_end + 1;
                } else {
                    i = html_cleanup::find_closing_tag_ci(rest, "script")
                        .map(|rel| i + rel)
                        .unwrap_or(len);
                }
                continue;
            }
        }
        if html_cleanup::starts_with_tag_ci(rest, "style") {
            if let Some(tag_end) = html_cleanup::find_tag_end(html, i + 6) {
                if html[i..=tag_end].trim_end().ends_with("/>") {
                    i = tag_end + 1;
                } else {
                    i = html_cleanup::find_closing_tag_ci(rest, "style")
                        .map(|rel| i + rel)
                        .unwrap_or(len);
                }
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
