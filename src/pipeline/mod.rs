mod validator;

pub use validator::validate;
pub(crate) use validator::{for_each_css_ref_span, parse_container_rootfiles};

use crate::{
    css_cleanup,
    errors::{ErrorCode, NuflowError},
    html_cleanup, imaging,
    types::{collision_key, CancelToken, Entry, Settings, Stats},
};
use anyhow::{Context, Result};
use std::{
    collections::{HashMap, HashSet},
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
/// NF-01: archive shape caps, checked from the central directory before any
/// entry is decompressed.
pub(crate) const MAX_ARCHIVE_ENTRIES: usize = 20_000;
pub(crate) const MAX_ENTRY_NAME_BYTES: usize = 1024;
/// NF-01: non-text entries larger than this are spooled to a temp file and
/// streamed through, instead of being held in RAM for the whole pipeline.
pub(crate) const SPOOL_THRESHOLD_BYTES: u64 = 4 * 1024 * 1024;
/// NF2-02: aggregate in-RAM budget for spoolable (non-text) entries. The
/// per-entry threshold alone let thousands of just-under-4-MiB images stay
/// resident; once cumulative RAM payload passes this budget, further
/// spoolable entries stream to the spool regardless of their own size.
/// Text entries stay resident (later passes rewrite them in place) and
/// remain bounded by `MAX_TOTAL_ARCHIVE_BYTES`.
pub(crate) const AGGREGATE_RAM_BUDGET_BYTES: u64 = 64 * 1024 * 1024;

fn is_windows_reserved_segment(seg: &str) -> bool {
    if seg.is_empty() {
        return false;
    }
    if seg.ends_with(['.', ' ']) {
        return true;
    }
    let stem = seg.split('.').next().unwrap_or(seg).trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

pub(crate) fn is_unsafe_zip_entry_path(name: &str) -> bool {
    let bytes = name.as_bytes();
    let has_drive_prefix = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    name.is_empty()
        || bytes.iter().any(|&b| b < 0x20 || b == 0x7f)
        || name.contains('\\')
        || name.starts_with('/')
        || has_drive_prefix
        || name
            .split('/')
            .any(|p| p == ".." || is_windows_reserved_segment(p))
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
    check_entry_limits(
        name,
        entry_len,
        compressed_size,
        max_entry_bytes,
        total_bytes,
        max_total_bytes,
    )?;
    Ok(bytes)
}

/// Shared NF-01 limit accounting for in-RAM and spooled entry reads.
fn check_entry_limits(
    name: &str,
    entry_len: u64,
    compressed_size: u64,
    max_entry_bytes: u64,
    total_bytes: &mut u64,
    max_total_bytes: u64,
) -> Result<()> {
    if entry_len > max_entry_bytes {
        return Err(NuflowError::new(
            ErrorCode::UnsafeArchive,
            format!("ZIP entry exceeds size limit ({max_entry_bytes} bytes): {name}"),
        )
        .into());
    }
    if entry_len > RATIO_CHECK_MIN_BYTES {
        let denom = compressed_size.max(1);
        if entry_len / denom > MAX_COMPRESSION_RATIO {
            return Err(NuflowError::new(
                ErrorCode::UnsafeArchive,
                format!(
                    "ZIP entry exceeds compression ratio limit ({MAX_COMPRESSION_RATIO}:1): {name}"
                ),
            )
            .into());
        }
    }
    let next_total = total_bytes.checked_add(entry_len).ok_or_else(|| {
        anyhow::Error::new(NuflowError::new(
            ErrorCode::UnsafeArchive,
            format!("Archive decompressed size overflow at {name}"),
        ))
    })?;
    if next_total > max_total_bytes {
        return Err(NuflowError::new(
            ErrorCode::UnsafeArchive,
            format!("EPUB exceeds total decompressed size limit ({max_total_bytes} bytes)"),
        )
        .into());
    }
    *total_bytes = next_total;
    Ok(())
}

/// NF-01 declared-size pre-check from the central directory, before reading.
pub(crate) fn check_declared_limits(
    name: &str,
    declared: u64,
    compressed_size: u64,
    declared_total: &mut u64,
) -> Result<()> {
    if declared > MAX_ZIP_ENTRY_BYTES {
        return Err(NuflowError::new(
            ErrorCode::UnsafeArchive,
            format!("ZIP entry exceeds size limit ({MAX_ZIP_ENTRY_BYTES} bytes): {name}"),
        )
        .into());
    }
    if declared > RATIO_CHECK_MIN_BYTES && declared / compressed_size.max(1) > MAX_COMPRESSION_RATIO
    {
        return Err(NuflowError::new(
            ErrorCode::UnsafeArchive,
            format!(
                "ZIP entry exceeds compression ratio limit ({MAX_COMPRESSION_RATIO}:1): {name}"
            ),
        )
        .into());
    }
    *declared_total = declared_total.checked_add(declared).ok_or_else(|| {
        anyhow::Error::new(NuflowError::new(
            ErrorCode::UnsafeArchive,
            format!("Archive decompressed size overflow at {name}"),
        ))
    })?;
    if *declared_total > MAX_TOTAL_ARCHIVE_BYTES {
        return Err(NuflowError::new(
            ErrorCode::UnsafeArchive,
            format!("EPUB exceeds total decompressed size limit ({MAX_TOTAL_ARCHIVE_BYTES} bytes)"),
        )
        .into());
    }
    Ok(())
}

/// Entries that must stay in RAM: text (rewritten by later passes) and
/// script/data formats whose contents can reference images. Everything else
/// large (images, fonts, audio/video, unknown binary) can stream via spool.
fn is_spoolable(name: &str) -> bool {
    if name == "mimetype" || crate::resources::is_text(name) {
        return false;
    }
    !matches!(
        name.rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "js" | "json" | "dtbook"
    )
}

/// Already-compressed media gains nothing from DEFLATE-9 (NF-06); store it.
fn is_stored_media(name: &str) -> bool {
    matches!(
        name.rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "jpg"
            | "jpeg"
            | "png"
            | "webp"
            | "gif"
            | "mp3"
            | "m4a"
            | "aac"
            | "ogg"
            | "opus"
            | "mp4"
            | "m4v"
            | "webm"
            | "woff"
            | "woff2"
    )
}

/// Compute the output EPUB filename for a given input path and settings.
pub(crate) fn output_filename(path: &Path, settings: Settings) -> String {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "book".into());
    if settings.append_format_suffix {
        format!("{stem}_{}.epub", settings.format.output_suffix())
    } else {
        format!("{stem}.epub")
    }
}

/// Copy at most `max_bytes` from `reader` into `writer`, checking `cancel` on every chunk.
fn copy_bounded_cancellable<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    name: &str,
    max_bytes: u64,
    cancel: &CancelToken,
) -> Result<u64> {
    let mut buf = [0u8; 64 * 1024];
    let mut copied = 0u64;
    loop {
        cancel.check()?;
        let remaining = max_bytes.saturating_sub(copied);
        if remaining == 0 {
            break;
        }
        let to_read = buf.len().min(remaining as usize);
        match reader.read(&mut buf[..to_read]) {
            Ok(0) => break,
            Ok(n) => {
                writer
                    .write_all(&buf[..n])
                    .with_context(|| format!("Reading ZIP entry {name}"))?;
                copied = copied.saturating_add(n as u64);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e).with_context(|| format!("Reading ZIP entry {name}")),
        }
    }
    Ok(copied)
}

