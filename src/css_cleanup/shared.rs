use regex::{Captures, Regex};
use std::sync::OnceLock;

pub fn is_css_file(path: &str) -> bool {
    path.rsplit('.')
        .next()
        .unwrap_or("")
        .eq_ignore_ascii_case("css")
}

pub(super) fn style_block_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)(<style\b[^>]*>)(.*?)(</style>)"#).unwrap())
}

pub(super) fn style_attr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)(\sstyle\s*=\s*)(?:"([^"]*)"|'([^']*)')"#).unwrap())
}

pub(super) fn find_matching_brace(bytes: &[u8], open_idx: usize) -> Option<usize> {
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

pub(super) fn apply_to_html_style_blocks_and_attrs<F>(html: &str, mut transform: F) -> String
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
