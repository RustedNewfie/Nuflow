use super::shared::{apply_to_html_style_blocks_and_attrs, find_matching_brace, is_css_file};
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

fn font_family_decl_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bfont-family\s*:\s*([^;}{]+)"#).unwrap())
}

fn font_family_semi_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bfont-family\s*:\s*([^;}{]+)(;?)"#).unwrap())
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