pub fn process(path: &Path, settings: Settings, output_dir: &Path) -> Result<(PathBuf, Stats)> {
    process_cancellable(path, settings, output_dir, &CancelToken::new())
}

pub fn process_cancellable(
    path: &Path,
    settings: Settings,
    output_dir: &Path,
    cancel: &CancelToken,
) -> Result<(PathBuf, Stats)> {
    process_cancellable_with_dir_keys(path, settings, output_dir, cancel, None)
}

/// NF2-08 transform stage: reference rewriting, alt cleanup, dedup/unused,
/// HTML repair/clean, font/layout/unused-CSS removal, manifest reconcile.
/// Extracted from `process_cancellable_with_dir_keys` so stages are
/// individually reviewable/testable; behaviour is unchanged.
#[allow(clippy::too_many_arguments)]
fn transform_entries(
    entries: &mut Vec<Entry>,
    refs: &HashMap<String, String>,
    settings: Settings,
    stats: &mut Stats,
    spool: &HashMap<String, tempfile::TempPath>,
    cancel: &CancelToken,
) -> Result<()> {
    // Rewrite original image names to their new paths across all supported resources.
    cancel.check()?;
    if !refs.is_empty() {
        for (name, bytes, dir) in entries.iter_mut() {
            if !*dir && crate::resources::is_text(name) {
                if let Ok(text) = std::str::from_utf8(bytes) {
                    let rewritten = crate::resources::rewrite(name, text, refs);
                    if rewritten != text {
                        *bytes = rewritten.into_bytes();
                    }
                }
            }
        }
    }

    // Alt cleanup (NF-04): meaningful alt preserved by default; empty/filename-like
    // removed, or all alt when the opt-in strip setting is on.
    cancel.check()?;
    for (name, bytes, dir) in entries.iter_mut() {
        if *dir || !html_cleanup::is_html_file(name) {
            continue;
        }
        if let Ok(text) = std::str::from_utf8(bytes) {
            let (cleaned, removed) = html_cleanup::clean_img_alt(text, settings.strip_alt);
            if removed > 0 {
                stats.alt_stripped += removed;
                *bytes = cleaned.into_bytes();
            }
        }
    }

    cancel.check()?;
    let (duplicates, unused) = crate::resources::optimize_spooled(
        entries,
        settings.format,
        settings.duplicates,
        settings.unused,
        spool,
        cancel,
    )?;
    stats.duplicates = duplicates;
    stats.unused = unused;

    cancel.check()?;
    if settings.repair || settings.clean {
        for (name, bytes, dir) in entries.iter_mut() {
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
                if out != text {
                    *bytes = out.into_bytes();
                }
            }
        }
    }

    cancel.check()?;
    if settings.remove_fonts {
        stats.fonts_removed = css_cleanup::remove_embedded_fonts(entries)?;
    }

    cancel.check()?;
    if settings.drop_layout {
        stats.layout_rules_removed = css_cleanup::drop_unsupported_layout(entries);
    }

    cancel.check()?;
    if settings.remove_unused_css {
        let css_stats = css_cleanup::remove_unused_css(entries)?;
        stats.unused_css_rules_removed = css_stats.rules_removed;
        stats.unused_stylesheets_removed = css_stats.stylesheets_removed;
    }

    cancel.check()?;
    crate::resources::reconcile_manifest(entries, settings.format)?;
    Ok(())
}

