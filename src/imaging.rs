use crate::{
    errors::{ErrorCode, NuflowError},
    types::{collision_key, CancelToken, Entry, OutputFormat, Settings, Stats},
};
use anyhow::{bail, Context, Result};
use image::{
    imageops::FilterType, metadata::Orientation, DynamicImage, ExtendedColorType, ImageEncoder,
    ImageFormat, ImageReader, Limits,
};
use rayon::prelude::*;
use std::{
    collections::{HashMap, HashSet},
    io::{Cursor, Read, Write},
    path::Path,
};

pub const MAX_IMAGE_WIDTH: u32 = 16_383;
pub const MAX_IMAGE_HEIGHT: u32 = 16_383;
pub const MAX_IMAGE_ALLOC_BYTES: u64 = 256 * 1024 * 1024;

pub fn is_convertible_image(path: &str) -> bool {
    matches!(
        Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tif" | "tiff" | "webp"
    )
}

fn read_u16_endian(bytes: &[u8], offset: usize, little_endian: bool) -> Option<u16> {
    let end = offset.checked_add(2)?;
    let slice = bytes.get(offset..end)?;
    Some(if little_endian {
        u16::from_le_bytes([slice[0], slice[1]])
    } else {
        u16::from_be_bytes([slice[0], slice[1]])
    })
}

fn read_u32_endian(bytes: &[u8], offset: usize, little_endian: bool) -> Option<u32> {
    let end = offset.checked_add(4)?;
    let slice = bytes.get(offset..end)?;
    Some(if little_endian {
        u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]])
    } else {
        u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]])
    })
}

/// Iterates JPEG segments `(marker, payload)` between SOI and SOS/EOI,
/// skipping `0xFF` fill bytes and standalone markers (`0x01`, `0xD0..=0xD7`).
fn visit_jpeg_segments(bytes: &[u8], mut f: impl FnMut(u8, &[u8]) -> bool) {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return;
    }
    let mut pos = 2usize;
    while pos < bytes.len() {
        while pos < bytes.len() && bytes[pos] == 0xFF {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        let marker = bytes[pos];
        pos += 1;
        // Start of Scan (DA) or End of Image (D9) or stuffed zero
        if marker == 0xDA || marker == 0xD9 || marker == 0x00 {
            break;
        }
        // Standalone markers without length
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        let Some(seg_len) = read_u16_endian(bytes, pos, false).map(|v| v as usize) else {
            break;
        };
        if seg_len < 2 || pos.checked_add(seg_len).is_none_or(|e| e > bytes.len()) {
            break;
        }
        let payload = &bytes[pos + 2..pos + seg_len];
        if !f(marker, payload) {
            break;
        }
        pos += seg_len;
    }
}

/// Read JPEG EXIF orientation tag (0x0112) from APP1 segment without extra dependencies.
/// Returns 1 when absent, invalid, or non-JPEG.
pub fn read_jpeg_exif_orientation(bytes: &[u8]) -> u8 {
    let mut orientation = 1u8;
    visit_jpeg_segments(bytes, |marker, payload| {
        if marker == 0xE1 && payload.starts_with(b"Exif\0\0") {
            let tiff = &payload[6..];
            let little_endian = match tiff.get(0..2) {
                Some(b"II") => true,
                Some(b"MM") => false,
                _ => return false,
            };
            if read_u16_endian(tiff, 2, little_endian) != Some(42) {
                return false;
            }
            let Some(ifd_offset) = read_u32_endian(tiff, 4, little_endian).map(|v| v as usize)
            else {
                return false;
            };
            let Some(entry_count) =
                read_u16_endian(tiff, ifd_offset, little_endian).map(|v| v as usize)
            else {
                return false;
            };
            let Some(entries_start) = ifd_offset.checked_add(2) else {
                return false;
            };
            for i in 0..entry_count {
                let Some(entry_off) = i
                    .checked_mul(12)
                    .and_then(|off| entries_start.checked_add(off))
                else {
                    break;
                };
                if entry_off.checked_add(12).is_none_or(|e| e > tiff.len()) {
                    break;
                }
                let tag = read_u16_endian(tiff, entry_off, little_endian);
                let field_type = read_u16_endian(tiff, entry_off + 2, little_endian);
                let count = read_u32_endian(tiff, entry_off + 4, little_endian);
                if tag == Some(0x0112) && field_type == Some(3) && count == Some(1) {
                    if let Some(orient) = read_u16_endian(tiff, entry_off + 8, little_endian) {
                        if (1..=8).contains(&orient) {
                            orientation = orient as u8;
                        }
                    }
                    return false;
                }
            }
            return false;
        }
        true
    });
    orientation
}

