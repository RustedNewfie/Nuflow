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
    io::{BufReader, Cursor, Read, Seek, SeekFrom, Write},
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

fn stream_len<R: Seek>(r: &mut R) -> Option<u64> {
    let len = r.seek(SeekFrom::End(0)).ok()?;
    r.seek(SeekFrom::Start(0)).ok()?;
    Some(len)
}

fn read_exact_array<const N: usize, R: Read>(r: &mut R) -> Option<[u8; N]> {
    let mut buf = [0u8; N];
    r.read_exact(&mut buf).ok()?;
    Some(buf)
}

fn read_u8<R: Read>(r: &mut R) -> Option<u8> {
    read_exact_array::<1, R>(r).map(|b| b[0])
}

fn read_u16_slice(bytes: &[u8], little_endian: bool) -> Option<u16> {
    let arr: [u8; 2] = bytes.get(0..2)?.try_into().ok()?;
    Some(if little_endian {
        u16::from_le_bytes(arr)
    } else {
        u16::from_be_bytes(arr)
    })
}

fn read_u32_slice(bytes: &[u8], little_endian: bool) -> Option<u32> {
    let arr: [u8; 4] = bytes.get(0..4)?.try_into().ok()?;
    Some(if little_endian {
        u32::from_le_bytes(arr)
    } else {
        u32::from_be_bytes(arr)
    })
}

fn read_u16_stream<R: Read>(r: &mut R, little_endian: bool) -> Option<u16> {
    let arr = read_exact_array::<2, R>(r)?;
    Some(if little_endian {
        u16::from_le_bytes(arr)
    } else {
        u16::from_be_bytes(arr)
    })
}

fn read_u32_stream<R: Read>(r: &mut R, little_endian: bool) -> Option<u32> {
    let arr = read_exact_array::<4, R>(r)?;
    Some(if little_endian {
        u32::from_le_bytes(arr)
    } else {
        u32::from_be_bytes(arr)
    })
}

fn skip_exact<R: Read>(r: &mut R, mut len: usize) -> Option<()> {
    let mut scratch = [0u8; 256];
    while len > 0 {
        let step = len.min(scratch.len());
        r.read_exact(&mut scratch[..step]).ok()?;
        len -= step;
    }
    Some(())
}

