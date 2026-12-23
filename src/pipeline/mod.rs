mod validator;

pub use validator::validate;

use crate::{
    css_cleanup, html_cleanup, imaging,
    types::{collision_key, Entry, Settings, Stats},
};
use anyhow::{bail, Context, Result};
use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};
use zip::{
    write::SimpleFileOptions, CompressionMethod, DateTime as ZipDateTime, ZipArchive, ZipWriter,
};

pub(crate) const MAX_ZIP_ENTRY_BYTES: u64 = 256 * 1024 * 1024;
pub(crate) const MAX_TOTAL_ARCHIVE_BYTES: u64 = 1024 * 1024 * 1024;
pub(crate) const MAX_COMPRESSION_RATIO: u64 = 200;
const RATIO_CHECK_MIN_BYTES: u64 = 1024 * 1024;

pub(crate) fn is_unsafe_zip_entry_path(name: &str) -> bool {
    let bytes = name.as_bytes();
    let has_drive_prefix = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    name.starts_with(['/', '\\']) || has_drive_prefix || name.split(['/', '\\']).any(|p| p == "..")
}

pub(crate) fn read_zip_entry_bounded<R: Read>(
    reader: R,
    name: &str,
    compressed_size: u64,
    max_entry_bytes: u64,
    total_bytes: &mut u64,
    max_total_bytes: u64,
) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let cap = max_entry_bytes.saturating_add(1);
    reader
        .take(cap)
        .read_to_end(&mut bytes)
        .with_context(|| format!("Reading ZIP entry {name}"))?;
    let entry_len = bytes.len() as u64;
    if entry_len > max_entry_bytes {
        bail!("ZIP entry exceeds size limit ({max_entry_bytes} bytes): {name}");
    }
    if entry_len > RATIO_CHECK_MIN_BYTES {
        let denom = compressed_size.max(1);
        if entry_len / denom > MAX_COMPRESSION_RATIO {
            bail!("ZIP entry exceeds compression ratio limit ({MAX_COMPRESSION_RATIO}:1): {name}");
        }
    }
    let next_total = total_bytes
        .checked_add(entry_len)
        .ok_or_else(|| anyhow::anyhow!("Archive decompressed size overflow at {name}"))?;
    if next_total > max_total_bytes {
        bail!("EPUB exceeds total decompressed size limit ({max_total_bytes} bytes)");
    }
    *total_bytes = next_total;
    Ok(bytes)
}

