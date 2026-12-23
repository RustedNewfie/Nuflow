use crate::types::{collision_key, Entry, OutputFormat, Settings, Stats};
use anyhow::{bail, Context, Result};
use image::{
    imageops::FilterType, metadata::Orientation, DynamicImage, ExtendedColorType, ImageEncoder,
    ImageFormat, ImageReader, Limits,
};
use std::{
    collections::{HashMap, HashSet},
    io::Cursor,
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
    let slice = bytes.get(offset..offset + 2)?;
    Some(if little_endian {
        u16::from_le_bytes([slice[0], slice[1]])
    } else {
        u16::from_be_bytes([slice[0], slice[1]])
    })
}

fn read_u32_endian(bytes: &[u8], offset: usize, little_endian: bool) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(if little_endian {
        u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]])
    } else {
        u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]])
    })
}

/// Read JPEG EXIF orientation tag (0x0112) from APP1 segment without extra dependencies.
/// Returns 1 when absent, invalid, or non-JPEG.
pub fn read_jpeg_exif_orientation(bytes: &[u8]) -> u8 {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return 1;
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
        if seg_len < 2 || pos + seg_len > bytes.len() {
            break;
        }
        let payload = &bytes[pos + 2..pos + seg_len];
        if marker == 0xE1 && payload.starts_with(b"Exif\0\0") {
            let tiff = &payload[6..];
            let little_endian = match tiff.get(0..2) {
                Some(b"II") => true,
                Some(b"MM") => false,
                _ => return 1,
            };
            if read_u16_endian(tiff, 2, little_endian) != Some(42) {
                return 1;
            }
            let Some(ifd_offset) = read_u32_endian(tiff, 4, little_endian).map(|v| v as usize)
            else {
                return 1;
            };
            let Some(entry_count) =
                read_u16_endian(tiff, ifd_offset, little_endian).map(|v| v as usize)
            else {
                return 1;
            };
            let entries_start = ifd_offset + 2;
            for i in 0..entry_count {
                let Some(entry_off) = entries_start.checked_add(i * 12) else {
                    break;
                };
                if entry_off + 12 > tiff.len() {
                    break;
                }
                let tag = read_u16_endian(tiff, entry_off, little_endian);
                let field_type = read_u16_endian(tiff, entry_off + 2, little_endian);
                let count = read_u32_endian(tiff, entry_off + 4, little_endian);
                if tag == Some(0x0112) && field_type == Some(3) && count == Some(1) {
                    if let Some(orient) = read_u16_endian(tiff, entry_off + 8, little_endian) {
                        if (1..=8).contains(&orient) {
                            return orient as u8;
                        }
                    }
                    return 1;
                }
            }
            return 1;
        }
        pos += seg_len;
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
    let guessed =
        image::guess_format(bytes).with_context(|| format!("Detect image format of {name}"))?;
    if guessed != expected {
        bail!(
            "Image format mismatch: {name} has a .{} extension but contains {guessed:?} data",
            expected.extensions_str().first().copied().unwrap_or("?")
        );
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
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_WIDTH);
    limits.max_image_height = Some(MAX_IMAGE_HEIGHT);
    limits.max_alloc = Some(MAX_IMAGE_ALLOC_BYTES);
    reader.limits(limits);
    let img = reader.decode()?;
    let orientation = read_jpeg_exif_orientation(bytes);
    Ok(apply_exif_orientation(img, orientation))
}

/// Quantize luminance to four exact gray values (0, 85, 170, 255) while preserving alpha.
pub fn apply_eink_grayscale(img: DynamicImage) -> DynamicImage {
    let mut rgba = img.to_rgba8();
    for pixel in rgba.pixels_mut() {
        let y = (0.2126 * pixel[0] as f32 + 0.7152 * pixel[1] as f32 + 0.0722 * pixel[2] as f32)
            .round() as u8;
        let level = ((y as u16 * 3 + 127) / 255) as u8 * 85;
        pixel[0] = level;
        pixel[1] = level;
        pixel[2] = level;
    }
    DynamicImage::ImageRgba8(rgba)
}

pub fn encode_image(img: &DynamicImage, settings: Settings) -> Result<Vec<u8>> {
    match settings.format {
        OutputFormat::Webp => {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            if w == 0 || h == 0 || w > MAX_IMAGE_WIDTH || h > MAX_IMAGE_HEIGHT {
                bail!(
                    "WebP image dimensions {w}x{h} exceed supported bounds (1..={MAX_IMAGE_WIDTH} x 1..={MAX_IMAGE_HEIGHT})"
                );
            }
            let encoder = webp::Encoder::from_rgba(rgba.as_raw(), w, h);
            Ok(if settings.lossless {
                encoder.encode_lossless()
            } else {
                encoder.encode(settings.quality)
            }
            .to_vec())
        }
        OutputFormat::Jpeg => {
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
    let mut refs = HashMap::new();
    let mut lower_names: HashSet<String> = names.iter().map(|n| collision_key(n)).collect();

    for (name, bytes, dir) in entries.iter_mut() {
        if *dir || !is_convertible_image(name) {
            continue;
        }
        let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
        let target = format!("{stem}.{}", settings.format.extension());
        let target_lower = collision_key(&target);
        let same_case_fold = target.eq_ignore_ascii_case(name);
        if target != *name
            && ((!same_case_fold && lower_names.contains(&target_lower)) || names.contains(&target))
        {
            bail!("Target image already exists: {target}");
        }

        ensure_image_format_matches_extension(name, bytes)?;
        let mut img = decode_image_bounded(bytes).with_context(|| format!("Decode {name}"))?;
        if let Some((w, h)) = settings.limits {
            if img.width() > w || img.height() > h {
                img = img.resize(w, h, FilterType::Lanczos3);
                stats.resized += 1;
            }
        }
        if settings.grayscale {
            img = apply_eink_grayscale(img);
            stats.grayscale += 1;
        }

        *bytes = encode_image(&img, settings)?;
        if target != *name {
            refs.insert(name.clone(), target.clone());
            names.insert(target.clone());
            lower_names.insert(target_lower);
            *name = target;
        }
        stats.images += 1;
    }

    Ok(refs)
}