fn apply_exif_orientation(mut img: DynamicImage, orientation: u8) -> DynamicImage {
    if let Some(orient) = Orientation::from_exif(orientation) {
        img.apply_orientation(orient);
    }
    img
}

/// Image formats Nuflow intentionally decodes (matches the `image` crate
/// features enabled in Cargo.toml and `is_convertible_image` extensions).
fn is_supported_image_format(format: ImageFormat) -> bool {
    matches!(
        format,
        ImageFormat::Jpeg
            | ImageFormat::Png
            | ImageFormat::Gif
            | ImageFormat::Bmp
            | ImageFormat::Tiff
            | ImageFormat::WebP
    )
}

fn expected_image_format(path: &str) -> Option<ImageFormat> {
    match Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
        "png" => Some(ImageFormat::Png),
        "gif" => Some(ImageFormat::Gif),
        "bmp" => Some(ImageFormat::Bmp),
        "tif" | "tiff" => Some(ImageFormat::Tiff),
        "webp" => Some(ImageFormat::WebP),
        _ => None,
    }
}

/// Reject images whose actual (sniffed) format does not match the file
/// extension family, so a misnamed file cannot reach an unintended decoder.
pub fn ensure_image_format_matches_extension(name: &str, bytes: &[u8]) -> Result<()> {
    let expected = expected_image_format(name)
        .ok_or_else(|| anyhow::anyhow!("Unsupported image extension: {name}"))?;
    let guessed =
        image::guess_format(bytes).with_context(|| format!("Detect image format of {name}"))?;
    if guessed != expected {
        return Err(NuflowError::new(
            ErrorCode::ImageFormatMismatch,
            format!(
                "Image format mismatch: {name} has a .{} extension but contains {guessed:?} data",
                expected.extensions_str().first().copied().unwrap_or("?")
            ),
        )
        .into());
    }
    Ok(())
}

pub fn decode_image_bounded(bytes: &[u8]) -> Result<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .context("Detect image format")?;
    if let Some(format) = reader.format() {
        if !is_supported_image_format(format) {
            bail!("Unsupported image format: {format:?}");
        }
    }
    let is_jpeg = reader.format() == Some(ImageFormat::Jpeg) || bytes.starts_with(&[0xFF, 0xD8]);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_WIDTH);
    limits.max_image_height = Some(MAX_IMAGE_HEIGHT);
    limits.max_alloc = Some(MAX_IMAGE_ALLOC_BYTES);
    reader.limits(limits);
    let img = reader.decode()?;
    let orientation = if is_jpeg {
        read_jpeg_exif_orientation(bytes)
    } else {
        1
    };
    Ok(apply_exif_orientation(img, orientation))
}

/// Quantize luminance to four exact gray values (0, 85, 170, 255) while preserving alpha.
pub fn apply_eink_grayscale(img: DynamicImage) -> DynamicImage {
    fn quantize_luma(y: u8) -> u8 {
        ((y as u16 * 3 + 127) / 255) as u8 * 85
    }
    match img {
        DynamicImage::ImageLuma8(mut luma) => {
            for pixel in luma.pixels_mut() {
                pixel[0] = quantize_luma(pixel[0]);
            }
            DynamicImage::ImageLuma8(luma)
        }
        DynamicImage::ImageRgb8(mut rgb) => {
            for pixel in rgb.pixels_mut() {
                let y = (0.2126 * pixel[0] as f32
                    + 0.7152 * pixel[1] as f32
                    + 0.0722 * pixel[2] as f32)
                    .round() as u8;
                let level = quantize_luma(y);
                pixel[0] = level;
                pixel[1] = level;
                pixel[2] = level;
            }
            DynamicImage::ImageRgb8(rgb)
        }
        other => {
            let mut rgba = other.to_rgba8();
            for pixel in rgba.pixels_mut() {
                let y = (0.2126 * pixel[0] as f32
                    + 0.7152 * pixel[1] as f32
                    + 0.0722 * pixel[2] as f32)
                    .round() as u8;
                let level = quantize_luma(y);
                pixel[0] = level;
                pixel[1] = level;
                pixel[2] = level;
            }
            DynamicImage::ImageRgba8(rgba)
        }
    }
}

