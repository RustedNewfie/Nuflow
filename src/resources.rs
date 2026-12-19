//! URI-aware reference processing and OPF manifest reconciliation.
//! Conservative: unrecognized references never justify deletion.
use crate::types::{Entry, OutputFormat};
use anyhow::{bail, Result};
use regex::{Captures, Regex};
use std::{
    collections::{HashMap, HashSet},
    sync::OnceLock,
};

fn decode_percent(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if i + 2 >= b.len() {
                return None;
            }
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn encode_uri(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn resolve(base: &str, uri: &str) -> Option<String> {
    let raw = uri.split(['#', '?']).next()?;
    if raw.is_empty()
        || raw.starts_with('/')
        || raw.starts_with('#')
        || raw.starts_with("//")
        || raw.contains(':')
        || raw.contains('\\')
    {
        return None;
    }
    let decoded = decode_percent(raw)?;
    let mut segments: Vec<&str> = base
        .rsplit_once('/')
        .map(|(p, _)| p.split('/').collect())
        .unwrap_or_default();
    for seg in decoded.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            _ => segments.push(seg),
        }
    }
    if segments.is_empty() {
        return None;
    }
    Some(segments.join("/"))
}

pub fn relative(base: &str, target: &str) -> String {
    let a: Vec<_> = base
        .rsplit_once('/')
        .map(|(p, _)| p.split('/').collect())
        .unwrap_or_default();
    let b: Vec<_> = target.split('/').collect();
    let common = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut p = vec![".."; a.len() - common];
    p.extend_from_slice(&b[common..]);
    encode_uri(&p.join("/"))
}

pub fn is_text(name: &str) -> bool {
    matches!(
        name.rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "opf" | "xhtml" | "html" | "htm" | "css" | "ncx" | "svg" | "xml" | "smil"
    )
}

fn uri_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?i)(?:\b(?:href|src|poster|xlink:href|data|srcset)\s*=\s*|url\(\s*)["']([^"']+)["']"#,
        )
        .unwrap()
    })
}

fn attr_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?i)(\b(?:href|src|poster|xlink:href|data)\s*=\s*|url\(\s*)(["'])([^"']+)(["'])"#,
        )
        .unwrap()
    })
}

fn unquoted_url_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)(\burl\(\s*)([^"'\s)][^)\s]*)(\s*\))"#).unwrap())
}

fn css_import_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)(@import\s+)(["'])([^"']+)(["'])"#).unwrap())
}

fn srcset_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)(\bsrcset\s*=\s*)(["'])([^"']+)(["'])"#).unwrap())
}

fn opf_item_tag_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)<(?:[\w.-]+:)?item\b[^>]*>"#).unwrap())
}

fn href_attr_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bhref\s*=\s*["']([^"']+)["']"#).unwrap())
}

fn id_attr_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bid\s*=\s*["']([^"']+)["']"#).unwrap())
}

fn properties_attr_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bproperties\s*=\s*["']([^"']+)["']"#).unwrap())
}

fn media_attr_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bmedia-type\s*=\s*["'][^"']*["']"#).unwrap())
}

fn guide_ref_tag_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?is)<(?:[\w.-]+:)?reference\b[^>]*>"#).unwrap())
}

fn type_attr_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\btype\s*=\s*["']([^"']+)["']"#).unwrap())
}

fn meta_cover_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?is)<(?:[\w.-]+:)?meta\b[^>]*\bname\s*=\s*["']cover["'][^>]*>"#).unwrap()
    })
}

fn content_attr_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)\bcontent\s*=\s*["']([^"']+)["']"#).unwrap())
}

fn spine_toc_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?is)<(?:[\w.-]+:)?spine\b[^>]*\btoc\s*=\s*["']([^"']+)["'][^>]*>"#).unwrap()
    })
}

fn rewrite_uri(base: &str, uri: &str, map: &HashMap<String, String>) -> String {
    let Some(key) = resolve(base, uri) else {
        return uri.into();
    };
    let Some(target) = map.get(&key) else {
        return uri.into();
    };
    let tail = uri.find(['?', '#']).map(|i| &uri[i..]).unwrap_or("");
    format!("{}{}", relative(base, target), tail)
}