/// NF2-08 write stage: serialize entries (+ spooled payloads) to a synced
/// temp EPUB in the output directory. Validation and noclobber persist stay
/// with the caller.
fn write_output_epub(
    entries: &[Entry],
    spool: &HashMap<String, tempfile::TempPath>,
    output_dir: &Path,
    cancel: &CancelToken,
) -> Result<tempfile::NamedTempFile> {
    let mut tmp = tempfile::Builder::new()
        .prefix(".nuflow-epub-optimizer-")
        .tempfile_in(output_dir)?;
    {
        let mut writer = ZipWriter::new(tmp.as_file_mut());
        // Normalized entry timestamps (ZIP epoch) make outputs reproducible:
        // identical input and settings produce byte-identical EPUBs.
        writer.start_file(
            "mimetype",
            SimpleFileOptions::default()
                .compression_method(CompressionMethod::Stored)
                .last_modified_time(ZipDateTime::default()),
        )?;
        writer.write_all(b"application/epub+zip")?;
        for (name, bytes, dir) in entries {
            cancel.check()?;
            if name == "mimetype" {
                continue;
            }
            let uncompressed_len = if *dir {
                0
            } else {
                match spool.get(name) {
                    Some(path) => std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
                    None => bytes.len() as u64,
                }
            };
            let opts = if *dir || is_stored_media(name) {
                SimpleFileOptions::default()
                    .compression_method(CompressionMethod::Stored)
                    .last_modified_time(ZipDateTime::default())
            } else {
                SimpleFileOptions::default()
                    .compression_method(CompressionMethod::Deflated)
                    // NF2-12: DEFLATE-9 on multi-MiB text is mostly heat;
                    // level 6 keeps nearly all of the ratio far faster.
                    .compression_level(Some(if uncompressed_len > 1024 * 1024 { 6 } else { 9 }))
                    .last_modified_time(ZipDateTime::default())
            };
            if *dir {
                writer.add_directory(name, opts)?;
            } else {
                writer.start_file(name, opts)?;
                match spool.get(name) {
                    // NF-01: bounded, cancellable stream copy-through for spooled entries.
                    Some(path) => {
                        let mut file = File::open(path)?;
                        let copied = copy_bounded_cancellable(
                            &mut file,
                            &mut writer,
                            name,
                            MAX_ZIP_ENTRY_BYTES.saturating_add(1),
                            cancel,
                        )?;
                        if copied > MAX_ZIP_ENTRY_BYTES {
                            return Err(NuflowError::new(
                            ErrorCode::UnsafeArchive,
                            format!(
                                "Spooled entry exceeds size limit ({MAX_ZIP_ENTRY_BYTES} bytes): {name}"
                            ),
                        )
                        .into());
                        }
                    }
                    None => writer.write_all(bytes)?,
                }
            }
        }
        let file = writer.finish()?;
        // Flush to disk before the atomic persist so a crash cannot leave a
        // truncated EPUB behind (mirrors the settings save in types.rs).
        file.sync_all()?;
    }
    Ok(tmp)
}