pub fn encode_image(img: &DynamicImage, settings: Settings) -> Result<Vec<u8>> {
    match settings.format {
        OutputFormat::Webp => {
            if !settings.lossless && !settings.quality.is_finite() {
                bail!("Invalid WebP quality value: {}", settings.quality);
            }
            let check_bounds = |w: u32, h: u32| -> Result<()> {
                if w == 0 || h == 0 || w > MAX_IMAGE_WIDTH || h > MAX_IMAGE_HEIGHT {
                    bail!(
                        "WebP image dimensions {w}x{h} exceed supported bounds (1..={MAX_IMAGE_WIDTH} x 1..={MAX_IMAGE_HEIGHT})"
                    );
                }
                Ok(())
            };
            let finish_webp = |encoder: webp::Encoder<'_>, w: u32, h: u32| -> Result<Vec<u8>> {
                let encoded = if settings.lossless {
                    encoder.encode_lossless()
                } else {
                    encoder.encode(settings.quality.clamp(1.0, 100.0))
                };
                if encoded.is_empty() {
                    bail!("WebP encoder returned empty output for {w}x{h} image");
                }
                Ok(encoded.to_vec())
            };
            match img {
                DynamicImage::ImageRgb8(rgb) => {
                    let (w, h) = rgb.dimensions();
                    check_bounds(w, h)?;
                    finish_webp(webp::Encoder::from_rgb(rgb.as_raw(), w, h), w, h)
                }
                DynamicImage::ImageLuma8(_) => {
                    let rgb = img.to_rgb8();
                    let (w, h) = rgb.dimensions();
                    check_bounds(w, h)?;
                    finish_webp(webp::Encoder::from_rgb(rgb.as_raw(), w, h), w, h)
                }
                _ => {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    check_bounds(w, h)?;
                    finish_webp(webp::Encoder::from_rgba(rgba.as_raw(), w, h), w, h)
                }
            }
        }
        OutputFormat::Jpeg => {
            if !settings.quality.is_finite() {
                bail!("Invalid JPEG quality value: {}", settings.quality);
            }
            let mut out = Vec::new();
            let quality = settings.quality.round().clamp(1.0, 100.0) as u8;
            let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
            match img {
                DynamicImage::ImageLuma8(luma) => {
                    let (w, h) = luma.dimensions();
                    encoder.write_image(luma.as_raw(), w, h, ExtendedColorType::L8)?;
                }
                DynamicImage::ImageRgb8(rgb) => {
                    let (w, h) = rgb.dimensions();
                    encoder.write_image(rgb.as_raw(), w, h, ExtendedColorType::Rgb8)?;
                }
                _ => {
                    // Composite alpha onto white so transparent images do not turn black in JPEG.
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    let raw = rgba.as_raw();
                    let mut rgb = Vec::with_capacity((w as usize) * (h as usize) * 3);
                    for px in raw.as_chunks::<4>().0 {
                        let a = px[3];
                        if a == 255 {
                            rgb.push(px[0]);
                            rgb.push(px[1]);
                            rgb.push(px[2]);
                        } else {
                            let a_u = a as u32;
                            let inv = 255 - a_u;
                            rgb.push(((px[0] as u32 * a_u + 255 * inv + 127) / 255) as u8);
                            rgb.push(((px[1] as u32 * a_u + 255 * inv + 127) / 255) as u8);
                            rgb.push(((px[2] as u32 * a_u + 255 * inv + 127) / 255) as u8);
                        }
                    }
                    encoder.write_image(&rgb, w, h, ExtendedColorType::Rgb8)?;
                }
            }
            Ok(out)
        }
        OutputFormat::Png => {
            let mut out = Vec::new();
            let encoder = image::codecs::png::PngEncoder::new(&mut out);
            match img {
                DynamicImage::ImageLuma8(luma) => {
                    let (w, h) = luma.dimensions();
                    encoder.write_image(luma.as_raw(), w, h, ExtendedColorType::L8)?;
                }
                DynamicImage::ImageRgb8(rgb) => {
                    let (w, h) = rgb.dimensions();
                    encoder.write_image(rgb.as_raw(), w, h, ExtendedColorType::Rgb8)?;
                }
                DynamicImage::ImageLumaA8(la) => {
                    let (w, h) = la.dimensions();
                    let raw = la.as_raw();
                    if raw.as_chunks::<2>().0.iter().all(|px| px[1] == 255) {
                        let mut luma = Vec::with_capacity((w as usize) * (h as usize));
                        for px in raw.as_chunks::<2>().0 {
                            luma.push(px[0]);
                        }
                        encoder.write_image(&luma, w, h, ExtendedColorType::L8)?;
                    } else {
                        encoder.write_image(raw, w, h, ExtendedColorType::La8)?;
                    }
                }
                _ => {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    let raw = rgba.as_raw();
                    if raw.as_chunks::<4>().0.iter().all(|px| px[3] == 255) {
                        let mut rgb = Vec::with_capacity((w as usize) * (h as usize) * 3);
                        for px in raw.as_chunks::<4>().0 {
                            rgb.push(px[0]);
                            rgb.push(px[1]);
                            rgb.push(px[2]);
                        }
                        encoder.write_image(&rgb, w, h, ExtendedColorType::Rgb8)?;
                    } else {
                        encoder.write_image(raw, w, h, ExtendedColorType::Rgba8)?;
                    }
                }
            }
            Ok(out)
        }
    }
}

