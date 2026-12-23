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
    spool: Option<(&mut HashMap<String, tempfile::NamedTempFile>, &Path)>,
) -> Result<HashMap<String, String>> {
    let (mut spool, spool_dir) = match spool {
        Some((map, dir)) => (Some(map), Some(dir)),
        None => (None, None),
    };
    let load = |name: &str, bytes: &[u8]| -> Result<Vec<u8>> {
        match spool.as_deref().and_then(|map| map.get(name)) {
            Some(file) => {
                let mut out = Vec::new();
                std::fs::File::open(file.path())?
                    .read_to_end(&mut out)
                    .with_context(|| format!("Reading spooled entry {name}"))?;
                Ok(out)
            }
            None => Ok(bytes.to_vec()),
        }
    };

    struct Job {
        idx: usize,
        name: String,
        target: String,
        input_len: u64,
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
        jobs.push(Job {
            idx,
            name: name.clone(),
            target,
            input_len: data.len() as u64,
        });
    }

    struct Converted {
        bytes: Vec<u8>,
        resized: bool,
        grayscale: bool,
    }
    // Bounded parallelism: at most 8 workers, fewer when individual inputs
    // are large so concurrent decode allocations stay bounded.
    let max_input = jobs.iter().map(|j| j.input_len).max().unwrap_or(0);
    let by_memory = (512 * 1024 * 1024u64)
        .checked_div(max_input)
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
                .map(|(n, f)| (n.clone(), f.path().to_path_buf()))
                .collect()
        })
        .unwrap_or_default();
    let run_job = |job: &Job| -> Result<Converted> {
        cancel.check()?;
        let owned;
        let data: &[u8] = match spool_paths.get(&job.name) {
            Some(path) => {
                owned = std::fs::read(path)
                    .with_context(|| format!("Reading spooled entry {}", job.name))?;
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
        Ok(Converted {
            bytes: encode_image(&img, settings)?,
            resized,
            grayscale,
        })
    };
    // par_iter().map().collect() preserves job order.
    let results: Vec<Result<Converted>> = if threads <= 1 {
        jobs.iter().map(&run_job).collect()
    } else {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .context("Building image conversion thread pool")?;
        pool.install(|| jobs.par_iter().map(&run_job).collect())
    };

    // Sequential apply in entry order; first error (in entry order) wins and
    // no entry has been mutated yet.
    let mut converted = Vec::with_capacity(results.len());
    for result in results {
        converted.push(result?);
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
        if let (Some(map), Some(dir)) = (spool.as_deref_mut(), spool_dir) {
            if out.bytes.len() as u64 > crate::pipeline::SPOOL_THRESHOLD_BYTES {
                let mut tmp = tempfile::Builder::new()
                    .prefix(".nuflow-spool-")
                    .tempfile_in(dir)?;
                tmp.write_all(&out.bytes)?;
                map.insert(job.target.clone(), tmp);
                entry.1 = Vec::new();
            } else {
                entry.1 = out.bytes;
            }
        } else {
            entry.1 = out.bytes;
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

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

fn detect_gif(bytes: &[u8]) -> ImageTraits {
    use image::AnimationDecoder;
    let animated = image::codecs::gif::GifDecoder::new(Cursor::new(bytes))
        .map(|d| d.into_frames().take(2).count() > 1)
        .unwrap_or(false);
    ImageTraits {
        animated,
        ..Default::default()
    }
}

fn detect_webp(bytes: &[u8]) -> ImageTraits {
    // VP8X feature flags: animation bit 0x02 in first flag byte (offset 20);
    // ANIM chunk presence is the fallback signal.
    let vp8x_anim =
        bytes.get(12..16) == Some(b"VP8X") && bytes.get(20).is_some_and(|f| f & 0x02 != 0);
    ImageTraits {
        animated: vp8x_anim || contains_subslice(bytes, b"ANIM"),
        icc_profile: contains_subslice(bytes, b"ICCP"),
        ..Default::default()
    }
}

fn detect_png(bytes: &[u8]) -> ImageTraits {
    // IHDR bit depth at offset 24; iCCP chunk marks an ICC profile.
    ImageTraits {
        high_bit_depth: bytes.get(24).is_some_and(|d| *d > 8),
        icc_profile: contains_subslice(bytes, b"iCCP"),
        ..Default::default()
    }
}

fn detect_jpeg(bytes: &[u8]) -> ImageTraits {
    let mut traits = ImageTraits {
        icc_profile: contains_subslice(bytes, b"ICC_PROFILE"),
        ..Default::default()
    };
    let mut pos = 2usize;
    while pos + 4 <= bytes.len() {
        if bytes[pos] != 0xFF {
            break;
        }
        let marker = bytes[pos + 1];
        if marker == 0xDA || marker == 0xD9 {
            break;
        }
        let Some(seg_len) = read_u16_endian(bytes, pos + 2, false).map(|v| v as usize) else {
            break;
        };
        if seg_len < 2 || pos + 2 + seg_len > bytes.len() {
            break;
        }
        // SOF0/1/2: precision byte then height/width then component count.
        if matches!(marker, 0xC0..=0xC2) && seg_len >= 8 {
            traits.high_bit_depth = bytes[pos + 4] > 8;
            traits.cmyk = bytes[pos + 9] == 4;
            break;
        }
        pos += 2 + seg_len;
    }
    traits
}

fn detect_tiff(bytes: &[u8]) -> ImageTraits {
    let mut traits = ImageTraits::default();
    let little = match bytes.get(0..2) {
        Some(b"II") => true,
        Some(b"MM") => false,
        _ => return traits,
    };
    let mut ifd = read_u32_endian(bytes, 4, little).unwrap_or(0) as usize;
    let mut pages = 0usize;
    // Bound IFD chain walk to avoid loops on corrupt files.
    while ifd != 0 && pages < 64 {
        let Some(count) = read_u16_endian(bytes, ifd, little).map(|v| v as usize) else {
            break;
        };
        pages += 1;
        for i in 0..count {
            let off = ifd + 2 + i * 12;
            let Some(tag) = read_u16_endian(bytes, off, little) else {
                break;
            };
            let value = read_u16_endian(bytes, off + 8, little).unwrap_or(0);
            match tag {
                258 if value > 8 => traits.high_bit_depth = true, // BitsPerSample
                262 if value == 5 => traits.cmyk = true,          // Photometric = CMYK
                34675 => traits.icc_profile = true,               // ICC profile tag
                _ => {}
            }
        }
        let next_off = ifd + 2 + count * 12;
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