pub(crate) fn process_cancellable_with_dir_keys(
    path: &Path,
    settings: Settings,
    output_dir: &Path,
    cancel: &CancelToken,
    dir_keys: Option<&mut HashSet<String>>,
) -> Result<(PathBuf, Stats)> {
    settings.validate()?;
    cancel.check()?;
    if !output_dir.is_dir() {
        return Err(NuflowError::new(
            ErrorCode::Io,
            format!("Output folder is not a directory: {}", output_dir.display()),
        )
        .into());
    }
    let output_name = output_filename(path, settings);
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
    let case_variant_exists = match dir_keys.as_deref() {
        Some(keys) => keys.contains(&output_key),
        None => match std::fs::read_dir(output_dir) {
            Ok(entries) => {
                let mut found = false;
                for entry in entries {
                    let entry = entry.map_err(|err| {
                        NuflowError::with_source(
                            ErrorCode::Io,
                            format!(
                                "Reading output directory entry in {}: {err}",
                                output_dir.display()
                            ),
                            err,
                        )
                    })?;
                    if collision_key(&entry.file_name().to_string_lossy()) == output_key {
                        found = true;
                        break;
                    }
                }
                found
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => false,
            Err(err) => {
                return Err(NuflowError::with_source(
                    ErrorCode::Io,
                    format!("Reading output directory {}: {err}", output_dir.display()),
                    err,
                )
                .into());
            }
        },
    };
    if output == path
        || canon_output == canon_input
        || canon_output_target.as_ref() == Some(&canon_input)
        || output_meta_exists
        || canon_output.exists()
        || case_variant_exists
    {
        return Err(NuflowError::new(
            ErrorCode::OutputExists,
            format!("Output exists or matches original: {}", output.display()),
        )
        .into());
    }

    let input_file = File::open(path).map_err(|e| {
        anyhow::Error::new(NuflowError::new(
            ErrorCode::Io,
            format!("Opening {}: {e}", path.display()),
        ))
    })?;
    let mut archive = ZipArchive::new(input_file).map_err(|e| {
        anyhow::Error::new(NuflowError::new(
            ErrorCode::UnsafeArchive,
            format!("Reading ZIP {}: {e}", path.display()),
        ))
    })?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err(NuflowError::new(
            ErrorCode::UnsafeArchive,
            format!(
                "EPUB has too many entries ({} > {MAX_ARCHIVE_ENTRIES})",
                archive.len()
            ),
        )
        .into());
    }
    let mut entries: Vec<Entry> = Vec::new();
    // NF-01: large non-text entries live in temp files inside a scoped root
    // dir, keyed by entry name; their `entries` payload is an empty placeholder.
    let spool_root = tempfile::Builder::new()
        .prefix(".nuflow-spool-root-")
        .tempdir_in(output_dir)
        .map_err(|e| {
            anyhow::Error::new(NuflowError::new(
                ErrorCode::Io,
                format!("Creating spool workspace: {e}"),
            ))
        })?;
    let mut spool: HashMap<String, tempfile::TempPath> = HashMap::new();
    let mut names = HashSet::new();
    let mut name_keys = HashSet::new();
    let mut total_bytes = 0u64;
    let mut declared_total = 0u64;
    let mut ram_payload_bytes = 0u64;
    for i in 0..archive.len() {
        cancel.check()?;
        let mut f = archive.by_index(i).map_err(|e| {
            anyhow::Error::new(NuflowError::new(
                ErrorCode::UnsafeArchive,
                format!("Reading ZIP entry {i}: {e}"),
            ))
        })?;
        let name = f
            .name()
            .map_err(|e| {
                anyhow::Error::new(NuflowError::new(
                    ErrorCode::UnsafeArchive,
                    format!("Reading ZIP entry name {i}: {e}"),
                ))
            })?
            .into_owned();
        if name.len() > MAX_ENTRY_NAME_BYTES
            || is_unsafe_zip_entry_path(&name)
            || !names.insert(name.clone())
            || !name_keys.insert(collision_key(&name))
        {
            return Err(NuflowError::new(
                ErrorCode::UnsafeArchive,
                format!("Unsafe/duplicate ZIP entry: {name}"),
            )
            .into());
        }
        let dir = f.is_dir();
        let compressed_size = f.compressed_size();
        let declared = f.size();
        if !dir {
            check_declared_limits(&name, declared, compressed_size, &mut declared_total)?;
        }
        let cap = MAX_ZIP_ENTRY_BYTES.saturating_add(1);
        let bytes = if dir {
            Vec::new()
        } else if is_spoolable(&name) && ram_payload_bytes > AGGREGATE_RAM_BUDGET_BYTES {
            // NF2-02 aggregate budget exhausted: stream straight to spool
            // without a RAM probe prefix.
            let mut tmp = tempfile::Builder::new()
                .prefix(".nuflow-spool-")
                .tempfile_in(spool_root.path())
                .map_err(|e| {
                    anyhow::Error::new(NuflowError::new(
                        ErrorCode::Io,
                        format!("Creating spool file for {name}: {e}"),
                    ))
                })?;
            let copied = copy_bounded_cancellable(&mut f, &mut tmp, &name, cap, cancel)?;
            check_entry_limits(
                &name,
                copied,
                compressed_size,
                MAX_ZIP_ENTRY_BYTES,
                &mut total_bytes,
                MAX_TOTAL_ARCHIVE_BYTES,
            )?;
            tmp.flush().map_err(|e| {
                anyhow::Error::new(NuflowError::new(
                    ErrorCode::Io,
                    format!("Flushing spool file for {name}: {e}"),
                ))
            })?;
            spool.insert(name.clone(), tmp.into_temp_path());
            Vec::new()
        } else if is_spoolable(&name) {
            // Do not trust central-directory `declared` size: probe up to SPOOL_THRESHOLD_BYTES + 1
            // and spill to a temp file as soon as actual decompressed bytes exceed the threshold.
            let probe_cap = SPOOL_THRESHOLD_BYTES.saturating_add(1).min(cap);
            let mut prefix = Vec::new();
            let prefix_len =
                copy_bounded_cancellable(&mut f, &mut prefix, &name, probe_cap, cancel)?;
            if prefix_len > SPOOL_THRESHOLD_BYTES {
                let mut tmp = tempfile::Builder::new()
                    .prefix(".nuflow-spool-")
                    .tempfile_in(spool_root.path())
                    .map_err(|e| {
                        anyhow::Error::new(NuflowError::new(
                            ErrorCode::Io,
                            format!("Creating spool file for {name}: {e}"),
                        ))
                    })?;
                tmp.write_all(&prefix).map_err(|e| {
                    anyhow::Error::new(NuflowError::new(
                        ErrorCode::Io,
                        format!("Writing spool file for {name}: {e}"),
                    ))
                })?;
                let rest = copy_bounded_cancellable(
                    &mut f,
                    &mut tmp,
                    &name,
                    cap.saturating_sub(prefix_len),
                    cancel,
                )?;
                let copied = prefix_len.saturating_add(rest);
                check_entry_limits(
                    &name,
                    copied,
                    compressed_size,
                    MAX_ZIP_ENTRY_BYTES,
                    &mut total_bytes,
                    MAX_TOTAL_ARCHIVE_BYTES,
                )?;
                tmp.flush().map_err(|e| {
                    anyhow::Error::new(NuflowError::new(
                        ErrorCode::Io,
                        format!("Flushing spool file for {name}: {e}"),
                    ))
                })?;
                spool.insert(name.clone(), tmp.into_temp_path());
                Vec::new()
            } else {
                check_entry_limits(
                    &name,
                    prefix_len,
                    compressed_size,
                    MAX_ZIP_ENTRY_BYTES,
                    &mut total_bytes,
                    MAX_TOTAL_ARCHIVE_BYTES,
                )?;
                prefix
            }
        } else {
            let mut buf = Vec::new();
            let entry_len = copy_bounded_cancellable(&mut f, &mut buf, &name, cap, cancel)?;
            check_entry_limits(
                &name,
                entry_len,
                compressed_size,
                MAX_ZIP_ENTRY_BYTES,
                &mut total_bytes,
                MAX_TOTAL_ARCHIVE_BYTES,
            )?;
            buf
        };
        ram_payload_bytes = ram_payload_bytes.saturating_add(bytes.len() as u64);
        entries.push((name, bytes, dir));
    }

    let mut stats = Stats {
        os_artifacts_removed: crate::resources::remove_os_artifacts(&mut entries)?,
        ..Default::default()
    };
    names.retain(|n| !crate::resources::is_os_artifact(n));
    spool.retain(|n, _| !crate::resources::is_os_artifact(n));

    // NF-07: fail fast on container/OPF/encoding problems before image work;
    // UTF-16 text entries are transcoded to UTF-8 here.
    preflight(&mut entries)?;
    cancel.check()?;
    let refs = imaging::convert_entries_spooled(
        &mut entries,
        &mut names,
        settings,
        &mut stats,
        cancel,
        Some((&mut spool, spool_root.path())),
    )?;

    transform_entries(&mut entries, &refs, settings, &mut stats, &spool, cancel)?;

    let tmp = write_output_epub(&entries, &spool, output_dir, cancel)?;
    drop(entries);
    drop(spool);
    drop(spool_root);

    cancel.check()?;
    validate(tmp.path(), settings.format).map_err(|e| {
        if crate::errors::error_code(&e).is_some() {
            e
        } else {
            anyhow::Error::new(NuflowError::new(
                ErrorCode::ValidationFailed,
                format!("{e:#}"),
            ))
        }
    })?;
    tmp.persist_noclobber(&output).map_err(|e| {
        let code = if e.error.kind() == std::io::ErrorKind::AlreadyExists {
            ErrorCode::OutputExists
        } else {
            ErrorCode::Io
        };
        anyhow::Error::new(NuflowError::new(
            code,
            format!("Saving EPUB without overwriting: {}", e.error),
        ))
    })?;
    if let Some(keys) = dir_keys {
        keys.insert(output_key);
    }
    Ok((output, stats))
}

