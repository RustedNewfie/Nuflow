mod validator;

pub use validator::validate;

use crate::{
    css_cleanup, html_cleanup, imaging,
    types::{Entry, Settings, Stats},
};
use anyhow::{bail, Context, Result};
use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

pub(crate) fn is_unsafe_zip_entry_path(name: &str) -> bool {
    let bytes = name.as_bytes();
    let has_drive_prefix = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    name.starts_with(['/', '\\']) || has_drive_prefix || name.split(['/', '\\']).any(|p| p == "..")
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
    let output = output_dir.join(output_name);
    if output == path || output.exists() {
        bail!("Output exists or matches original: {}", output.display());
    }

    let mut archive = ZipArchive::new(File::open(path)?)?;
    let mut entries: Vec<Entry> = Vec::new();
    let mut names = HashSet::new();
    for i in 0..archive.len() {
        let mut f = archive.by_index(i)?;
        let name = f.name()?.into_owned();
        if is_unsafe_zip_entry_path(&name) || !names.insert(name.clone()) {
            bail!("Unsafe/duplicate ZIP entry: {name}");
        }
        let dir = f.is_dir();
        let mut bytes = Vec::new();
        if !dir {
            f.read_to_end(&mut bytes)?;
        }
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
        writer.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )?;
        writer.write_all(b"application/epub+zip")?;
        for (name, bytes, dir) in &entries {
            if name == "mimetype" {
                continue;
            }
            let opts = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .compression_level(Some(9));
            if *dir {
                writer.add_directory(name, opts)?;
            } else {
                writer.start_file(name, opts)?;
                writer.write_all(bytes)?;
            }
        }
        writer.finish()?;
    }

    validate(tmp.path(), settings.format)?;
    tmp.persist_noclobber(&output)
        .context("Saving EPUB without overwriting")?;
    Ok((output, stats))
}