pub fn convert_entries(
    entries: &mut [Entry],
    names: &mut HashSet<String>,
    settings: Settings,
    stats: &mut Stats,
) -> Result<HashMap<String, String>> {
    convert_entries_cancellable(entries, names, settings, stats, &CancelToken::new())
}

pub fn convert_entries_cancellable(
    entries: &mut [Entry],
    names: &mut HashSet<String>,
    settings: Settings,
    stats: &mut Stats,
    cancel: &CancelToken,
) -> Result<HashMap<String, String>> {
    convert_entries_spooled(entries, names, settings, stats, cancel, None)
}

/// NF-01/NF-06: like `convert_entries_cancellable`, but large entries may be
/// spooled to temp files (`spool`, keyed by entry name, placeholder bytes in
/// `entries`) and are materialized one per worker; converted outputs above
/// the spool threshold are spooled back to `spool_dir` instead of being kept
/// in RAM. Conversion runs on a bounded rayon pool; planning (format/trait/
/// collision checks) and applying results stay sequential in entry order, so
/// output order, warnings, stats and the first reported error are
/// deterministic regardless of thread scheduling.
pub(crate) fn convert_entries_spooled(
    entries: &mut [Entry],
    names: &mut HashSet<String>,
    settings: Settings,
    stats: &mut Stats,
    cancel: &CancelToken,
    spool: Option<(&mut HashMap<String, tempfile::TempPath>, &Path)>,
) -> Result<HashMap<String, String>> {
    let (mut spool, spool_dir) = match spool {
        Some((map, dir)) => (Some(map), Some(dir)),
        None => (None, None),
    };
    let read_spooled_bounded = |path: &Path, name: &str| -> Result<Vec<u8>> {
        let file = std::fs::File::open(path).map_err(|e| {
            anyhow::Error::new(NuflowError::new(
                ErrorCode::Io,
                format!("Reading spooled entry {name}: {e}"),
            ))
        })?;
        let meta_len = file.metadata().map(|m| m.len()).unwrap_or(0);
        if meta_len > crate::pipeline::MAX_ZIP_ENTRY_BYTES {
            return Err(NuflowError::new(
                ErrorCode::UnsafeArchive,
                format!(
                    "Spooled entry exceeds size limit ({} bytes): {name}",
                    crate::pipeline::MAX_ZIP_ENTRY_BYTES
                ),
            )
            .into());
        }
        let mut out = Vec::new();
        let cap = crate::pipeline::MAX_ZIP_ENTRY_BYTES.saturating_add(1);
        file.take(cap).read_to_end(&mut out).map_err(|e| {
            anyhow::Error::new(NuflowError::new(
                ErrorCode::Io,
                format!("Reading spooled entry {name}: {e}"),
            ))
        })?;
        if out.len() as u64 > crate::pipeline::MAX_ZIP_ENTRY_BYTES {
            return Err(NuflowError::new(
                ErrorCode::UnsafeArchive,
                format!(
                    "Spooled entry exceeds size limit ({} bytes): {name}",
                    crate::pipeline::MAX_ZIP_ENTRY_BYTES
                ),
            )
            .into());
        }
        Ok(out)
    };
    let load = |name: &str, bytes: &[u8]| -> Result<Vec<u8>> {
        match spool.as_deref().and_then(|map| map.get(name)) {
            Some(path) => read_spooled_bounded(path, name),
            None => Ok(bytes.to_vec()),
        }
    };

    struct Job {
        idx: usize,
        name: String,
        target: String,
        est_decoded_bytes: u64,
    }
    // Sequential planning in entry order: identical checks/errors to the
    // former sequential loop, before any conversion starts.
    let mut jobs: Vec<Job> = Vec::new();
    let mut planned_names: HashSet<String> = names.clone();
    let mut lower_names: HashSet<String> = names.iter().map(|n| collision_key(n)).collect();
    for (idx, (name, bytes, dir)) in entries.iter().enumerate() {
        if *dir || !is_convertible_image(name) {
            continue;
        }
        cancel.check()?;
        let owned;
        let data: &[u8] = match spool.as_deref().and_then(|map| map.get(name)) {
            Some(_) => {
                owned = load(name, bytes)?;
                &owned
            }
            None => bytes,
        };
        ensure_image_format_matches_extension(name, data)?;
        // NF-02: never silently flatten animation/pages or drop CMYK.
        let traits = detect_image_traits(name, data);
        if traits.must_preserve() {
            stats.images_preserved += 1;
            stats.warnings.push(format!(
                "Preserved {name} unchanged ({})",
                traits.describe().join(", ")
            ));
            continue;
        }
        if traits.high_bit_depth || traits.icc_profile {
            stats.warnings.push(format!(
                "Converted {name} to 8-bit sRGB ({} not retained)",
                traits.describe().join(", ")
            ));
        }
        let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
        let target = format!("{stem}.{}", settings.format.extension());
        let target_lower = collision_key(&target);
        let same_case_fold = target.eq_ignore_ascii_case(name);
        if target != *name
            && ((!same_case_fold && lower_names.contains(&target_lower))
                || planned_names.contains(&target))
        {
            return Err(NuflowError::new(
                ErrorCode::TargetExists,
                format!("Target image already exists: {target}"),
            )
            .into());
        }
        planned_names.insert(target.clone());
        lower_names.insert(target_lower);
        let bytes_per_pixel = if traits.high_bit_depth { 8u64 } else { 4u64 };
        let est_decoded_bytes = ImageReader::new(Cursor::new(data))
            .with_guessed_format()
            .ok()
            .and_then(|mut reader| {
                reader.limits(image_limits());
                reader.into_dimensions().ok()
            })
            .map(|(w, h)| {
                (w as u64)
                    .saturating_mul(h as u64)
                    .saturating_mul(bytes_per_pixel)
                    .clamp(1, MAX_IMAGE_ALLOC_BYTES)
            })
            .unwrap_or_else(|| (data.len() as u64).saturating_mul(bytes_per_pixel).max(1));
        jobs.push(Job {
            idx,
            name: name.clone(),
            target,
            est_decoded_bytes,
        });
    }

    enum ConvertedPayload {
        Ram(Vec<u8>),
        Spooled(tempfile::TempPath),
    }
    struct Converted {
        payload: ConvertedPayload,
        resized: bool,
        grayscale: bool,
    }
    enum JobOutcome {
        Ok(Converted),
        Err(anyhow::Error),
        Aborted,
    }
    // Bounded parallelism: at most 8 workers, fewer when estimated decoded
    // RGBA footprints are large so concurrent decode allocations stay bounded.
    let max_decoded = jobs.iter().map(|j| j.est_decoded_bytes).max().unwrap_or(0);
    // Budget ~3x decoded bytes per worker to cover concurrent decode + resize/grayscale + encode buffers.
    let peak_per_worker = max_decoded.saturating_mul(3);
    let by_memory = (512 * 1024 * 1024u64)
        .checked_div(peak_per_worker)
        .unwrap_or(8)
        .clamp(1, 8) as usize;
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 8)
        .min(by_memory)
        .min(jobs.len().max(1));
    let spool_paths: HashMap<String, std::path::PathBuf> = spool
        .as_deref()
        .map(|map| {
            map.iter()
                .map(|(n, p)| (n.clone(), p.to_path_buf()))
                .collect()
        })
        .unwrap_or_default();
    let aborted = std::sync::atomic::AtomicBool::new(false);
    let execute_job = |job: &Job| -> Result<Option<Converted>> {
        cancel.check()?;
        if aborted.load(std::sync::atomic::Ordering::Relaxed) {
            return Ok(None);
        }
        let owned;
        let data: &[u8] = match spool_paths.get(&job.name) {
            Some(path) => {
                owned = read_spooled_bounded(path, &job.name)?;
                &owned
            }
            None => &entries[job.idx].1,
        };
        let mut img = decode_image_bounded(data).map_err(|e| {
            anyhow::Error::new(NuflowError::new(
                ErrorCode::ImageDecode,
                format!("Decode {}: {e:#}", job.name),
            ))
        })?;
        let mut resized = false;
        if let Some((w, h)) = settings.limits {
            if img.width() > w || img.height() > h {
                img = img.resize(w, h, FilterType::Lanczos3);
                resized = true;
            }
        }
        let mut grayscale = false;
        if settings.grayscale {
            img = apply_eink_grayscale(img);
            grayscale = true;
        }
        cancel.check()?;
        if aborted.load(std::sync::atomic::Ordering::Relaxed) {
            return Ok(None);
        }
        let encoded = encode_image(&img, settings)?;
        let payload = if let Some(dir) = spool_dir {
            if encoded.len() as u64 > crate::pipeline::SPOOL_THRESHOLD_BYTES {
                let mut tmp = tempfile::Builder::new()
                    .prefix(".nuflow-spool-")
                    .tempfile_in(dir)
                    .map_err(|e| {
                        anyhow::Error::new(NuflowError::new(
                            ErrorCode::Io,
                            format!("Creating spooled output for {}: {e}", job.target),
                        ))
                    })?;
                tmp.write_all(&encoded)
                    .and_then(|_| tmp.flush())
                    .map_err(|e| {
                        anyhow::Error::new(NuflowError::new(
                            ErrorCode::Io,
                            format!("Writing spooled output for {}: {e}", job.target),
                        ))
                    })?;
                ConvertedPayload::Spooled(tmp.into_temp_path())
            } else {
                ConvertedPayload::Ram(encoded)
            }
        } else {
            ConvertedPayload::Ram(encoded)
        };
        Ok(Some(Converted {
            payload,
            resized,
            grayscale,
        }))
    };
    let run_job = |job: &Job| -> JobOutcome {
        match execute_job(job) {
            Ok(Some(item)) => JobOutcome::Ok(item),
            Ok(None) => JobOutcome::Aborted,
            Err(err) => {
                aborted.store(true, std::sync::atomic::Ordering::Relaxed);
                JobOutcome::Err(err)
            }
        }
    };
    // par_iter().map().collect() preserves job order.
    let results: Vec<JobOutcome> = if threads <= 1 {
        jobs.iter().map(run_job).collect()
    } else {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .context("Building image conversion thread pool")?;
        pool.install(|| jobs.par_iter().map(run_job).collect())
    };

    // Sequential apply in entry order; first real error in entry order wins and
    // no entry has been mutated yet.
    let mut converted = Vec::with_capacity(results.len());
    let mut first_err: Option<anyhow::Error> = None;
    for outcome in results {
        match outcome {
            JobOutcome::Ok(item) => {
                if first_err.is_none() {
                    converted.push(item);
                }
            }
            JobOutcome::Err(err) => {
                if first_err.is_none() {
                    first_err = Some(err);
                }
            }
            JobOutcome::Aborted => {}
        }
    }
    if let Some(err) = first_err {
        return Err(err);
    }
    if converted.len() != jobs.len() {
        bail!("Image conversion ended before all entries completed");
    }
    let mut refs = HashMap::new();
    for (job, out) in jobs.into_iter().zip(converted) {
        if out.resized {
            stats.resized += 1;
        }
        if out.grayscale {
            stats.grayscale += 1;
        }
        if let Some(map) = spool.as_deref_mut() {
            map.remove(&job.name);
        }
        let entry = &mut entries[job.idx];
        match out.payload {
            ConvertedPayload::Spooled(tmp) => {
                if let Some(map) = spool.as_deref_mut() {
                    map.insert(job.target.clone(), tmp);
                }
                entry.1 = Vec::new();
            }
            ConvertedPayload::Ram(bytes) => {
                entry.1 = bytes;
            }
        }
        if job.target != job.name {
            refs.insert(job.name.clone(), job.target.clone());
            names.insert(job.target.clone());
            entry.0 = job.target;
        }
        stats.images += 1;
    }
    Ok(refs)
}