/// Find the `encoding="..."` attribute strictly inside a leading `<?xml ... ?>`
/// declaration (skipping optional leading BOM and ASCII whitespace).
/// Returns `(value_start, value_end, lowercased_value)` in byte offsets of `text`.
fn xml_decl_encoding_span(text: &str) -> Option<(usize, usize, String)> {
    let stripped = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let bom_len = text.len() - stripped.len();
    let trimmed = stripped.trim_start_matches(|c: char| c.is_ascii_whitespace());
    let ws_len = stripped.len() - trimmed.len();
    if !trimmed.starts_with("<?xml") {
        return None;
    }
    let after_name = trimmed.as_bytes().get(5)?;
    if !after_name.is_ascii_whitespace() {
        return None;
    }
    let decl_end_rel = trimmed.find("?>")?;
    let decl_offset = bom_len + ws_len;
    let decl = &trimmed[5..decl_end_rel];
    let bytes = decl.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let name_start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' {
            i += 1;
        }
        let attr_name = &decl[name_start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i] != b'=' {
            if attr_name.is_empty() {
                i += 1;
            }
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let Some(&first) = bytes.get(i) else {
            break;
        };
        if first != b'"' && first != b'\'' {
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            continue;
        }
        let quote = first;
        i += 1;
        let val_start_rel = i;
        while i < bytes.len() && bytes[i] != quote {
            i += 1;
        }
        if i >= bytes.len() {
            return None;
        }
        let val_end_rel = i;
        i += 1;
        if attr_name.eq_ignore_ascii_case("encoding") {
            let start = decl_offset + 5 + val_start_rel;
            let end = decl_offset + 5 + val_end_rel;
            let value = text[start..end].trim().to_ascii_lowercase();
            return Some((start, end, value));
        }
    }
    None
}

