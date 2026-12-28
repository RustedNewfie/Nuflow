pub(crate) fn skip_css_comment(css: &str, start: usize) -> Option<usize> {
    css[start + 2..]
        .find("*/")
        .map(|end_rel| start + 2 + end_rel + 2)
}

pub(crate) fn skip_quoted_string(css: &str, start: usize) -> Option<usize> {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let quote = *bytes.get(start)?;
    if quote != b'"' && quote != b'\'' {
        return None;
    }
    let mut i = start + 1;
    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let ch = css[i..].chars().next()?;
            i += ch.len_utf8();
            continue;
        }
        if b == b'\\' && i + 1 < len {
            i += 1;
            let ch = css[i..].chars().next()?;
            i += ch.len_utf8();
            continue;
        }
        if b == quote {
            return Some(i + 1);
        }
        i += 1;
    }
    None
}

/// Remove CSS `/* ... */` comments while preserving quoted strings (including escapes)
/// and replacing each comment with a single space so adjacent tokens never merge.
pub(crate) fn strip_css_comments(css: &str) -> String {
    let bytes = css.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0usize;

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
        if b == b'"' || b == b'\'' {
            if let Some(end) = skip_quoted_string(css, i) {
                out.push_str(&css[i..end]);
                i = end;
                continue;
            }
            out.push_str(&css[i..]);
            break;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            if let Some(end) = skip_css_comment(css, i) {
                out.push(' ');
                i = end;
                continue;
            }
            out.push_str(&css[i..]);
            break;
        }
        out.push(b as char);
        i += 1;
    }
    out
}

/// Find the byte index of the `}` matching the `{` at `open_idx`,
/// skipping CSS comments and backslash-escaped quoted strings safely across UTF-8.
pub(crate) fn find_matching_brace(css: &str, open_idx: usize) -> Option<usize> {
    let bytes = css.as_bytes();
    if bytes.get(open_idx) != Some(&b'{') {
        return None;
    }
    let len = bytes.len();
    let mut depth = 0usize;
    let mut i = open_idx;

    while i < len {
        let b = bytes[i];
        if b >= 0x80 {
            let ch = css[i..].chars().next()?;
            i += ch.len_utf8();
            continue;
        }
        if b == b'"' || b == b'\'' {
            i = skip_quoted_string(css, i)?;
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i = skip_css_comment(css, i)?;
            continue;
        }
        if b == b'{' {
            depth += 1;
        } else if b == b'}' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

pub(super) fn split_leading_ws_and_comments(prelude: &str) -> (&str, &str) {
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
            if let Some(end) = skip_css_comment(prelude, i) {
                i = end;
                continue;
            }
            return (prelude, "");
        }
        break;
    }
    (&prelude[..i], &prelude[i..])
}

pub(super) fn split_selector_list(selectors: &str) -> Vec<&str> {
    let bytes = selectors.as_bytes();
    let len = bytes.len();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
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
        if b == b'"' || b == b'\'' {
            if let Some(end) = skip_quoted_string(selectors, i) {
                i = end;
                continue;
            }
            break;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            if let Some(end) = skip_css_comment(selectors, i) {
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
            b',' if paren == 0 && bracket == 0 => {
                out.push(&selectors[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if start < len {
        out.push(&selectors[start..]);
    }
    out
}

pub(super) fn is_css_ident_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_' || ch == '-' || ch >= '\u{80}'
}

pub(crate) fn is_css_ident_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch >= '\u{80}'
}

#[cfg(test)]
mod tests {
    use super::strip_css_comments;

    #[test]
    fn r07_unclosed_comment_is_preserved() {
        let css = "p { color: red; } /* unclosed comment";
        assert_eq!(strip_css_comments(css), css);
    }
}