pub fn process(path: &Path, settings: Settings, output_dir: &Path) -> Result<(PathBuf, Stats)> {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "book".into());
    let output_name = if settings.append_format_suffix {
        format!("{stem}_{}.epub", settings.format.output_suffix())
    } else {
        format!("{stem}.epub")
    };
    let output = output_dir.join(&output_name);
    let canon_input = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let canon_out_dir =
        std::fs::canonicalize(output_dir).unwrap_or_else(|_| output_dir.to_path_buf());
    let canon_output = canon_out_dir.join(&output_name);
    let output_meta_exists = std::fs::symlink_metadata(&output).is_ok();
    let canon_output_target = std::fs::canonicalize(&output).ok();
    // Also refuse when a case/NFC variant of the output name already exists in
    // the output directory: on case-insensitive filesystems (default macOS and
    // Windows volumes) it would be the same file, discovered only at persist.
    let output_key = collision_key(&output_name);
    let case_variant_exists = std::fs::read_dir(output_dir)
        .map(|entries| {
            entries
                .flatten()
                .any(|entry| collision_key(&entry.file_name().to_string_lossy()) == output_key)
        })
        .unwrap_or(false);
    if output == path
        || canon_output == canon_input
        || canon_output_target.as_ref() == Some(&canon_input)
        || output_meta_exists
        || canon_output.exists()
        || case_variant_exists
    {
        bail!("Output exists or matches original: {}", output.display());
    }

    let mut archive = ZipArchive::new(File::open(path)?)?;
    let mut entries: Vec<Entry> = Vec::new();
    let mut names = HashSet::new();
    let mut name_keys = HashSet::new();
    let mut total_bytes = 0u64;
    for i in 0..archive.len() {
        let f = archive.by_index(i)?;
        let name = f.name()?.into_owned();
        if is_unsafe_zip_entry_path(&name)
            || !names.insert(name.clone())
            || !name_keys.insert(collision_key(&name))
        {
            bail!("Unsafe/duplicate ZIP entry: {name}");
        }
        let dir = f.is_dir();
        let compressed_size = f.compressed_size();
        let bytes = if dir {
            Vec::new()
        } else {
            read_zip_entry_bounded(
                f,
                &name,
                compressed_size,
                MAX_ZIP_ENTRY_BYTES,
                &mut total_bytes,
                MAX_TOTAL_ARCHIVE_BYTES,
            )?
        };
        entries.push((name, bytes, dir));
    }

    let mut stats = Stats {
        os_artifacts_removed: crate::resources::remove_os_artifacts(&mut entries)?,
        ..Default::default()
    };
    names.retain(|n| !crate::resources::is_os_artifact(n));

    let refs = imaging::convert_entries(&mut entries, &mut names, settings, &mut stats)?;

    // Rewrite original image names to their new paths across all supported resources.
    if !refs.is_empty() {
        for (name, bytes, dir) in &mut entries {
            if !*dir && crate::resources::is_text(name) {
                if let Ok(text) = std::str::from_utf8(bytes) {
                    *bytes = crate::resources::rewrite(name, text, &refs).into_bytes();
                }
            }
        }
    }

    // Standard cleanup: strip `alt` attributes from <img> tags in all .html/.xhtml/.htm files.
    for (name, bytes, dir) in &mut entries {
        if *dir || !html_cleanup::is_html_file(name) {
            continue;
        }
        if let Ok(text) = std::str::from_utf8(bytes) {
            let (cleaned, removed) = html_cleanup::strip_img_alt(text);
            if removed > 0 {
                stats.alt_stripped += removed;
                *bytes = cleaned.into_bytes();
            }
        }
    }

    let (duplicates, unused) = crate::resources::optimize(
        &mut entries,
        settings.format,
        settings.duplicates,
        settings.unused,
    )?;
    stats.duplicates = duplicates;
    stats.unused = unused;

    if settings.repair || settings.clean {
        for (name, bytes, dir) in &mut entries {
            if *dir || !html_cleanup::is_html_file(name) {
                continue;
            }
            if let Ok(text) = std::str::from_utf8(bytes) {
                let (out, details) = html_cleanup::transform_html(text, settings);
                for (label, count) in details {
                    if label.starts_with("HTML:") {
                        stats.repair_issues += count;
                    } else {
                        stats.clean_issues += count;
                    }
                    *stats.details.entry(label).or_insert(0) += count;
                }
                *bytes = out.into_bytes();
            }
        }
    }

    if settings.remove_fonts {
        stats.fonts_removed = css_cleanup::remove_embedded_fonts(&mut entries)?;
    }

    if settings.drop_layout {
        stats.layout_rules_removed = css_cleanup::drop_unsupported_layout(&mut entries);
    }

    if settings.remove_unused_css {
        let css_stats = css_cleanup::remove_unused_css(&mut entries)?;
        stats.unused_css_rules_removed = css_stats.rules_removed;
        stats.unused_stylesheets_removed = css_stats.stylesheets_removed;
    }

    crate::resources::reconcile_manifest(&mut entries, settings.format)?;

    let tmp = tempfile::Builder::new()
        .prefix(".nuflow-epub-optimizer-")
        .tempfile_in(output_dir)?;
    {
        let mut writer = ZipWriter::new(tmp.reopen()?);
        // Normalized entry timestamps (ZIP epoch) make outputs reproducible:
        // identical input and settings produce byte-identical EPUBs.
        writer.start_file(
            "mimetype",
            SimpleFileOptions::default()
                .compression_method(CompressionMethod::Stored)
                .last_modified_time(ZipDateTime::default()),
        )?;
        writer.write_all(b"application/epub+zip")?;
        for (name, bytes, dir) in &entries {
            if name == "mimetype" {
                continue;
            }
            let opts = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .compression_level(Some(9))
                .last_modified_time(ZipDateTime::default());
            if *dir {
                writer.add_directory(name, opts)?;
            } else {
                writer.start_file(name, opts)?;
                writer.write_all(bytes)?;
            }
        }
        let file = writer.finish()?;
        // Flush to disk before the atomic persist so a crash cannot leave a
        // truncated EPUB behind (mirrors the settings save in types.rs).
        file.sync_all()?;
    }

    validate(tmp.path(), settings.format)?;
    tmp.persist_noclobber(&output)
        .context("Saving EPUB without overwriting")?;
    Ok((output, stats))
}