/// Content that conversion would silently lose or alter (NF-02).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ImageTraits {
    pub animated: bool,
    pub multi_page: bool,
    pub cmyk: bool,
    pub high_bit_depth: bool,
    pub icc_profile: bool,
}

impl ImageTraits {
    /// Animated/multi-page/CMYK images are preserved byte-identical.
    pub fn must_preserve(self) -> bool {
        self.animated || self.multi_page || self.cmyk
    }
    pub fn describe(self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.animated {
            out.push("animated");
        }
        if self.multi_page {
            out.push("multi-page");
        }
        if self.cmyk {
            out.push("CMYK");
        }
        if self.high_bit_depth {
            out.push("16-bit");
        }
        if self.icc_profile {
            out.push("ICC profile");
        }
        out
    }
}

fn image_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_WIDTH);
    limits.max_image_height = Some(MAX_IMAGE_HEIGHT);
    limits.max_alloc = Some(MAX_IMAGE_ALLOC_BYTES);
    limits
}

fn detect_gif(bytes: &[u8]) -> ImageTraits {
    use image::{AnimationDecoder, ImageDecoder};
    let mut reader = ImageReader::new(Cursor::new(bytes));
    reader.set_format(ImageFormat::Gif);
    reader.limits(image_limits());
    if reader.into_dimensions().is_err() {
        return ImageTraits::default();
    }
    let animated = image::codecs::gif::GifDecoder::new(Cursor::new(bytes))
        .and_then(|mut d| {
            d.set_limits(image_limits())?;
            let mut ok_frames = 0usize;
            for frame in d.into_frames().take(2) {
                if frame.is_ok() {
                    ok_frames += 1;
                } else {
                    return Ok(false);
                }
            }
            Ok(ok_frames > 1)
        })
        .unwrap_or(false);
    ImageTraits {
        animated,
        ..Default::default()
    }
}