/// Decode a text entry to UTF-8, transcoding UTF-16 (spec-legal in EPUB).
/// Returns `(decoded_text, was_transcoded)`.
fn decode_text_entry<'a>(name: &str, bytes: &'a [u8]) -> Result<(std::borrow::Cow<'a, str>, bool)> {
    let unsupported = |detail: String| {
        anyhow::Error::new(NuflowError::new(ErrorCode::UnsupportedEncoding, detail))
    };
    if bytes.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) || bytes.starts_with(&[0x00, 0x00, 0xFE, 0xFF])
    {
        return Err(unsupported(format!(
            "Unsupported UTF-32 encoding in {name}"
        )));
    }
    let is_utf16 = bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]);
    let text = if is_utf16 {
        let little = bytes[0] == 0xFF;
        let payload = &bytes[2..];
        if !payload.len().is_multiple_of(2) {
            return Err(unsupported(format!(
                "Truncated UTF-16 byte sequence in {name}"
            )));
        }
        let units: Vec<u16> = payload
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| {
                if little {
                    u16::from_le_bytes(*c)
                } else {
                    u16::from_be_bytes(*c)
                }
            })
            .collect();
        std::borrow::Cow::Owned(
            String::from_utf16(&units)
                .map_err(|_| unsupported(format!("Invalid UTF-16 in {name}")))?,
        )
    } else {
        std::borrow::Cow::Borrowed(
            std::str::from_utf8(bytes)
                .map_err(|_| unsupported(format!("Text entry is not UTF-8 or UTF-16: {name}")))?,
        )
    };
    // Reject declared encodings we did not actually decode as (<?xml ... ?> only),
    // including BOM vs. declared-encoding mismatches.
    if let Some((_, _, declared)) = xml_decl_encoding_span(&text) {
        if !declared.is_empty() {
            let is_utf16_decl = matches!(declared.as_str(), "utf-16" | "utf-16le" | "utf-16be");
            let unsupported_name = declared != "utf-8" && declared != "utf8" && !is_utf16_decl;
            let bom_mismatch = (is_utf16 && (declared == "utf-8" || declared == "utf8"))
                || (!is_utf16 && is_utf16_decl);
            if unsupported_name || bom_mismatch {
                return Err(unsupported(format!(
                    "Unsupported declared encoding '{declared}' in {name}"
                )));
            }
        }
    }
    Ok((text, is_utf16))
}

