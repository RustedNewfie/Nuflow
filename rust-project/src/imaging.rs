use crate::types::{Entry, OutputFormat, Settings, Stats};
use anyhow::{bail, Context, Result};
use image::{imageops::FilterType, DynamicImage, ExtendedColorType, ImageEncoder};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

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
            let encoder = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());
            Ok(if settings.lossless {
                encoder.encode_lossless()
            } else {
                encoder.encode(settings.quality)
            }
            .to_vec())
        }
        OutputFormat::Jpeg => {
            // Composite alpha onto white so transparent images do not turn black in JPEG.
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let mut rgb = image::RgbImage::new(w, h);
            for (x, y, px) in rgba.enumerate_pixels() {
                let a = px[3] as f32 / 255.0;
                let inv = 1.0 - a;
                let r = (px[0] as f32 * a + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
                let g = (px[1] as f32 * a + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
                let b = (px[2] as f32 * a + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
                rgb.put_pixel(x, y, image::Rgb([r, g, b]));
            }
            let mut out = Vec::new();
            let quality = settings.quality.round().clamp(1.0, 100.0) as u8;
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality).write_image(
                rgb.as_raw(),
                w,
                h,
                ExtendedColorType::Rgb8,
            )?;
            Ok(out)
        }
        OutputFormat::Png => {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let mut out = Vec::new();
            image::codecs::png::PngEncoder::new(&mut out).write_image(
                rgba.as_raw(),
                w,
                h,
                ExtendedColorType::Rgba8,
            )?;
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
    let mut lower_names: HashSet<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();

    for (name, bytes, dir) in entries.iter_mut() {
        if *dir || !is_convertible_image(name) {
            continue;
        }
        let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
        let target = format!("{stem}.{}", settings.format.extension());
        let target_lower = target.to_ascii_lowercase();
        let same_case_fold = target.eq_ignore_ascii_case(name);
        if target != *name
            && ((!same_case_fold && lower_names.contains(&target_lower)) || names.contains(&target))
        {
            bail!("Target image already exists: {target}");
        }

        let mut img = image::load_from_memory(bytes).with_context(|| format!("Decode {name}"))?;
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