fn detect_webp(bytes: &[u8]) -> ImageTraits {
    let mut traits = ImageTraits::default();
    if bytes.get(0..4) != Some(b"RIFF") || bytes.get(8..12) != Some(b"WEBP") {
        return traits;
    }
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let fourcc = &bytes[pos..pos + 4];
        let Some(chunk_len) = read_u32_endian(bytes, pos + 4, true).map(|v| v as usize) else {
            break;
        };
        let payload_start = pos + 8;
        let Some(payload_end) = payload_start.checked_add(chunk_len) else {
            break;
        };
        if payload_end > bytes.len() {
            break;
        }
        match fourcc {
            b"VP8X" => {
                if bytes.get(payload_start).is_some_and(|f| f & 0x02 != 0) {
                    traits.animated = true;
                }
            }
            b"ANIM" => traits.animated = true,
            b"ICCP" => traits.icc_profile = true,
            _ => {}
        }
        let padded = chunk_len.saturating_add(chunk_len & 1);
        let Some(next) = payload_start.checked_add(padded) else {
            break;
        };
        pos = next;
    }
    traits
}

fn detect_png(bytes: &[u8]) -> ImageTraits {
    let mut traits = ImageTraits::default();
    if bytes.get(0..8) != Some(b"\x89PNG\r\n\x1a\n") {
        return traits;
    }
    let mut pos = 8usize;
    while pos + 8 <= bytes.len() {
        let Some(chunk_len) = read_u32_endian(bytes, pos, false).map(|v| v as usize) else {
            break;
        };
        let chunk_type = &bytes[pos + 4..pos + 8];
        let payload_start = pos + 8;
        let Some(payload_end) = payload_start.checked_add(chunk_len) else {
            break;
        };
        let Some(next) = payload_end.checked_add(4) else {
            break;
        };
        if next > bytes.len() {
            break;
        }
        match chunk_type {
            b"IHDR" if chunk_len >= 9 => {
                traits.high_bit_depth = bytes[payload_start + 8] > 8;
            }
            b"acTL" => traits.animated = true,
            b"iCCP" => traits.icc_profile = true,
            b"IDAT" | b"IEND" => break,
            _ => {}
        }
        pos = next;
    }
    traits
}