fn normalize_xml_declaration(text: &str, was_transcoded: bool) -> String {
    // After UTF-16 -> UTF-8 transcoding the leading <?xml?> declaration must say UTF-8.
    if was_transcoded {
        if let Some((start, end, _)) = xml_decl_encoding_span(text) {
            let mut out = String::with_capacity(text.len() + 8);
            out.push_str(&text[..start]);
            out.push_str("UTF-8");
            out.push_str(&text[end..]);
            return out;
        }
    }
    text.to_owned()
}

/// NF-07 preflight: container, rootfile OPF(s), text encodings and required
/// metadata are checked (and UTF-16 transcoded) before any image conversion.
pub(crate) fn preflight(entries: &mut [Entry]) -> Result<()> {
    for (name, bytes, dir) in entries.iter_mut() {
        if *dir || !crate::resources::is_text(name) {
            continue;
        }
        let (text, was_transcoded) = decode_text_entry(name, bytes)?;
        if was_transcoded {
            *bytes = normalize_xml_declaration(&text, true).into_bytes();
        }
    }
    let container = entries
        .iter()
        .find(|(name, _, dir)| !dir && name == "META-INF/container.xml")
        .map(|(_, bytes, _)| String::from_utf8_lossy(bytes).into_owned())
        .ok_or_else(|| {
            anyhow::Error::new(NuflowError::new(
                ErrorCode::MissingContainer,
                "Missing META-INF/container.xml",
            ))
        })?;
    let opf_paths = validator::parse_container_rootfiles(&container).map_err(|e| {
        anyhow::Error::new(NuflowError::new(
            ErrorCode::MissingContainer,
            format!("{e:#}"),
        ))
    })?;
    for opf_path in &opf_paths {
        let opf = entries
            .iter()
            .find(|(name, _, dir)| !dir && name == opf_path)
            .map(|(_, bytes, _)| String::from_utf8_lossy(bytes).into_owned())
            .ok_or_else(|| {
                anyhow::Error::new(NuflowError::new(
                    ErrorCode::MissingOpf,
                    format!("Missing rootfile OPF: {opf_path}"),
                ))
            })?;
        let missing = validator::check_required_metadata(&opf).map_err(|e| {
            anyhow::Error::new(NuflowError::new(
                ErrorCode::ValidationFailed,
                format!("Malformed OPF {opf_path}: {e:#}"),
            ))
        })?;
        if !missing.is_empty() {
            return Err(NuflowError::new(
                ErrorCode::ValidationFailed,
                format!(
                    "OPF {opf_path} missing required metadata: {}",
                    missing.join(", ")
                ),
            )
            .into());
        }
    }
    Ok(())
}