/// Parses a TIFF header (`II`/`MM` byte order, magic `42`, IFD0 offset).
fn parse_tiff_header_reader<R: Read + Seek>(r: &mut R) -> Option<(bool, usize)> {
    r.seek(SeekFrom::Start(0)).ok()?;
    let hdr = read_exact_array::<8, R>(r)?;
    let little_endian = match &hdr[0..2] {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    if read_u16_slice(&hdr[2..4], little_endian) != Some(42) {
        return None;
    }
    let ifd0 = read_u32_slice(&hdr[4..8], little_endian)? as usize;
    Some((little_endian, ifd0))
}

/// Walks a single TIFF IFD's 12-byte entries.
/// Returns `None` if the IFD header is unreadable, or `Some(next_ifd)` when visited.
fn visit_tiff_ifd_entries_reader<R: Read + Seek>(
    r: &mut R,
    total_len: u64,
    ifd: usize,
    little_endian: bool,
    mut f: impl FnMut(u16, u16, u32, &[u8; 4], &mut R) -> bool,
) -> Option<Option<usize>> {
    let ifd_u64 = ifd as u64;
    if ifd_u64.checked_add(2)? > total_len {
        return None;
    }
    r.seek(SeekFrom::Start(ifd_u64)).ok()?;
    let count = read_u16_stream(r, little_endian)? as usize;
    let entries_base = ifd_u64.checked_add(2)?;
    for i in 0..count {
        let Some(entry_off) = (i as u64)
            .checked_mul(12)
            .and_then(|off| entries_base.checked_add(off))
        else {
            break;
        };
        if entry_off.checked_add(12).is_none_or(|e| e > total_len) {
            break;
        }
        if r.seek(SeekFrom::Start(entry_off)).is_err() {
            break;
        }
        let Some(entry) = read_exact_array::<12, R>(r) else {
            break;
        };
        let Some(tag) = read_u16_slice(&entry[0..2], little_endian) else {
            break;
        };
        let field_type = read_u16_slice(&entry[2..4], little_endian).unwrap_or(0);
        let field_count = read_u32_slice(&entry[4..8], little_endian).unwrap_or(0);
        let val_or_off: [u8; 4] = [entry[8], entry[9], entry[10], entry[11]];
        if !f(tag, field_type, field_count, &val_or_off, r) {
            return Some(None);
        }
    }
    let Some(next_off) = (count as u64)
        .checked_mul(12)
        .and_then(|off| entries_base.checked_add(off))
    else {
        return Some(None);
    };
    if next_off.checked_add(4).is_none_or(|e| e > total_len) {
        return Some(None);
    }
    if r.seek(SeekFrom::Start(next_off)).is_err() {
        return Some(None);
    }
    Some(read_u32_stream(r, little_endian).map(|v| v as usize))
}

/// Iterates JPEG segments `(marker, payload)` between SOI and SOS/EOI,
/// skipping `0xFF` fill bytes and standalone markers (`0x01`, `0xD0..=0xD7`).
fn visit_jpeg_segments_reader<R: Read + Seek>(
    r: &mut R,
    wants_payload: impl Fn(u8) -> bool,
    mut f: impl FnMut(u8, &[u8]) -> bool,
) {
    let Some(total_len) = stream_len(r) else {
        return;
    };
    if total_len < 4 {
        return;
    }
    let Some([0xFF, 0xD8]) = read_exact_array::<2, R>(r) else {
        return;
    };
    let mut pos = 2u64;
    let mut payload_buf = Vec::new();
    while pos < total_len {
        let mut b = match read_u8(r) {
            Some(v) => v,
            None => break,
        };
        pos += 1;
        while b == 0xFF {
            b = match read_u8(r) {
                Some(v) => v,
                None => return,
            };
            pos += 1;
        }
        let marker = b;
        // Start of Scan (DA) or End of Image (D9) or stuffed zero
        if marker == 0xDA || marker == 0xD9 || marker == 0x00 {
            break;
        }
        // Standalone markers without length
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        let Some(seg_len) = read_u16_stream(r, false).map(|v| v as u64) else {
            break;
        };
        if seg_len < 2 || pos.checked_add(seg_len).is_none_or(|e| e > total_len) {
            break;
        }
        let payload_len = (seg_len - 2) as usize;
        let next_pos = pos + seg_len;
        if wants_payload(marker) {
            payload_buf.resize(payload_len, 0);
            if r.read_exact(&mut payload_buf).is_err() {
                break;
            }
            if !f(marker, &payload_buf) {
                break;
            }
        } else if r.seek(SeekFrom::Start(next_pos)).is_err() {
            break;
        }
        pos = next_pos;
    }
}

/// Read EXIF orientation tag (0x0112) from raw TIFF bytes without extra dependencies.
/// Returns 1 when absent or invalid.
fn read_tiff_exif_orientation(tiff: &[u8]) -> u8 {
    let mut orientation = 1u8;
    let mut tiff_cursor = Cursor::new(tiff);
    if let Some((little_endian, ifd_offset)) = parse_tiff_header_reader(&mut tiff_cursor) {
        let _ = visit_tiff_ifd_entries_reader(
            &mut tiff_cursor,
            tiff.len() as u64,
            ifd_offset,
            little_endian,
            |tag, field_type, count, val_or_off, _| {
                if tag == 0x0112 && field_type == 3 && count == 1 {
                    if let Some(orient) = read_u16_slice(&val_or_off[0..2], little_endian) {
                        if (1..=8).contains(&orient) {
                            orientation = orient as u8;
                        }
                    }
                    return false;
                }
                true
            },
        );
    }
    orientation
}

/// Read JPEG EXIF orientation tag (0x0112) from APP1 segment without extra dependencies.
/// Returns 1 when absent, invalid, or non-JPEG.
pub fn read_jpeg_exif_orientation(bytes: &[u8]) -> u8 {
    let mut orientation = 1u8;
    visit_jpeg_segments_reader(
        &mut Cursor::new(bytes),
        |marker| marker == 0xE1,
        |marker, payload| {
            if marker == 0xE1 && payload.starts_with(b"Exif\0\0") {
                orientation = read_tiff_exif_orientation(&payload[6..]);
                return false;
            }
            true
        },
    );
    orientation
}

fn read_png_exif_orientation(bytes: &[u8]) -> u8 {
    if bytes.len() < 8 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
        return 1;
    }
    let mut pos = 8usize;
    while pos + 8 <= bytes.len() {
        let Some(chunk_len) = read_u32_slice(&bytes[pos..pos + 4], false).map(|v| v as usize)
        else {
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
        if chunk_type == b"eXIf" {
            return read_tiff_exif_orientation(&bytes[payload_start..payload_end]);
        }
        if chunk_type == b"IEND" {
            break;
        }
        pos = next;
    }
    1
}

fn read_webp_exif_orientation(bytes: &[u8]) -> u8 {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
        return 1;
    }
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let fourcc = &bytes[pos..pos + 4];
        let Some(chunk_len) = read_u32_slice(&bytes[pos + 4..pos + 8], true).map(|v| v as usize)
        else {
            break;
        };
        let payload_start = pos + 8;
        let Some(payload_end) = payload_start.checked_add(chunk_len) else {
            break;
        };
        if payload_end > bytes.len() {
            break;
        }
        if fourcc == b"EXIF" {
            let payload = &bytes[payload_start..payload_end];
            let tiff = payload.strip_prefix(b"Exif\0\0").unwrap_or(payload);
            return read_tiff_exif_orientation(tiff);
        }
        let padded = chunk_len.saturating_add(chunk_len & 1);
        let Some(next) = payload_start.checked_add(padded) else {
            break;
        };
        pos = next;
    }
    1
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
    let guessed = image::guess_format(bytes).map_err(|e| {
        NuflowError::new(
            ErrorCode::ImageDecode,
            format!("Detect image format of {name}: {e}"),
        )
    })?;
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
    let detected_format = reader.format();
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_WIDTH);
    limits.max_image_height = Some(MAX_IMAGE_HEIGHT);
    limits.max_alloc = Some(MAX_IMAGE_ALLOC_BYTES);
    reader.limits(limits);
    let img = reader.decode()?;
    let orientation = match detected_format {
        Some(ImageFormat::Jpeg) => read_jpeg_exif_orientation(bytes),
        Some(ImageFormat::Png) => read_png_exif_orientation(bytes),
        Some(ImageFormat::WebP) => read_webp_exif_orientation(bytes),
        Some(ImageFormat::Tiff) => read_tiff_exif_orientation(bytes),
        None if bytes.starts_with(&[0xFF, 0xD8]) => read_jpeg_exif_orientation(bytes),
        _ => 1,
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
        DynamicImage::ImageLumaA8(mut la) => {
            for pixel in la.pixels_mut() {
                pixel[0] = quantize_luma(pixel[0]);
            }
            DynamicImage::ImageLumaA8(la)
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
    // NF2-09: reject the silently-ignored combination here too, so direct
    // callers cannot bypass it. Quality range is intentionally NOT rejected:
    // encoders clamp it (documented, tested behaviour); full validation is
    // `Settings::validate()` / `Settings::checked()`.
    if settings.lossless && settings.format == OutputFormat::Jpeg {
        return Err(NuflowError::new(
            ErrorCode::InvalidSettings,
            "Lossless encoding is not available for JPEG",
        )
        .into());
    }
    let check_bounds = |w: u32, h: u32, fmt: OutputFormat| -> Result<()> {
        if w == 0 || h == 0 || w > MAX_IMAGE_WIDTH || h > MAX_IMAGE_HEIGHT {
            return Err(NuflowError::new(
                ErrorCode::ImageDecode,
                format!(
                    "{} image dimensions {w}x{h} exceed supported bounds (1..={MAX_IMAGE_WIDTH} x 1..={MAX_IMAGE_HEIGHT})",
                    fmt.label()
                ),
            )
            .into());
        }
        Ok(())
    };
    match settings.format {
        OutputFormat::Webp => {
            if !settings.lossless && !settings.quality.is_finite() {
                return Err(NuflowError::new(
                    ErrorCode::InvalidSettings,
                    format!("Invalid WebP quality value: {}", settings.quality),
                )
                .into());
            }
            let finish_webp = |encoder: webp::Encoder<'_>, w: u32, h: u32| -> Result<Vec<u8>> {
                let encoded = if settings.lossless {
                    encoder.encode_lossless()
                } else {
                    encoder.encode(settings.quality.clamp(1.0, 100.0))
                };
                if encoded.is_empty() {
                    return Err(NuflowError::new(
                        ErrorCode::ImageDecode,
                        format!("WebP encoder returned empty output for {w}x{h} image"),
                    )
                    .into());
                }
                Ok(encoded.to_vec())
            };
            match img {
                DynamicImage::ImageRgb8(rgb) => {
                    let (w, h) = rgb.dimensions();
                    check_bounds(w, h, OutputFormat::Webp)?;
                    finish_webp(webp::Encoder::from_rgb(rgb.as_raw(), w, h), w, h)
                }
                DynamicImage::ImageLuma8(_) => {
                    let rgb = img.to_rgb8();
                    let (w, h) = rgb.dimensions();
                    check_bounds(w, h, OutputFormat::Webp)?;
                    finish_webp(webp::Encoder::from_rgb(rgb.as_raw(), w, h), w, h)
                }
                _ => {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    check_bounds(w, h, OutputFormat::Webp)?;
                    finish_webp(webp::Encoder::from_rgba(rgba.as_raw(), w, h), w, h)
                }
            }
        }
        OutputFormat::Jpeg => {
            if !settings.quality.is_finite() {
                return Err(NuflowError::new(
                    ErrorCode::InvalidSettings,
                    format!("Invalid JPEG quality value: {}", settings.quality),
                )
                .into());
            }
            let mut out = Vec::new();
            let quality = settings.quality.round().clamp(1.0, 100.0) as u8;
            let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
            match img {
                DynamicImage::ImageLuma8(luma) => {
                    let (w, h) = luma.dimensions();
                    check_bounds(w, h, OutputFormat::Jpeg)?;
                    encoder.write_image(luma.as_raw(), w, h, ExtendedColorType::L8)?;
                }
                DynamicImage::ImageRgb8(rgb) => {
                    let (w, h) = rgb.dimensions();
                    check_bounds(w, h, OutputFormat::Jpeg)?;
                    encoder.write_image(rgb.as_raw(), w, h, ExtendedColorType::Rgb8)?;
                }
                _ => {
                    // Composite alpha onto white so transparent images do not turn black in JPEG.
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    check_bounds(w, h, OutputFormat::Jpeg)?;
                    let raw = rgba.as_raw();
                    let cap = (w as usize)
                        .checked_mul(h as usize)
                        .and_then(|px| px.checked_mul(3))
                        .unwrap_or(0);
                    let mut rgb = Vec::with_capacity(cap);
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
                    check_bounds(w, h, OutputFormat::Png)?;
                    encoder.write_image(luma.as_raw(), w, h, ExtendedColorType::L8)?;
                }
                DynamicImage::ImageRgb8(rgb) => {
                    let (w, h) = rgb.dimensions();
                    check_bounds(w, h, OutputFormat::Png)?;
                    encoder.write_image(rgb.as_raw(), w, h, ExtendedColorType::Rgb8)?;
                }
                DynamicImage::ImageLumaA8(la) => {
                    let (w, h) = la.dimensions();
                    check_bounds(w, h, OutputFormat::Png)?;
                    let raw = la.as_raw();
                    if raw.as_chunks::<2>().0.iter().all(|px| px[1] == 255) {
                        let cap = (w as usize).checked_mul(h as usize).unwrap_or(0);
                        let mut luma = Vec::with_capacity(cap);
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
                    check_bounds(w, h, OutputFormat::Png)?;
                    let raw = rgba.as_raw();
                    if raw.as_chunks::<4>().0.iter().all(|px| px[3] == 255) {
                        let cap = (w as usize)
                            .checked_mul(h as usize)
                            .and_then(|px| px.checked_mul(3))
                            .unwrap_or(0);
                        let mut rgb = Vec::with_capacity(cap);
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
        let meta_len = file
            .metadata()
            .map_err(|e| {
                anyhow::Error::new(NuflowError::new(
                    ErrorCode::Io,
                    format!("Reading spooled entry {name}: {e}"),
                ))
            })?
            .len();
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
    struct Job {
        idx: usize,
        name: String,
        target: String,
        encoded_bytes: u64,
        est_decoded_bytes: u64,
    }
    // Sequential planning in entry order: identical checks/errors to the
    // former sequential loop, before any conversion starts. Inspects spooled
    // files via streaming headers instead of pre-loading entire payloads.
    let mut jobs: Vec<Job> = Vec::new();
    let mut planned_names: HashSet<String> = names.clone();
    let mut lower_names: HashSet<String> = names.iter().map(|n| collision_key(n)).collect();
    for (idx, (name, bytes, dir)) in entries.iter().enumerate() {
        if *dir || !is_convertible_image(name) {
            continue;
        }
        cancel.check()?;
        let spooled_path = spool.as_deref().and_then(|map| map.get(name));
        let (traits, encoded_bytes, dims) = if let Some(path) = spooled_path {
            let file = std::fs::File::open(path).map_err(|e| {
                anyhow::Error::new(NuflowError::new(
                    ErrorCode::Io,
                    format!("Reading spooled entry {name}: {e}"),
                ))
            })?;
            let meta_len = file
                .metadata()
                .map_err(|e| {
                    anyhow::Error::new(NuflowError::new(
                        ErrorCode::Io,
                        format!("Reading spooled entry {name}: {e}"),
                    ))
                })?
                .len();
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
            let mut reader = BufReader::new(file);
            let mut sniff = [0u8; 4096];
            let sniff_len = read_prefix_up_to(&mut reader, &mut sniff).map_err(|e| {
                anyhow::Error::new(NuflowError::new(
                    ErrorCode::Io,
                    format!("Reading spooled entry {name}: {e}"),
                ))
            })?;
            ensure_image_format_matches_extension(name, &sniff[..sniff_len])?;
            let (traits, pre_dims) = detect_image_traits_and_dims_reader(name, &mut reader);
            let dims = if !traits.must_preserve() {
                pre_dims.or_else(|| {
                    if reader.seek(SeekFrom::Start(0)).is_ok() {
                        ImageReader::new(&mut reader)
                            .with_guessed_format()
                            .ok()
                            .and_then(|mut r| {
                                r.limits(image_limits());
                                r.into_dimensions().ok()
                            })
                    } else {
                        None
                    }
                })
            } else {
                None
            };
            (traits, meta_len, dims)
        } else {
            ensure_image_format_matches_extension(name, bytes)?;
            let (traits, pre_dims) =
                detect_image_traits_and_dims_reader(name, &mut Cursor::new(bytes));
            let dims = if !traits.must_preserve() {
                pre_dims.or_else(|| {
                    ImageReader::new(Cursor::new(bytes))
                        .with_guessed_format()
                        .ok()
                        .and_then(|mut r| {
                            r.limits(image_limits());
                            r.into_dimensions().ok()
                        })
                })
            } else {
                None
            };
            (traits, bytes.len() as u64, dims)
        };
        // NF-02: never silently flatten animation/pages or drop CMYK.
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
        let est_decoded_bytes = dims
            .map(|(w, h)| {
                (w as u64)
                    .saturating_mul(h as u64)
                    .saturating_mul(bytes_per_pixel)
                    .clamp(1, MAX_IMAGE_ALLOC_BYTES)
            })
            .unwrap_or_else(|| {
                encoded_bytes
                    .saturating_mul(bytes_per_pixel)
                    .clamp(1, MAX_IMAGE_ALLOC_BYTES)
            });
        jobs.push(Job {
            idx,
            name: name.clone(),
            target,
            encoded_bytes,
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
    // Bounded parallelism: at most 8 workers, fewer when estimated encoded +
    // decoded footprints are large so concurrent workers stay within budget.
    let peak_per_worker = jobs
        .iter()
        .map(|j| {
            j.est_decoded_bytes
                .saturating_mul(3)
                .saturating_add(j.encoded_bytes.saturating_mul(2))
        })
        .max()
        .unwrap_or(0);
    let by_memory = (512 * 1024 * 1024u64)
        .checked_div(peak_per_worker)
        .map(|v| v.clamp(1, 8) as usize)
        .unwrap_or(8);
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
    // NF2-02: aggregate budget for converted outputs kept in RAM. Outputs
    // above the per-item spool threshold already spool; this also spools
    // later small outputs once cumulative RAM payload passes the budget,
    // instead of retaining e.g. 1,000 x ~4 MiB results until apply.
    let ram_output_bytes = std::sync::atomic::AtomicU64::new(0);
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
        let encoded_len = encoded.len() as u64;
        let payload = if let Some(dir) = spool_dir {
            let should_spool = if encoded_len > crate::pipeline::SPOOL_THRESHOLD_BYTES {
                true
            } else {
                let prev =
                    ram_output_bytes.fetch_add(encoded_len, std::sync::atomic::Ordering::Relaxed);
                if prev.saturating_add(encoded_len) > crate::pipeline::AGGREGATE_RAM_BUDGET_BYTES {
                    ram_output_bytes.fetch_sub(encoded_len, std::sync::atomic::Ordering::Relaxed);
                    true
                } else {
                    false
                }
            };
            if should_spool {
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
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| execute_job(job)));
        match result {
            Ok(Ok(Some(item))) => JobOutcome::Ok(item),
            Ok(Ok(None)) => JobOutcome::Aborted,
            Ok(Err(err)) => {
                aborted.store(true, std::sync::atomic::Ordering::Relaxed);
                JobOutcome::Err(err)
            }
            Err(_) => {
                aborted.store(true, std::sync::atomic::Ordering::Relaxed);
                JobOutcome::Err(
                    NuflowError::new(
                        ErrorCode::ImageDecode,
                        format!("Image worker panicked while decoding {}", job.name),
                    )
                    .into(),
                )
            }
        }
    };
    // NF2-05: work-stealing over all jobs (rayon par_iter) instead of
    // chunks(threads) barriers where one slow image idled its chunk-mates.
    // Concurrency is bounded by a scoped pool sized `threads` (the memory
    // budget above), falling back to sequential if pool creation fails.
    // Results stay in job order (par_iter().collect() is ordered), so apply
    // order, warnings and first-error selection remain deterministic.
    let results: Vec<JobOutcome> = if threads <= 1 {
        jobs.iter().map(run_job).collect()
    } else {
        match rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .thread_name(|i| format!("nuflow-image-{i}"))
            .build()
        {
            Ok(pool) => pool.install(|| jobs.par_iter().map(run_job).collect()),
            Err(_) => jobs.iter().map(run_job).collect(),
        }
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
            names.remove(&job.name);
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

fn read_prefix_up_to<R: Read>(r: &mut R, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut total = 0usize;
    while total < buf.len() {
        let n = r.read(&mut buf[total..])?;
        if n == 0 {
            break;
        }
        total += n;
    }
    Ok(total)
}

fn count_complete_gif_frames<R: Read>(r: &mut R, max_frames: usize) -> usize {
    let Some(header) = read_exact_array::<6, R>(r) else {
        return 0;
    };
    if &header != b"GIF87a" && &header != b"GIF89a" {
        return 0;
    }
    let Some(lsd) = read_exact_array::<7, R>(r) else {
        return 0;
    };
    let packed = lsd[4];
    if packed & 0x80 != 0 {
        let gct_len = 3usize << ((packed & 0x07) + 1);
        if skip_exact(r, gct_len).is_none() {
            return 0;
        }
    }
    let mut frames = 0usize;
    while frames < max_frames {
        let Some(introducer) = read_u8(r) else {
            break;
        };
        match introducer {
            0x3B => break,
            0x21 => {
                if read_u8(r).is_none() {
                    break;
                }
                loop {
                    let Some(sub_len) = read_u8(r) else {
                        return frames;
                    };
                    if sub_len == 0 {
                        break;
                    }
                    if skip_exact(r, sub_len as usize).is_none() {
                        return frames;
                    }
                }
            }
            0x2C => {
                let Some(desc) = read_exact_array::<9, R>(r) else {
                    break;
                };
                if (desc[4] == 0 && desc[5] == 0) || (desc[6] == 0 && desc[7] == 0) {
                    break;
                }
                let img_packed = desc[8];
                if img_packed & 0x80 != 0 {
                    let lct_len = 3usize << ((img_packed & 0x07) + 1);
                    if skip_exact(r, lct_len).is_none() {
                        break;
                    }
                }
                let Some(lzw_min_code_size) = read_u8(r) else {
                    break;
                };
                if !(2..=12).contains(&lzw_min_code_size) {
                    break;
                }
                let mut has_data = false;
                loop {
                    let Some(sub_len) = read_u8(r) else {
                        return frames;
                    };
                    if sub_len == 0 {
                        break;
                    }
                    has_data = true;
                    if skip_exact(r, sub_len as usize).is_none() {
                        return frames;
                    }
                }
                if has_data {
                    frames += 1;
                }
            }
            _ => break,
        }
    }
    frames
}

fn detect_gif_reader<R: Read + Seek>(r: &mut R) -> (ImageTraits, Option<(u32, u32)>) {
    if r.seek(SeekFrom::Start(0)).is_err() {
        return (ImageTraits::default(), None);
    }
    let mut reader = ImageReader::new(BufReader::new(&mut *r));
    reader.set_format(ImageFormat::Gif);
    reader.limits(image_limits());
    let Ok(dims) = reader.into_dimensions() else {
        return (ImageTraits::default(), None);
    };
    if r.seek(SeekFrom::Start(0)).is_err() {
        return (ImageTraits::default(), Some(dims));
    }
    let animated = count_complete_gif_frames(r, 2) > 1;
    (
        ImageTraits {
            animated,
            ..Default::default()
        },
        Some(dims),
    )
}

fn detect_webp_reader<R: Read + Seek>(r: &mut R) -> ImageTraits {
    let mut traits = ImageTraits::default();
    let Some(total_len) = stream_len(r) else {
        return traits;
    };
    if total_len < 12 {
        return traits;
    }
    let Some(header) = read_exact_array::<12, R>(r) else {
        return traits;
    };
    if &header[0..4] != b"RIFF" || &header[8..12] != b"WEBP" {
        return traits;
    }
    let mut pos = 12u64;
    while pos + 8 <= total_len {
        if r.seek(SeekFrom::Start(pos)).is_err() {
            break;
        }
        let Some(chunk_hdr) = read_exact_array::<8, R>(r) else {
            break;
        };
        let fourcc = &chunk_hdr[0..4];
        let Some(chunk_len) = read_u32_slice(&chunk_hdr[4..8], true).map(|v| v as u64) else {
            break;
        };
        let payload_start = pos + 8;
        let Some(payload_end) = payload_start.checked_add(chunk_len) else {
            break;
        };
        if payload_end > total_len {
            break;
        }
        match fourcc {
            b"VP8X" => {
                if chunk_len >= 1 && read_u8(r).is_some_and(|f| f & 0x02 != 0) {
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

fn detect_png_reader<R: Read + Seek>(r: &mut R) -> ImageTraits {
    let mut traits = ImageTraits::default();
    let Some(total_len) = stream_len(r) else {
        return traits;
    };
    if total_len < 8 {
        return traits;
    }
    let Some(sig) = read_exact_array::<8, R>(r) else {
        return traits;
    };
    if &sig != b"\x89PNG\r\n\x1a\n" {
        return traits;
    }
    let mut pos = 8u64;
    while pos + 8 <= total_len {
        if r.seek(SeekFrom::Start(pos)).is_err() {
            break;
        }
        let Some(chunk_hdr) = read_exact_array::<8, R>(r) else {
            break;
        };
        let Some(chunk_len) = read_u32_slice(&chunk_hdr[0..4], false).map(|v| v as u64) else {
            break;
        };
        let chunk_type = &chunk_hdr[4..8];
        let payload_start = pos + 8;
        let Some(payload_end) = payload_start.checked_add(chunk_len) else {
            break;
        };
        let Some(next) = payload_end.checked_add(4) else {
            break;
        };
        if next > total_len {
            break;
        }
        match chunk_type {
            b"IHDR" if chunk_len >= 9 => {
                if let Some(ihdr) = read_exact_array::<9, R>(r) {
                    traits.high_bit_depth = ihdr[8] > 8;
                }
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

fn detect_jpeg_reader<R: Read + Seek>(r: &mut R) -> ImageTraits {
    let mut traits = ImageTraits::default();
    visit_jpeg_segments_reader(
        r,
        |marker| {
            marker == 0xE2
                || matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF)
        },
        |marker, payload| {
            if marker == 0xE2 && payload.starts_with(b"ICC_PROFILE\0") {
                traits.icc_profile = true;
            } else if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF)
                && payload.len() >= 6
            {
                traits.high_bit_depth |= payload[0] > 8;
                traits.cmyk |= payload[5] == 4;
            }
            true
        },
    );
    traits
}

fn detect_tiff_reader<R: Read + Seek>(r: &mut R) -> ImageTraits {
    let mut traits = ImageTraits::default();
    let Some(total_len) = stream_len(r) else {
        return traits;
    };
    let Some((little, mut ifd)) = parse_tiff_header_reader(r) else {
        return traits;
    };
    let mut visited = HashSet::new();
    let mut pages = 0usize;
    // Bound IFD chain walk and break cyclic offsets on corrupt files.
    while ifd != 0 && pages < 64 && visited.insert(ifd) {
        let mut read_any_entry = false;
        let next_ifd = visit_tiff_ifd_entries_reader(
            r,
            total_len,
            ifd,
            little,
            |tag, field_type, field_count, val_or_off, stream| {
                read_any_entry = true;
                match tag {
                    258 => {
                        // BitsPerSample: SHORT (type 3) or LONG (type 4).
                        // Values fit inline in val_or_off only when count * elem_size <= 4;
                        // otherwise val_or_off holds a 32-bit byte offset into the TIFF stream.
                        let elem_size = match field_type {
                            3 => 2usize,
                            4 => 4usize,
                            _ => 0usize,
                        };
                        let field_count = field_count as usize;
                        if elem_size > 0 && field_count > 0 {
                            let inline_bytes = field_count.saturating_mul(elem_size);
                            if inline_bytes <= 4 {
                                for s in 0..field_count.min(2) {
                                    let off = s * elem_size;
                                    let bits = if elem_size == 2 {
                                        read_u16_slice(&val_or_off[off..off + 2], little)
                                            .map(u32::from)
                                    } else {
                                        read_u32_slice(&val_or_off[off..off + 4], little)
                                    };
                                    if bits.is_some_and(|b| b > 8) {
                                        traits.high_bit_depth = true;
                                        break;
                                    }
                                }
                            } else if let Some(base) =
                                read_u32_slice(val_or_off, little).map(|v| v as u64)
                            {
                                for s in 0..field_count.min(64) {
                                    let Some(sample_off) = (s as u64)
                                        .checked_mul(elem_size as u64)
                                        .and_then(|o| base.checked_add(o))
                                    else {
                                        break;
                                    };
                                    if sample_off
                                        .checked_add(elem_size as u64)
                                        .is_none_or(|e| e > total_len)
                                        || stream.seek(SeekFrom::Start(sample_off)).is_err()
                                    {
                                        break;
                                    }
                                    let bits = if elem_size == 2 {
                                        read_u16_stream(stream, little).map(u32::from)
                                    } else {
                                        read_u32_stream(stream, little)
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
                        if read_u16_slice(&val_or_off[0..2], little) == Some(5) {
                            traits.cmyk = true; // Photometric = CMYK
                        }
                    }
                    34675 => traits.icc_profile = true, // ICC profile tag
                    _ => {}
                }
                true
            },
        );
        if read_any_entry {
            pages += 1;
        }
        ifd = next_ifd.flatten().unwrap_or(0);
    }
    traits.multi_page = pages > 1;
    traits
}

fn detect_image_traits_and_dims_reader<R: Read + Seek>(
    name: &str,
    r: &mut R,
) -> (ImageTraits, Option<(u32, u32)>) {
    match expected_image_format(name) {
        Some(ImageFormat::Gif) => detect_gif_reader(r),
        Some(ImageFormat::WebP) => (detect_webp_reader(r), None),
        Some(ImageFormat::Png) => (detect_png_reader(r), None),
        Some(ImageFormat::Jpeg) => (detect_jpeg_reader(r), None),
        Some(ImageFormat::Tiff) => (detect_tiff_reader(r), None),
        _ => (ImageTraits::default(), None),
    }
}

/// Detect animation/pages/color traits from the actual bytes (NF-02).
pub fn detect_image_traits(name: &str, bytes: &[u8]) -> ImageTraits {
    detect_image_traits_and_dims_reader(name, &mut Cursor::new(bytes)).0
}