fn detect_jpeg(bytes: &[u8]) -> ImageTraits {
    let mut traits = ImageTraits::default();
    visit_jpeg_segments(bytes, |marker, payload| {
        if marker == 0xE2 && payload.starts_with(b"ICC_PROFILE\0") {
            traits.icc_profile = true;
        } else if matches!(marker, 0xC0..=0xC3 | 0xC9..=0xCB) && payload.len() >= 6 {
            traits.high_bit_depth |= payload[0] > 8;
            traits.cmyk |= payload[5] == 4;
        }
        true
    });
    traits
}

fn detect_tiff(bytes: &[u8]) -> ImageTraits {
    let mut traits = ImageTraits::default();
    let little = match bytes.get(0..2) {
        Some(b"II") => true,
        Some(b"MM") => false,
        _ => return traits,
    };
    if read_u16_endian(bytes, 2, little) != Some(42) {
        return traits;
    }
    let mut ifd = read_u32_endian(bytes, 4, little).unwrap_or(0) as usize;
    let mut visited = HashSet::new();
    let mut pages = 0usize;
    // Bound IFD chain walk and break cyclic offsets on corrupt files.
    while ifd != 0 && pages < 64 && visited.insert(ifd) {
        let Some(count) = read_u16_endian(bytes, ifd, little).map(|v| v as usize) else {
            break;
        };
        pages += 1;
        let Some(entries_base) = ifd.checked_add(2) else {
            break;
        };
        for i in 0..count {
            let Some(off) = i.checked_mul(12).and_then(|o| entries_base.checked_add(o)) else {
                break;
            };
            if off.checked_add(12).is_none_or(|e| e > bytes.len()) {
                break;
            }
            let Some(tag) = read_u16_endian(bytes, off, little) else {
                break;
            };
            let field_type = read_u16_endian(bytes, off + 2, little).unwrap_or(0);
            let field_count = read_u32_endian(bytes, off + 4, little).unwrap_or(0) as usize;
            match tag {
                258 => {
                    // BitsPerSample: SHORT (type 3) or LONG (type 4).
                    // Values fit inline in off+8..off+12 only when count * elem_size <= 4;
                    // otherwise off+8 holds a 32-bit byte offset into the TIFF buffer.
                    let elem_size = match field_type {
                        3 => 2usize,
                        4 => 4usize,
                        _ => 0usize,
                    };
                    if elem_size > 0 && field_count > 0 {
                        let inline_bytes = field_count.saturating_mul(elem_size);
                        let base = if inline_bytes <= 4 {
                            Some(off + 8)
                        } else {
                            read_u32_endian(bytes, off + 8, little).map(|v| v as usize)
                        };
                        if let Some(base) = base {
                            for s in 0..field_count.min(64) {
                                let Some(sample_off) =
                                    s.checked_mul(elem_size).and_then(|o| base.checked_add(o))
                                else {
                                    break;
                                };
                                let bits = if elem_size == 2 {
                                    read_u16_endian(bytes, sample_off, little).map(u32::from)
                                } else {
                                    read_u32_endian(bytes, sample_off, little)
                                };
                                let Some(bits) = bits else {
                                    break;
                                };
                                if bits > 8 {
                                    traits.high_bit_depth = true;
                                    break;
                                }
                            }
                        }
                    }
                }
                262 if field_type == 3 && field_count == 1 => {
                    if read_u16_endian(bytes, off + 8, little) == Some(5) {
                        traits.cmyk = true; // Photometric = CMYK
                    }
                }
                34675 => traits.icc_profile = true, // ICC profile tag
                _ => {}
            }
        }
        let Some(next_off) = count
            .checked_mul(12)
            .and_then(|o| entries_base.checked_add(o))
        else {
            break;
        };
        ifd = read_u32_endian(bytes, next_off, little).unwrap_or(0) as usize;
    }
    traits.multi_page = pages > 1;
    traits
}

/// Detect animation/pages/color traits from the actual bytes (NF-02).
pub fn detect_image_traits(name: &str, bytes: &[u8]) -> ImageTraits {
    match expected_image_format(name) {
        Some(ImageFormat::Gif) => detect_gif(bytes),
        Some(ImageFormat::WebP) => detect_webp(bytes),
        Some(ImageFormat::Png) => detect_png(bytes),
        Some(ImageFormat::Jpeg) => detect_jpeg(bytes),
        Some(ImageFormat::Tiff) => detect_tiff(bytes),
        _ => ImageTraits::default(),
    }
}