pub fn rewrite(base: &str, text: &str, map: &HashMap<String, String>) -> String {
    let updated_attrs = attr_regex()
        .replace_all(text, |c: &Captures| {
            format!(
                "{}{}{}{}",
                &c[1],
                &c[2],
                rewrite_uri(base, &c[3], map),
                &c[4]
            )
        })
        .into_owned();
    let updated_unquoted = unquoted_url_regex()
        .replace_all(&updated_attrs, |c: &Captures| {
            format!("{}{}{}", &c[1], rewrite_uri(base, &c[2], map), &c[3])
        })
        .into_owned();
    let updated_imports = css_import_regex()
        .replace_all(&updated_unquoted, |c: &Captures| {
            format!(
                "{}{}{}{}",
                &c[1],
                &c[2],
                rewrite_uri(base, &c[3], map),
                &c[4]
            )
        })
        .into_owned();
    srcset_regex()
        .replace_all(&updated_imports, |c: &Captures| {
            let values = c[3]
                .split(',')
                .map(|part| {
                    let trimmed = part.trim();
                    let mut it = trimmed.splitn(2, char::is_whitespace);
                    let url = it.next().unwrap_or("");
                    let desc = it.next().unwrap_or("");
                    format!(
                        "{}{}{}",
                        rewrite_uri(base, url, map),
                        if desc.is_empty() { "" } else { " " },
                        desc
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("{}{}{}{}", &c[1], &c[2], values, &c[4])
        })
        .into_owned()
}

fn collect_refs(base: &str, text: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    for c in uri_regex().captures_iter(text) {
        if let Some(path) = resolve(base, &c[1]) {
            found.insert(path);
        }
    }
    for c in unquoted_url_regex().captures_iter(text) {
        if let Some(path) = resolve(base, &c[2]) {
            found.insert(path);
        }
    }
    for c in css_import_regex().captures_iter(text) {
        if let Some(path) = resolve(base, &c[3]) {
            found.insert(path);
        }
    }
    for c in srcset_regex().captures_iter(text) {
        for item in c[3].split(',') {
            if let Some(url) = item.split_whitespace().next() {
                if let Some(path) = resolve(base, url) {
                    found.insert(path);
                }
            }
        }
    }
    found
}

struct ManifestEntry {
    path: String,
    id: Option<String>,
    properties: String,
}

fn manifest_items(opf: &str, text: &str) -> Vec<ManifestEntry> {
    let tag = opf_item_tag_regex();
    let href = href_attr_regex();
    let id = id_attr_regex();
    let properties = properties_attr_regex();

    tag.find_iter(text)
        .filter_map(|m| {
            let s = m.as_str();
            let h = href.captures(s)?;
            let path = resolve(opf, &h[1])?;
            Some(ManifestEntry {
                path,
                id: id.captures(s).map(|c| c[1].to_owned()),
                properties: properties
                    .captures(s)
                    .map(|c| c[1].to_owned())
                    .unwrap_or_default(),
            })
        })
        .collect()
}

fn collect_guide_covers(opf: &str, text: &str) -> HashSet<String> {
    let ref_tag = guide_ref_tag_regex();
    let type_attr = type_attr_regex();
    let href_attr = href_attr_regex();
    let mut covers = HashSet::new();
    for m in ref_tag.find_iter(text) {
        let tag = m.as_str();
        let is_cover = type_attr
            .captures(tag)
            .is_some_and(|c| c[1].eq_ignore_ascii_case("cover"));
        if is_cover {
            if let Some(h) = href_attr.captures(tag).and_then(|c| resolve(opf, &c[1])) {
                covers.insert(h);
            }
        }
    }
    covers
}

/// Returns number of duplicate and unused image resources removed.
/// Fail closed: skip deletion if a manifest is malformed or resources may be referenced by unknown text.
pub fn optimize(
    entries: &mut Vec<Entry>,
    format: OutputFormat,
    duplicates: bool,
    unused: bool,
) -> Result<(usize, usize)> {
    let mut image_paths: Vec<String> = entries
        .iter()
        .filter(|(n, _, d)| !*d && format.matches_path(n))
        .map(|e| e.0.clone())
        .collect();
    image_paths.sort();

    let mut redirects = HashMap::<String, String>::new();
    if duplicates {
        let mut first = HashMap::<Vec<u8>, String>::new();
        for path in &image_paths {
            let Some(entry) = entries.iter().find(|e| &e.0 == path) else {
                continue;
            };
            let bytes = &entry.1;
            if let Some(canonical) = first.get(bytes) {
                redirects.insert(path.clone(), canonical.clone());
            } else {
                first.insert(bytes.clone(), path.clone());
            }
        }
    }

    let opfs: Vec<_> = entries
        .iter()
        .filter(|(n, _, _)| n.ends_with(".opf"))
        .map(|(n, b, _)| (n.clone(), String::from_utf8_lossy(b).into_owned()))
        .collect();
    if opfs.is_empty() {
        bail!("Missing OPF manifest");
    }

    let meta_cover_re = meta_cover_regex();
    let content_re = content_attr_regex();

    let mut declared = HashSet::new();
    let mut protected = HashSet::new();
    let mut uncertain = false;

    for (name, xml) in &opfs {
        let items = manifest_items(name, xml);
        let mut id_to_path = HashMap::new();
        for item in &items {
            if let Some(ref item_id) = item.id {
                id_to_path.insert(item_id.clone(), item.path.clone());
            }
            if item
                .properties
                .split_whitespace()
                .any(|x| x == "cover-image" || x == "nav")
            {
                protected.insert(item.path.clone());
            }
            declared.insert(item.path.clone());
        }
        protected.extend(collect_guide_covers(name, xml));

        for m in meta_cover_re.find_iter(xml) {
            if let Some(cid) = content_re.captures(m.as_str()).map(|c| c[1].to_owned()) {
                if let Some(path) = id_to_path.get(&cid) {
                    protected.insert(path.clone());
                } else {
                    // Unresolved legacy EPUB2 cover ID -> fail closed.
                    uncertain = true;
                }
            } else {
                uncertain = true;
            }
        }
    }

    // Rewrite only references with correctly resolved full paths; never basename-substitute.
    for (name, bytes, dir) in entries.iter_mut() {
        if *dir || !is_text(name) {
            continue;
        }
        if let Ok(text) = std::str::from_utf8(bytes) {
            *bytes = rewrite(name, text, &redirects).into_bytes();
        }
    }

    let mut referenced = HashSet::new();
    let mut all_content = String::new();
    for (name, bytes, dir) in entries.iter() {
        if *dir || !is_text(name) || name.ends_with(".opf") {
            continue;
        }
        if let Ok(text) = std::str::from_utf8(bytes) {
            referenced.extend(collect_refs(name, text));
            all_content.push_str(text);
            all_content.push('\n');
        } else {
            uncertain = true;
        }
    }

    // Unknown resource formats can contain image references. Never remove based on incomplete graph.
    for (name, _, dir) in entries.iter() {
        if !*dir
            && matches!(
                name.rsplit('.')
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .as_str(),
                "js" | "json" | "dtbook"
            )
        {
            uncertain = true;
        }
    }

    let mut removed = HashSet::new();
    let mut dup_count = 0;
    for (old, target) in &redirects {
        if !uncertain
            && !protected.contains(old)
            && declared.contains(old)
            && declared.contains(target)
        {
            removed.insert(old.clone());
            dup_count += 1;
        }
    }

    let mut unused_count = 0;
    if unused && !uncertain {
        for name in &image_paths {
            let basename = name.rsplit('/').next().unwrap_or(name);
            let encoded_basename = encode_uri(basename);
            if !removed.contains(name)
                && declared.contains(name)
                && !referenced.contains(name)
                && !protected.contains(name)
                && !name.to_ascii_lowercase().contains("cover")
                && !all_content.contains(basename)
                && !all_content.contains(&encoded_basename)
            {
                removed.insert(name.clone());
                unused_count += 1;
            }
        }
    }

    // Remove manifest entries by resolving each item's href against its OPF directory.
    remove_opf_items(entries, &removed)?;
    entries.retain(|(n, _, _)| !removed.contains(n));
    Ok((dup_count, unused_count))
}

/// Remove `<item>` manifest entries from all `.opf` files whose resolved `href` is in `removed_paths`.
pub fn remove_opf_items(entries: &mut [Entry], removed_paths: &HashSet<String>) -> Result<()> {
    if removed_paths.is_empty() {
        return Ok(());
    }
    let tag = opf_item_tag_regex();
    let href = href_attr_regex();
    for (name, bytes, dir) in entries.iter_mut() {
        if *dir || !name.ends_with(".opf") {
            continue;
        }
        let text = String::from_utf8(bytes.clone())?;
        *bytes = tag
            .replace_all(&text, |c: &Captures| {
                let item = &c[0];
                let drop = href
                    .captures(item)
                    .and_then(|h| resolve(name, &h[1]))
                    .is_some_and(|p| removed_paths.contains(&p));
                if drop {
                    String::new()
                } else {
                    item.to_owned()
                }
            })
            .into_owned()
            .into_bytes();
    }
    Ok(())
}

/// Reconcile converted image archive members with OPF manifest after image renames/removals.
/// Preserves existing item IDs (prioritizing cover/toc targets) and properties,
/// drops repeated href/id entries, removes missing image manifest items, and inserts missing image resources.
pub fn reconcile_manifest(entries: &mut [Entry], format: OutputFormat) -> Result<()> {
    let images: HashSet<String> = entries
        .iter()
        .filter(|(n, _, d)| !*d && format.matches_path(n))
        .map(|e| e.0.clone())
        .collect();
    let opfs: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.0.ends_with(".opf"))
        .map(|(i, _)| i)
        .collect();
    if opfs.is_empty() {
        bail!("No OPF to reconcile");
    }

    let tag = opf_item_tag_regex();
    let href = href_attr_regex();
    let media = media_attr_regex();
    let id = id_attr_regex();
    let target_mime = format.mime_type();
    let media_attr = format!("media-type=\"{target_mime}\"");

    let mut claimed = HashSet::new();
    let first_opf = opfs[0];

    for index in opfs {
        let name = entries[index].0.clone();
        let xml = String::from_utf8(entries[index].1.clone())?;

        // Collect referenced cover/toc IDs so duplicate href cleanup never discards an active ID.
        let mut preferred_ids = HashSet::new();
        for m in meta_cover_regex().find_iter(&xml) {
            if let Some(c) = content_attr_regex().captures(m.as_str()) {
                preferred_ids.insert(c[1].to_owned());
            }
        }
        for c in spine_toc_regex().captures_iter(&xml) {
            preferred_ids.insert(c[1].to_owned());
        }

        let mut canonical_item_pos: HashMap<String, usize> = HashMap::new();
        for m in tag.find_iter(&xml) {
            let item = m.as_str();
            let Some(path) = href.captures(item).and_then(|h| resolve(&name, &h[1])) else {
                continue;
            };
            if !format.matches_path(&path) || !images.contains(&path) {
                continue;
            }
            let item_id = id.captures(item).map(|c| c[1].to_owned());
            let is_preferred = item_id
                .as_deref()
                .is_some_and(|key| preferred_ids.contains(key));
            let pos = m.start();
            canonical_item_pos
                .entry(path)
                .and_modify(|existing_pos| {
                    if is_preferred {
                        // Replace first occurrence only when no previous occurrence was preferred
                        let existing_is_pref = xml[*existing_pos..]
                            .split('>')
                            .next()
                            .and_then(|s| id.captures(s))
                            .is_some_and(|c| preferred_ids.contains(&c[1]));
                        if !existing_is_pref {
                            *existing_pos = pos;
                        }
                    }
                })
                .or_insert(pos);
        }

        let mut seen = HashSet::new();
        let mut ids = HashSet::new();

        let cleaned = tag
            .replace_all(&xml, |c: &Captures| {
                let Some(m) = c.get(0) else {
                    return String::new();
                };
                let item = m.as_str();
                let Some(path) = href.captures(item).and_then(|h| resolve(&name, &h[1])) else {
                    return item.to_string();
                };
                let item_id = id.captures(item).map(|m| m[1].to_string());
                if format.matches_path(&path) {
                    if !images.contains(&path)
                        || canonical_item_pos.get(&path).copied() != Some(m.start())
                        || !seen.insert(path.clone())
                    {
                        return String::new();
                    }
                    if let Some(ref key) = item_id {
                        if !ids.insert(key.clone()) {
                            return String::new();
                        }
                    }
                    claimed.insert(path);
                    if media.is_match(item) {
                        media.replace(item, media_attr.as_str()).into_owned()
                    } else if item.ends_with("/>") {
                        item.replacen("/>", &format!(" {media_attr}/>"), 1)
                    } else {
                        item.replacen('>', &format!(" {media_attr}>"), 1)
                    }
                } else {
                    if let Some(key) = item_id {
                        ids.insert(key);
                    }
                    item.to_string()
                }
            })
            .into_owned();

        let mut missing: Vec<_> = images.difference(&claimed).cloned().collect();
        missing.sort();

        // In multiple-rendition books only add missing images to the first package;
        // subsequent package files retain their own resource inventories.
        let mut additions = String::new();
        if !missing.is_empty() && index == first_opf {
            for (i, path) in missing.iter().enumerate() {
                let mut n = i;
                let key = loop {
                    let candidate = format!("img_added_{n}");
                    if !ids.contains(&candidate) {
                        break candidate;
                    }
                    n += 1;
                };
                ids.insert(key.clone());
                additions.push_str(&format!(
                    "<item id=\"{key}\" href=\"{}\" media-type=\"{target_mime}\"/>",
                    relative(&name, path)
                ));
                claimed.insert(path.clone());
            }
        }

        let updated = if let Some(pos) = cleaned.find("</manifest>") {
            let mut out = cleaned;
            out.insert_str(pos, &additions);
            out
        } else {
            bail!("Missing </manifest> in {name}");
        };
        entries[index].1 = updated.into_bytes();
    }
    Ok(())
}

/// Returns `true` for OS-generated junk entries inside an EPUB ZIP archive
/// (macOS `__MACOSX/` folders & metadata, AppleDouble `._*` files, `.DS_Store`,
/// and Windows `Thumbs.db` / `desktop.ini`), matched case-insensitively.
pub fn is_os_artifact(path: &str) -> bool {
    let trimmed = path.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return false;
    }
    let segments: Vec<&str> = trimmed
        .split(['/', '\\'])
        .filter(|s| !s.is_empty())
        .collect();
    if segments
        .iter()
        .any(|seg| seg.eq_ignore_ascii_case("__macosx"))
    {
        return true;
    }
    let Some(base) = segments.last() else {
        return false;
    };
    base.eq_ignore_ascii_case(".ds_store")
        || base.eq_ignore_ascii_case("thumbs.db")
        || base.eq_ignore_ascii_case("desktop.ini")
        || (base.starts_with("._") && base.len() > 2)
}

/// Remove OS-generated junk archive entries and any stray OPF manifest items pointing to them.
/// Returns the number of removed archive entries.
pub fn remove_os_artifacts(entries: &mut Vec<Entry>) -> Result<usize> {
    let removed: HashSet<String> = entries
        .iter()
        .filter(|(name, _, _)| is_os_artifact(name))
        .map(|(name, _, _)| name.clone())
        .collect();
    if removed.is_empty() {
        return Ok(0);
    }
    entries.retain(|(name, _, _)| !removed.contains(name));
    remove_opf_items(entries, &removed)?;
    Ok(removed.len())
}

