use image::{
    DynamicImage, ExtendedColorType, GrayImage, ImageEncoder, ImageFormat, Rgb, RgbImage, Rgba,
    RgbaImage,
};
use nuflow_epub_optimizer::{
    apply_eink_grayscale, convert_entries, convert_entries_cancellable, decode_image_bounded,
    detect_image_traits, encode_image, ensure_image_format_matches_extension, is_convertible_image,
    read_jpeg_exif_orientation,
    types::{CancelToken, Entry, OutputFormat, Settings, Stats},
    ImageTraits, MAX_IMAGE_HEIGHT, MAX_IMAGE_WIDTH,
};
use std::collections::HashSet;

fn sample_rgba(r: u8, g: u8, b: u8, a: u8) -> DynamicImage {
    let mut img = RgbaImage::new(16, 8);
    for px in img.pixels_mut() {
        *px = Rgba([r, g, b, a]);
    }
    DynamicImage::ImageRgba8(img)
}

fn png_bytes(w: u32, h: u32) -> Vec<u8> {
    let img = RgbaImage::from_pixel(w, h, Rgba([40, 120, 200, 255]));
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(img.as_raw(), w, h, ExtendedColorType::Rgba8)
        .unwrap();
    out
}

#[test]
fn encodes_all_output_formats_with_expected_magic_headers() {
    let img = sample_rgba(120, 60, 200, 128);

    let webp_bytes = encode_image(
        &img,
        Settings {
            format: OutputFormat::Webp,
            lossless: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(image::guess_format(&webp_bytes).unwrap(), ImageFormat::WebP);

    let jpg_bytes = encode_image(
        &img,
        Settings {
            format: OutputFormat::Jpeg,
            quality: 85.0,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(image::guess_format(&jpg_bytes).unwrap(), ImageFormat::Jpeg);
    // Transparent pixel over white should be lightened rather than black
    let decoded_jpg = image::load_from_memory(&jpg_bytes).unwrap().to_rgb8();
    let px = decoded_jpg.get_pixel(0, 0);
    assert!(px[0] > 150 && px[1] > 120 && px[2] > 200);

    let png_bytes = encode_image(
        &img,
        Settings {
            format: OutputFormat::Png,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(image::guess_format(&png_bytes).unwrap(), ImageFormat::Png);
}

#[test]
fn eink_grayscale_quantizes_to_exact_four_levels() {
    let mut img = RgbaImage::new(4, 1);
    img.put_pixel(0, 0, Rgba([10, 10, 10, 255]));
    img.put_pixel(1, 0, Rgba([90, 90, 90, 200]));
    img.put_pixel(2, 0, Rgba([170, 170, 170, 150]));
    img.put_pixel(3, 0, Rgba([250, 250, 250, 100]));

    let out = apply_eink_grayscale(DynamicImage::ImageRgba8(img)).to_rgba8();
    assert_eq!(out.get_pixel(0, 0).0, [0, 0, 0, 255]);
    assert_eq!(out.get_pixel(1, 0).0, [85, 85, 85, 200]);
    assert_eq!(out.get_pixel(2, 0).0, [170, 170, 170, 150]);
    assert_eq!(out.get_pixel(3, 0).0, [255, 255, 255, 100]);
}

#[test]
fn convert_entries_resizes_oversized_proportionally_and_leaves_smaller_untouched() {
    let mut entries: Vec<Entry> = vec![
        ("OEBPS/img/large.png".into(), png_bytes(1600, 800), false),
        ("OEBPS/img/small.png".into(), png_bytes(400, 300), false),
    ];
    let mut names: HashSet<String> = entries.iter().map(|e| e.0.clone()).collect();
    let mut stats = Stats::default();
    let settings = Settings {
        format: OutputFormat::Png,
        limits: Some((800, 1280)),
        ..Default::default()
    };

    let refs = convert_entries(&mut entries, &mut names, settings, &mut stats).unwrap();
    assert!(refs.is_empty());
    assert_eq!(stats.images, 2);
    assert_eq!(stats.resized, 1);

    let large_out = image::load_from_memory(&entries[0].1).unwrap();
    assert_eq!((large_out.width(), large_out.height()), (800, 400));

    let small_out = image::load_from_memory(&entries[1].1).unwrap();
    assert_eq!((small_out.width(), small_out.height()), (400, 300));
}

#[test]
fn convert_entries_rejects_case_insensitive_target_collision() {
    let mut entries: Vec<Entry> = vec![
        ("OEBPS/img/pic.png".into(), png_bytes(8, 8), false),
        ("OEBPS/img/PIC.WEBP".into(), png_bytes(8, 8), false),
    ];
    let mut names: HashSet<String> = entries.iter().map(|e| e.0.clone()).collect();
    let mut stats = Stats::default();
    let settings = Settings {
        format: OutputFormat::Webp,
        ..Default::default()
    };

    let err = convert_entries(&mut entries, &mut names, settings, &mut stats).unwrap_err();
    assert!(err.to_string().contains("Target image already exists"));
}

#[test]
fn is_convertible_image_and_case_only_extension_normalization() {
    for path in [
        "OEBPS/IMG/COVER.JPG",
        "photo.jpeg",
        "scan.PNG",
        "anim.gif",
        "raw.BMP",
        "page.tif",
        "page.TIFF",
        "pic.webp",
    ] {
        assert!(is_convertible_image(path), "expected convertible: {path}");
    }
    for path in ["OEBPS/cover.svg", "styles.css", "ch1.xhtml", "images/"] {
        assert!(
            !is_convertible_image(path),
            "expected non-convertible: {path}"
        );
    }

    let jpeg_bytes = encode_image(
        &sample_rgba(40, 120, 200, 255),
        Settings {
            format: OutputFormat::Jpeg,
            ..Default::default()
        },
    )
    .unwrap();
    let mut entries: Vec<Entry> = vec![
        ("OEBPS/IMG/COVER.JPG".into(), jpeg_bytes, false),
        ("OEBPS/IMG/FIG.PNG".into(), png_bytes(10, 10), false),
    ];
    let mut names: HashSet<String> = entries.iter().map(|e| e.0.clone()).collect();
    let mut stats = Stats::default();
    let settings = Settings {
        format: OutputFormat::Png,
        ..Default::default()
    };

    let refs = convert_entries(&mut entries, &mut names, settings, &mut stats).unwrap();
    assert_eq!(stats.images, 2);
    assert_eq!(entries[0].0, "OEBPS/IMG/COVER.png");
    assert_eq!(entries[1].0, "OEBPS/IMG/FIG.png");
    assert_eq!(
        refs.get("OEBPS/IMG/COVER.JPG").map(String::as_str),
        Some("OEBPS/IMG/COVER.png")
    );
    assert_eq!(
        refs.get("OEBPS/IMG/FIG.PNG").map(String::as_str),
        Some("OEBPS/IMG/FIG.png")
    );
    assert!(names.contains("OEBPS/IMG/FIG.png"));
}

#[test]
fn convert_entries_limits_none_grayscale_and_skips_directories_and_svg() {
    let mut entries: Vec<Entry> = vec![
        ("OEBPS/img/".into(), Vec::new(), true),
        (
            "OEBPS/img/icon.svg".into(),
            b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(),
            false,
        ),
        ("OEBPS/img/banner.png".into(), png_bytes(1600, 800), false),
    ];
    let mut names: HashSet<String> = entries.iter().map(|e| e.0.clone()).collect();
    let mut stats = Stats::default();
    let settings = Settings {
        format: OutputFormat::Png,
        limits: None,
        grayscale: true,
        ..Default::default()
    };

    let refs = convert_entries(&mut entries, &mut names, settings, &mut stats).unwrap();
    assert!(refs.is_empty());
    assert_eq!(stats.images, 1);
    assert_eq!(stats.resized, 0);
    assert_eq!(stats.grayscale, 1);

    let out = image::load_from_memory(&entries[2].1).unwrap();
    assert_eq!((out.width(), out.height()), (1600, 800));
    let px = out.to_rgba8().get_pixel(0, 0).0;
    assert_eq!(px[0], px[1]);
    assert_eq!(px[1], px[2]);
    assert_eq!(px[0] % 85, 0);
}

#[test]
fn convert_entries_rejects_corrupt_bytes_and_encodes_lossy_webp_with_clamped_jpeg_quality() {
    let img = sample_rgba(50, 100, 150, 255);
    let lossy_webp = encode_image(
        &img,
        Settings {
            format: OutputFormat::Webp,
            lossless: false,
            quality: 75.0,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(image::guess_format(&lossy_webp).unwrap(), ImageFormat::WebP);

    for q in [0.0, 150.0] {
        let clamped_jpg = encode_image(
            &img,
            Settings {
                format: OutputFormat::Jpeg,
                quality: q,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            image::guess_format(&clamped_jpg).unwrap(),
            ImageFormat::Jpeg
        );
    }

    let mut bad_entries: Vec<Entry> =
        vec![("OEBPS/broken.png".into(), b"not-a-png".to_vec(), false)];
    let mut names: HashSet<String> = HashSet::from(["OEBPS/broken.png".into()]);
    let mut stats = Stats::default();
    let err = convert_entries(
        &mut bad_entries,
        &mut names,
        Settings::default(),
        &mut stats,
    )
    .unwrap_err();
    assert!(err.to_string().contains("OEBPS/broken.png"), "{err}");
}

fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn jpeg_with_exif_orientation(jpeg: &[u8], orientation: u16, little_endian: bool) -> Vec<u8> {
    assert!(jpeg.starts_with(&[0xFF, 0xD8]));
    let mut tiff = Vec::new();
    if little_endian {
        tiff.extend_from_slice(b"II");
        tiff.extend_from_slice(&42u16.to_le_bytes());
        tiff.extend_from_slice(&8u32.to_le_bytes());
        tiff.extend_from_slice(&1u16.to_le_bytes());
        tiff.extend_from_slice(&0x0112u16.to_le_bytes());
        tiff.extend_from_slice(&3u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&orientation.to_le_bytes());
        tiff.extend_from_slice(&[0, 0]);
        tiff.extend_from_slice(&0u32.to_le_bytes());
    } else {
        tiff.extend_from_slice(b"MM");
        tiff.extend_from_slice(&42u16.to_be_bytes());
        tiff.extend_from_slice(&8u32.to_be_bytes());
        tiff.extend_from_slice(&1u16.to_be_bytes());
        tiff.extend_from_slice(&0x0112u16.to_be_bytes());
        tiff.extend_from_slice(&3u16.to_be_bytes());
        tiff.extend_from_slice(&1u32.to_be_bytes());
        tiff.extend_from_slice(&orientation.to_be_bytes());
        tiff.extend_from_slice(&[0, 0]);
        tiff.extend_from_slice(&0u32.to_be_bytes());
    }
    let mut payload = b"Exif\0\0".to_vec();
    payload.extend_from_slice(&tiff);
    let seg_len = (payload.len() + 2) as u16;

    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
    out.extend_from_slice(&seg_len.to_be_bytes());
    out.extend_from_slice(&payload);
    out.extend_from_slice(&jpeg[2..]);
    out
}

#[test]
fn decode_image_bounded_rejects_excessive_dimensions_and_applies_exif_orientation() {
    // Minimal PNG with valid IHDR CRC claiming 20000x20000 dimensions (> 16383 limit)
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = b"IHDR".to_vec();
    ihdr.extend_from_slice(&20_000u32.to_be_bytes());
    ihdr.extend_from_slice(&20_000u32.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    png.extend_from_slice(&13u32.to_be_bytes());
    png.extend_from_slice(&ihdr);
    png.extend_from_slice(&crc32_ieee(&ihdr).to_be_bytes());
    png.extend_from_slice(&0u32.to_be_bytes());
    png.extend_from_slice(b"IEND");
    png.extend_from_slice(&crc32_ieee(b"IEND").to_be_bytes());
    assert!(decode_image_bounded(&png).is_err());

    // Build a 4x2 asymmetric JPEG (red on top-left half, blue on bottom-right)
    let mut rgb = RgbImage::from_pixel(4, 2, Rgb([20, 40, 220]));
    rgb.put_pixel(0, 0, Rgb([240, 20, 20]));
    let mut base_jpg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut base_jpg, 95)
        .write_image(rgb.as_raw(), 4, 2, ExtendedColorType::Rgb8)
        .unwrap();
    assert_eq!(read_jpeg_exif_orientation(&base_jpg), 1);

    let orient_6 = jpeg_with_exif_orientation(&base_jpg, 6, true);
    assert_eq!(read_jpeg_exif_orientation(&orient_6), 6);
    let rotated_6 = decode_image_bounded(&orient_6).unwrap();
    assert_eq!((rotated_6.width(), rotated_6.height()), (2, 4));

    let orient_3 = jpeg_with_exif_orientation(&base_jpg, 3, false);
    assert_eq!(read_jpeg_exif_orientation(&orient_3), 3);
    let rotated_3 = decode_image_bounded(&orient_3).unwrap();
    assert_eq!((rotated_3.width(), rotated_3.height()), (4, 2));
    let px = rotated_3.to_rgb8();
    // 180-degree rotation moves the red corner from (0, 0) to (3, 1)
    assert!(px.get_pixel(3, 1)[0] > px.get_pixel(0, 0)[0]);
}

#[test]
fn encode_image_fast_paths_preserve_opaque_rgb_jpeg_and_png_color_types() {
    let rgb = DynamicImage::ImageRgb8(RgbImage::from_pixel(8, 8, Rgb([120, 80, 40])));
    let luma = DynamicImage::ImageLuma8(GrayImage::from_pixel(8, 8, image::Luma([128])));
    let opaque_rgba = sample_rgba(10, 120, 200, 255);
    let alpha_rgba = sample_rgba(10, 120, 200, 128);

    let jpg_rgb = encode_image(
        &rgb,
        Settings {
            format: OutputFormat::Jpeg,
            quality: 85.0,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(image::guess_format(&jpg_rgb).unwrap(), ImageFormat::Jpeg);
    assert_eq!(
        image::load_from_memory(&jpg_rgb).unwrap().color(),
        image::ColorType::Rgb8
    );

    let jpg_luma = encode_image(
        &luma,
        Settings {
            format: OutputFormat::Jpeg,
            quality: 85.0,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        image::load_from_memory(&jpg_luma).unwrap().color(),
        image::ColorType::L8
    );

    let png_luma = encode_image(
        &luma,
        Settings {
            format: OutputFormat::Png,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        image::load_from_memory(&png_luma).unwrap().color(),
        image::ColorType::L8
    );

    let png_opaque = encode_image(
        &opaque_rgba,
        Settings {
            format: OutputFormat::Png,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        image::load_from_memory(&png_opaque).unwrap().color(),
        image::ColorType::Rgb8
    );

    let png_alpha = encode_image(
        &alpha_rgba,
        Settings {
            format: OutputFormat::Png,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        image::load_from_memory(&png_alpha).unwrap().color(),
        image::ColorType::Rgba8
    );
}

#[test]
fn webp_dimension_limit_matches_libwebp_16383_and_exif_orientations() {
    assert_eq!(MAX_IMAGE_WIDTH, 16_383);
    assert_eq!(MAX_IMAGE_HEIGHT, 16_383);

    // PNG header claiming 16384x1 must be rejected by decode_image_bounded
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = b"IHDR".to_vec();
    ihdr.extend_from_slice(&16_384u32.to_be_bytes());
    ihdr.extend_from_slice(&1u32.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    png.extend_from_slice(&13u32.to_be_bytes());
    png.extend_from_slice(&ihdr);
    png.extend_from_slice(&crc32_ieee(&ihdr).to_be_bytes());
    png.extend_from_slice(&0u32.to_be_bytes());
    png.extend_from_slice(b"IEND");
    png.extend_from_slice(&crc32_ieee(b"IEND").to_be_bytes());
    assert!(decode_image_bounded(&png).is_err());

    // Direct encode_image calls must fail cleanly for 0x0 and 16384x1 WebP inputs
    let webp_settings = Settings {
        format: OutputFormat::Webp,
        ..Default::default()
    };
    let oversized = DynamicImage::ImageRgb8(RgbImage::from_pixel(16_384, 1, Rgb([10, 20, 30])));
    let err = encode_image(&oversized, webp_settings).unwrap_err();
    assert!(err.to_string().contains("WebP image dimensions"));

    let empty = DynamicImage::ImageRgba8(RgbaImage::new(0, 0));
    assert!(encode_image(&empty, webp_settings).is_err());

    // Verify EXIF orientations 2, 4, 5, 7, 8 via apply_orientation
    let mut rgb = RgbImage::from_pixel(4, 2, Rgb([20, 40, 220]));
    rgb.put_pixel(0, 0, Rgb([240, 20, 20]));
    let mut base_jpg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut base_jpg, 95)
        .write_image(rgb.as_raw(), 4, 2, ExtendedColorType::Rgb8)
        .unwrap();

    for (orient, expected_dims, red_xy) in [
        (2u16, (4, 2), (3, 0)),
        (4u16, (4, 2), (0, 1)),
        (5u16, (2, 4), (0, 0)),
        (7u16, (2, 4), (1, 3)),
        (8u16, (2, 4), (0, 3)),
    ] {
        let jpg = jpeg_with_exif_orientation(&base_jpg, orient, true);
        let decoded = decode_image_bounded(&jpg).unwrap();
        assert_eq!(
            (decoded.width(), decoded.height()),
            expected_dims,
            "orientation={orient}"
        );
        let out = decoded.to_rgb8();
        let (rx, ry) = red_xy;
        assert!(
            out.get_pixel(rx, ry)[0] > 150 && out.get_pixel(rx, ry)[2] < 100,
            "orientation={orient} expected red marker at ({rx}, {ry})"
        );
    }
}

#[test]
fn convert_entries_rejects_misnamed_image_format() {
    // PNG bytes in a .jpg entry must not reach the JPEG decoder (NF-03).
    let mut entries: Vec<Entry> = vec![("OEBPS/img/fake.jpg".into(), png_bytes(8, 8), false)];
    let mut names: HashSet<String> = entries.iter().map(|e| e.0.clone()).collect();
    let mut stats = Stats::default();
    let settings = Settings {
        format: OutputFormat::Png,
        ..Default::default()
    };

    let err = convert_entries(&mut entries, &mut names, settings, &mut stats).unwrap_err();
    assert!(
        err.to_string().contains("Image format mismatch"),
        "unexpected error: {err}"
    );
    assert_eq!(stats.images, 0);
}

#[test]
fn convert_entries_accepts_supported_gif_bmp_tiff_webp_inputs() {
    // Every format left enabled in Cargo.toml must still decode (NF-03).
    for (name, format) in [
        ("OEBPS/img/a.gif", ImageFormat::Gif),
        ("OEBPS/img/b.bmp", ImageFormat::Bmp),
        ("OEBPS/img/c.tiff", ImageFormat::Tiff),
        ("OEBPS/img/d.webp", ImageFormat::WebP),
    ] {
        let mut bytes = Vec::new();
        sample_rgba(10, 120, 200, 255)
            .write_to(&mut std::io::Cursor::new(&mut bytes), format)
            .unwrap();
        let mut entries: Vec<Entry> = vec![(name.into(), bytes, false)];
        let mut names: HashSet<String> = entries.iter().map(|e| e.0.clone()).collect();
        let mut stats = Stats::default();
        let settings = Settings {
            format: OutputFormat::Png,
            ..Default::default()
        };

        convert_entries(&mut entries, &mut names, settings, &mut stats)
            .unwrap_or_else(|e| panic!("{name} ({format:?}) should convert: {e}"));
        assert_eq!(stats.images, 1, "{name}");
        assert!(entries[0].0.ends_with(".png"), "{name} -> {}", entries[0].0);
    }
}

fn synthetic_rgb_tiff(bits_per_sample: [u16; 3]) -> Vec<u8> {
    // Little-endian TIFF with BitsPerSample (tag 258, SHORT, count 3) stored
    // out-of-line at offset 64 (so treating the offset as a u16 bit depth would
    // falsely flag 8-bit RGB TIFFs as >8-bit).
    let bps_offset = 64u32;
    let mut b = vec![0u8; 70];
    b[0..4].copy_from_slice(b"II*\0");
    b[4..8].copy_from_slice(&8u32.to_le_bytes()); // IFD0 at 8
    b[8..10].copy_from_slice(&1u16.to_le_bytes()); // 1 IFD entry
                                                   // tag 258 (BitsPerSample), type 3 (SHORT), count 3, value offset = 64
    b[10..12].copy_from_slice(&258u16.to_le_bytes());
    b[12..14].copy_from_slice(&3u16.to_le_bytes());
    b[14..18].copy_from_slice(&3u32.to_le_bytes());
    b[18..22].copy_from_slice(&bps_offset.to_le_bytes());
    // next IFD = 0
    b[22..26].copy_from_slice(&0u32.to_le_bytes());
    for (idx, bits) in bits_per_sample.iter().enumerate() {
        let start = bps_offset as usize + idx * 2;
        b[start..start + 2].copy_from_slice(&bits.to_le_bytes());
    }
    b
}

#[test]
fn detect_tiff_rgb_bits_per_sample_follows_offset_not_inline_u16() {
    let rgb8 = synthetic_rgb_tiff([8, 8, 8]);
    let traits8 = detect_image_traits("rgb8.tif", &rgb8);
    assert!(
        !traits8.high_bit_depth,
        "8-bit RGB TIFF must not be flagged >8-bit"
    );

    let rgb16 = synthetic_rgb_tiff([16, 16, 16]);
    let traits16 = detect_image_traits("rgb16.tif", &rgb16);
    assert!(
        traits16.high_bit_depth,
        "16-bit RGB TIFF must be flagged >8-bit"
    );
}

#[test]
fn detect_traits_uses_structured_chunks_and_skips_jpeg_fill_and_standalone_markers() {
    // WebP with VP8 chunk whose payload contains literal "ANIM" and "ICCP" bytes.
    let vp8_payload = b"prefixANIMmiddleICCPsuffix";
    let mut webp = Vec::new();
    webp.extend_from_slice(b"RIFF");
    webp.extend_from_slice(&(4 + 8 + vp8_payload.len() as u32).to_le_bytes());
    webp.extend_from_slice(b"WEBPVP8 ");
    webp.extend_from_slice(&(vp8_payload.len() as u32).to_le_bytes());
    webp.extend_from_slice(vp8_payload);
    let wt = detect_image_traits("fake.webp", &webp);
    assert!(
        !wt.animated && !wt.icc_profile,
        "VP8 payload must not trigger WebP traits"
    );

    // PNG with IDAT chunk containing literal "iCCP" bytes.
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = b"IHDR".to_vec();
    ihdr.extend_from_slice(&1u32.to_be_bytes());
    ihdr.extend_from_slice(&1u32.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    png.extend_from_slice(&13u32.to_be_bytes());
    png.extend_from_slice(&ihdr);
    png.extend_from_slice(&crc32_ieee(&ihdr).to_be_bytes());
    let idat = b"IDATxxxxiCCPyyyy";
    png.extend_from_slice(&(idat.len() as u32 - 4).to_be_bytes());
    png.extend_from_slice(idat);
    png.extend_from_slice(&crc32_ieee(idat).to_be_bytes());
    let pt = detect_image_traits("fake.png", &png);
    assert!(
        !pt.high_bit_depth && !pt.icc_profile,
        "IDAT payload must not trigger iCCP"
    );

    // JPEG with fill bytes (0xFF), standalone TEM (0x01), APP2 ICC_PROFILE,
    // and SOF0 CMYK (4 components).
    let mut jpg = vec![0xFF, 0xD8, 0xFF, 0xFF, 0x01, 0xFF, 0xFF, 0xE2];
    let icc_payload = b"ICC_PROFILE\0\x01\x01dummy";
    jpg.extend_from_slice(&((icc_payload.len() + 2) as u16).to_be_bytes());
    jpg.extend_from_slice(icc_payload);
    jpg.extend_from_slice(&[0xFF, 0xFF, 0xC0, 0x00, 0x08, 8, 0, 1, 0, 1, 4]);
    jpg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0xFF, 0xD9]);
    let jt = detect_image_traits("cmyk.jpg", &jpg);
    assert!(jt.icc_profile && jt.cmyk && !jt.high_bit_depth);

    // JPEG whose SOS entropy body contains "ICC_PROFILE" must not set icc_profile.
    let mut jpg_sos = vec![0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02];
    jpg_sos.extend_from_slice(b"ICC_PROFILE\0payload");
    jpg_sos.extend_from_slice(&[0xFF, 0xD9]);
    assert!(!detect_image_traits("sos.jpg", &jpg_sos).icc_profile);
}

#[test]
fn imaging_handles_cyclic_tiff_multi_sof_jpeg_and_nan_webp_quality() {
    // Cyclic TIFF where IFD0 points back to IFD0 must terminate with multi_page == false.
    let mut cyclic = vec![0u8; 32];
    cyclic[0..4].copy_from_slice(b"II*\0");
    cyclic[4..8].copy_from_slice(&8u32.to_le_bytes()); // IFD0 = 8
    cyclic[8..10].copy_from_slice(&0u16.to_le_bytes()); // 0 entries
    cyclic[10..14].copy_from_slice(&8u32.to_le_bytes()); // next IFD = 8 (self-loop)
    let tt = detect_image_traits("loop.tif", &cyclic);
    assert!(!tt.multi_page);

    // JPEG with SOF3 (lossless) 12-bit CMYK followed by an 8-bit RGB SOF0 must preserve both flags.
    let jpg = vec![
        0xFF, 0xD8, 0xFF, 0xC3, 0x00, 0x08, 12, 0, 1, 0, 1, 4, 0xFF, 0xC0, 0x00, 0x08, 8, 0, 1, 0,
        1, 3, 0xFF, 0xDA, 0x00, 0x02, 0xFF, 0xD9,
    ];
    let jt = detect_image_traits("lossless.jpg", &jpg);
    assert!(jt.high_bit_depth && jt.cmyk);

    // Non-finite lossy WebP quality must return an error rather than encoding garbage.
    let img = DynamicImage::ImageRgb8(RgbImage::from_pixel(4, 4, Rgb([100, 120, 140])));
    let bad = Settings {
        format: OutputFormat::Webp,
        lossless: false,
        quality: f32::NAN,
        ..Default::default()
    };
    assert!(encode_image(&img, bad).is_err());
}

#[test]
fn imaging_round4_non_jpeg_decode_overflow_offsets_nan_jpeg_and_webp_rgb() {
    // R4-01: non-JPEG image decodes via decode_image_bounded cleanly.
    let decoded = decode_image_bounded(&png_bytes(6, 5)).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (6, 5));

    // R4-05: extreme IFD/field offsets in EXIF and TIFF must not overflow or panic.
    let mut bad_exif = vec![0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x10];
    bad_exif.extend_from_slice(b"Exif\0\0II*\0");
    bad_exif.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    bad_exif.extend_from_slice(&[0xFF, 0xD9]);
    assert_eq!(read_jpeg_exif_orientation(&bad_exif), 1);

    let mut bad_tiff = b"II*\0".to_vec();
    bad_tiff.extend_from_slice(&8u32.to_le_bytes());
    bad_tiff.extend_from_slice(&u16::MAX.to_le_bytes());
    bad_tiff.extend_from_slice(&[0u8; 12]);
    let tt = detect_image_traits("overflow.tif", &bad_tiff);
    assert!(!tt.cmyk && !tt.multi_page);

    // R4-12: non-finite JPEG quality must return Err.
    let rgb = DynamicImage::ImageRgb8(RgbImage::from_pixel(4, 4, Rgb([10, 20, 30])));
    let nan_jpeg = Settings {
        format: OutputFormat::Jpeg,
        quality: f32::NAN,
        ..Default::default()
    };
    assert!(encode_image(&rgb, nan_jpeg).is_err());

    // R4-22: WebP encoding works cleanly on Rgb8 and Luma8 without RGBA fallback errors.
    let luma = DynamicImage::ImageLuma8(GrayImage::from_pixel(4, 4, image::Luma([128])));
    for src in [&rgb, &luma] {
        let webp = encode_image(
            src,
            Settings {
                format: OutputFormat::Webp,
                lossless: false,
                quality: 75.0,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(image::guess_format(&webp).unwrap(), ImageFormat::WebP);
    }

    // R4-12: multi-image conversion returns error without mutating entries when one entry fails.
    let mut entries: Vec<Entry> = vec![
        ("a.png".into(), png_bytes(4, 4), false),
        ("b.png".into(), b"\x89PNG\r\n\x1a\ncorrupt".to_vec(), false),
        ("c.png".into(), png_bytes(4, 4), false),
    ];
    let mut names: HashSet<String> = entries.iter().map(|e| e.0.clone()).collect();
    let mut stats = Stats::default();
    let err = convert_entries(
        &mut entries,
        &mut names,
        Settings {
            format: OutputFormat::Webp,
            ..Default::default()
        },
        &mut stats,
    )
    .unwrap_err();
    assert!(!err.to_string().is_empty());
    assert_eq!(entries[0].0, "a.png");
    assert_eq!(entries[2].0, "c.png");
}

#[test]
fn imaging_round5_gif_limits_tiff_magic_and_tag262_count() {
    // R5-02: crafted GIF with logical screen > MAX_IMAGE_WIDTH must not panic or allocate unbounded frames.
    let mut huge_gif = b"GIF89a".to_vec();
    huge_gif.extend_from_slice(&u16::MAX.to_le_bytes()); // width = 65535
    huge_gif.extend_from_slice(&u16::MAX.to_le_bytes()); // height = 65535
    huge_gif.extend_from_slice(&[0x00, 0x00, 0x00, 0x3B]);
    assert!(!detect_image_traits("bomb.gif", &huge_gif).animated);

    // R5-08: TIFF header with byte order "II" but wrong magic (not 42) must be ignored.
    let mut bad_magic = b"II\x2B\x00".to_vec();
    bad_magic.extend_from_slice(&8u32.to_le_bytes());
    bad_magic.extend_from_slice(&1u16.to_le_bytes());
    bad_magic.extend_from_slice(&262u16.to_le_bytes());
    bad_magic.extend_from_slice(&3u16.to_le_bytes());
    bad_magic.extend_from_slice(&1u32.to_le_bytes());
    bad_magic.extend_from_slice(&5u16.to_le_bytes());
    bad_magic.extend_from_slice(&[0u8; 2]);
    assert!(!detect_image_traits("fake.tif", &bad_magic).cmyk);

    // R5-08: tag 262 (PhotometricInterpretation) with field_count > 2 holds an offset, not inline CMYK value 5.
    let mut multi_262 = b"II*\0".to_vec();
    multi_262.extend_from_slice(&8u32.to_le_bytes());
    multi_262.extend_from_slice(&1u16.to_le_bytes());
    multi_262.extend_from_slice(&262u16.to_le_bytes());
    multi_262.extend_from_slice(&3u16.to_le_bytes());
    multi_262.extend_from_slice(&3u32.to_le_bytes());
    multi_262.extend_from_slice(&5u32.to_le_bytes());
    multi_262.extend_from_slice(&[0u8; 4]);
    assert!(!detect_image_traits("badcount.tif", &multi_262).cmyk);
}

#[test]
fn imaging_round6_apng_actl_and_corrupt_gif_frame() {
    // R6-06: PNG containing an acTL chunk before IDAT must be marked animated and preserved.
    let mut apng = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = b"IHDR".to_vec();
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    apng.extend_from_slice(&13u32.to_be_bytes());
    apng.extend_from_slice(&ihdr);
    apng.extend_from_slice(&crc32_ieee(&ihdr).to_be_bytes());
    let mut actl = b"acTL".to_vec();
    actl.extend_from_slice(&2u32.to_be_bytes()); // num_frames
    actl.extend_from_slice(&0u32.to_be_bytes()); // num_plays
    apng.extend_from_slice(&8u32.to_be_bytes());
    apng.extend_from_slice(&actl);
    apng.extend_from_slice(&crc32_ieee(&actl).to_be_bytes());
    apng.extend_from_slice(&0u32.to_be_bytes());
    apng.extend_from_slice(b"IEND");
    apng.extend_from_slice(&crc32_ieee(b"IEND").to_be_bytes());
    let traits = detect_image_traits("anim.png", &apng);
    assert!(traits.animated && traits.must_preserve());

    // R6-07: single-frame valid GIF with truncated/corrupt trailing bytes must not be flagged animated.
    let mut gif = Vec::new();
    sample_rgba(10, 20, 30, 255)
        .write_to(&mut std::io::Cursor::new(&mut gif), ImageFormat::Gif)
        .unwrap();
    if gif.last() == Some(&0x3B) {
        gif.pop();
    }
    gif.extend_from_slice(&[0x2C, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00]); // truncated second image descriptor
    assert!(!detect_image_traits("corrupt.gif", &gif).animated);
}

#[test]
fn imaging_round7_structural_gif_frames_and_tiff_edge_cases() {
    // RS-12: valid 2-frame animated GIF with extension blocks + local color table on frame 2
    // is detected structurally without full LZW pixel decoding.
    let anim_gif: &[u8] = &[
        0x47, 0x49, 0x46, 0x38, 0x39, 0x61, // GIF89a
        0x02, 0x00, 0x02, 0x00, 0x80, 0x00, 0x00, // 2x2, GCT 2 colors
        0xFF, 0x00, 0x00, 0x00, 0x00, 0xFF, // GCT
        0x21, 0xF9, 0x04, 0x04, 0x0A, 0x00, 0x00, 0x00, // GCE
        0x2C, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00, 0x00, // Frame 1 (no LCT)
        0x02, 0x03, 0x04, 0x8C, 0x02, 0x00, // LZW min=2, 1 sub-block, terminator
        0x21, 0xF9, 0x04, 0x04, 0x0A, 0x00, 0x00, 0x00, // GCE
        0x2C, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00, 0x80, // Frame 2 with LCT
        0x00, 0xFF, 0x00, 0xFF, 0xFF, 0x00, // 2-color LCT (6 bytes)
        0x02, 0x03, 0x4C, 0x9C, 0x02, 0x00, // LZW min=2, 1 sub-block, terminator
        0x3B, // Trailer
    ];
    assert!(detect_image_traits("lct_anim.gif", anim_gif).animated);

    // Frame 2 with zero width/height or missing LZW sub-block terminator must NOT count as animated.
    let zero_dim_second = &[
        0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x02, 0x00, 0x02, 0x00, 0x80, 0x00, 0x00, 0xFF, 0x00,
        0x00, 0x00, 0x00, 0xFF, 0x2C, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00, 0x00, 0x02,
        0x03, 0x04, 0x8C, 0x02, 0x00, 0x2C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x02, 0x01, 0x00, 0x00, 0x3B,
    ];
    assert!(!detect_image_traits("zero_dim.gif", zero_dim_second).animated);

    // RS-04 / RS-17: single-frame GIF still converts normally and preserves non-animated handling.
    let mut single_gif = Vec::new();
    sample_rgba(20, 80, 140, 255)
        .write_to(&mut std::io::Cursor::new(&mut single_gif), ImageFormat::Gif)
        .unwrap();
    assert!(!detect_image_traits("still.gif", &single_gif).animated);
}

#[test]
fn detect_tiff_empty_second_ifd_is_not_flagged_multi_page() {
    let mut tiff = vec![0u8; 48];
    tiff[0..4].copy_from_slice(b"II*\0");
    tiff[4..8].copy_from_slice(&8u32.to_le_bytes()); // IFD0 at 8
    tiff[8..10].copy_from_slice(&1u16.to_le_bytes()); // 1 real entry in IFD0
    tiff[10..12].copy_from_slice(&256u16.to_le_bytes()); // ImageWidth
    tiff[12..14].copy_from_slice(&4u16.to_le_bytes()); // LONG
    tiff[14..18].copy_from_slice(&1u32.to_le_bytes()); // count = 1
    tiff[18..22].copy_from_slice(&16u32.to_le_bytes()); // value = 16
    tiff[22..26].copy_from_slice(&30u32.to_le_bytes()); // next IFD at 30
    tiff[30..32].copy_from_slice(&0u16.to_le_bytes()); // 0 entries in trailing IFD
    tiff[32..36].copy_from_slice(&0u32.to_le_bytes()); // end
    assert!(!detect_image_traits("empty_tail.tif", &tiff).multi_page);
}

#[test]
fn decode_image_bounded_applies_png_and_webp_exif_orientation() {
    fn tiff_orientation_payload(orientation: u16) -> Vec<u8> {
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II*\0");
        tiff.extend_from_slice(&8u32.to_le_bytes());
        tiff.extend_from_slice(&1u16.to_le_bytes());
        tiff.extend_from_slice(&0x0112u16.to_le_bytes()); // Orientation tag
        tiff.extend_from_slice(&3u16.to_le_bytes()); // SHORT
        tiff.extend_from_slice(&1u32.to_le_bytes()); // count = 1
        tiff.extend_from_slice(&orientation.to_le_bytes());
        tiff.extend_from_slice(&[0u8; 2]);
        tiff.extend_from_slice(&0u32.to_le_bytes());
        tiff
    }

    let mut rgb = RgbImage::from_pixel(4, 2, Rgb([20, 40, 220]));
    rgb.put_pixel(0, 0, Rgb([240, 20, 20]));

    // PNG with eXIf chunk (orientation 6 => 90° CW => 2x4, red pixel at (1, 0)).
    let mut base_png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut base_png)
        .write_image(rgb.as_raw(), 4, 2, ExtendedColorType::Rgb8)
        .unwrap();
    let iend_pos = base_png.len() - 12;
    let exif_tiff = tiff_orientation_payload(6);
    let mut exif_chunk = b"eXIf".to_vec();
    exif_chunk.extend_from_slice(&exif_tiff);
    let mut png_with_exif = base_png[..iend_pos].to_vec();
    png_with_exif.extend_from_slice(&(exif_tiff.len() as u32).to_be_bytes());
    png_with_exif.extend_from_slice(&exif_chunk);
    png_with_exif.extend_from_slice(&crc32_ieee(&exif_chunk).to_be_bytes());
    png_with_exif.extend_from_slice(&base_png[iend_pos..]);

    let decoded_png = decode_image_bounded(&png_with_exif).unwrap();
    assert_eq!((decoded_png.width(), decoded_png.height()), (2, 4));
    let p_rgb = decoded_png.to_rgb8();
    assert!(p_rgb.get_pixel(1, 0)[0] > 180 && p_rgb.get_pixel(1, 0)[2] < 80);

    // WebP with trailing EXIF chunk (orientation 8 => 90° CCW => 2x4, red pixel at (0, 3)).
    let mut webp = encode_image(
        &DynamicImage::ImageRgb8(rgb),
        Settings {
            format: OutputFormat::Webp,
            lossless: true,
            ..Default::default()
        },
    )
    .unwrap();
    let mut webp_exif = b"Exif\0\0".to_vec();
    webp_exif.extend_from_slice(&tiff_orientation_payload(8));
    webp.extend_from_slice(b"EXIF");
    webp.extend_from_slice(&(webp_exif.len() as u32).to_le_bytes());
    webp.extend_from_slice(&webp_exif);
    if webp_exif.len() & 1 == 1 {
        webp.push(0);
    }
    let riff_len = (webp.len() - 8) as u32;
    webp[4..8].copy_from_slice(&riff_len.to_le_bytes());

    let decoded_webp = decode_image_bounded(&webp).unwrap();
    assert_eq!((decoded_webp.width(), decoded_webp.height()), (2, 4));
    let w_rgb = decoded_webp.to_rgb8();
    assert!(w_rgb.get_pixel(0, 3)[0] > 180 && w_rgb.get_pixel(0, 3)[2] < 80);
}

fn animated_gif() -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = image::codecs::gif::GifEncoder::new(&mut out);
        for shade in [0u8, 255] {
            let frame = image::Frame::new(RgbaImage::from_pixel(
                2,
                2,
                Rgba([shade, shade, shade, 255]),
            ));
            enc.encode_frame(frame).unwrap();
        }
    }
    out
}

fn multipage_tiff() -> Vec<u8> {
    // Little-endian TIFF, two IFDs chained, BitsPerSample=16, CMYK, ICC tag.
    let mut b = Vec::new();
    b.extend_from_slice(b"II*\0");
    b.extend_from_slice(&8u32.to_le_bytes()); // first IFD at 8
    let ifd = |b: &mut Vec<u8>, next: u32| {
        b.extend_from_slice(&3u16.to_le_bytes());
        for (tag, value) in [(258u16, 16u16), (262, 5), (34675, 0)] {
            b.extend_from_slice(&tag.to_le_bytes());
            b.extend_from_slice(&3u16.to_le_bytes());
            b.extend_from_slice(&1u32.to_le_bytes());
            b.extend_from_slice(&value.to_le_bytes());
            b.extend_from_slice(&[0, 0]);
        }
        b.extend_from_slice(&next.to_le_bytes());
    };
    ifd(&mut b, 8 + 2 + 36 + 4);
    ifd(&mut b, 0);
    b
}

#[test]
fn nf02_animated_gif_and_multipage_tiff_preserved_with_warning() {
    let gif = animated_gif();
    assert!(detect_image_traits("a.gif", &gif).animated);
    let tiff = multipage_tiff();
    let traits = detect_image_traits("a.tiff", &tiff);
    assert!(traits.multi_page && traits.cmyk && traits.high_bit_depth && traits.icc_profile);

    let mut entries = vec![
        ("img/a.gif".to_string(), gif.clone(), false),
        ("img/b.tiff".to_string(), tiff.clone(), false),
    ];
    let mut names: HashSet<String> = entries.iter().map(|e| e.0.clone()).collect();
    let mut stats = Stats::default();
    let refs = convert_entries(&mut entries, &mut names, Settings::default(), &mut stats).unwrap();
    assert!(refs.is_empty());
    assert_eq!(entries[0].1, gif);
    assert_eq!(entries[1].1, tiff);
    assert_eq!(stats.images_preserved, 2);
    assert_eq!(stats.warnings.len(), 2);
    assert_eq!(stats.images, 0);
}

#[test]
fn nf02_animated_webp_and_16bit_png_detected() {
    // Minimal RIFF/WEBP with VP8X animation flag + ANIM chunk.
    let mut webp = Vec::new();
    webp.extend_from_slice(b"RIFF");
    webp.extend_from_slice(&30u32.to_le_bytes());
    webp.extend_from_slice(b"WEBPVP8X");
    webp.extend_from_slice(&10u32.to_le_bytes());
    webp.push(0x02); // animation flag
    webp.extend_from_slice(&[0; 9]);
    webp.extend_from_slice(b"ANIM");
    assert!(detect_image_traits("a.webp", &webp).animated);

    let img =
        DynamicImage::ImageLuma16(image::ImageBuffer::from_pixel(2, 2, image::Luma([1000u16])));
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
        .unwrap();
    assert!(detect_image_traits("a.png", &png).high_bit_depth);
    // 16-bit converts with a warning, not silently.
    let mut entries = vec![("img/a.png".to_string(), png, false)];
    let mut names: HashSet<String> = ["img/a.png".to_string()].into();
    let mut stats = Stats::default();
    convert_entries(&mut entries, &mut names, Settings::default(), &mut stats).unwrap();
    assert_eq!(stats.images, 1);
    assert!(stats.warnings.iter().any(|w| w.contains("16-bit")));
}

#[test]
fn ensure_image_format_matches_extension_and_error_codes() {
    use nuflow_epub_optimizer::errors::{error_code, ErrorCode};
    use std::io::Cursor;

    let img = sample_rgba(20, 120, 200, 255);
    let png = png_bytes(4, 4);
    let webp = encode_image(
        &img,
        Settings {
            format: OutputFormat::Webp,
            ..Default::default()
        },
    )
    .unwrap();
    let mut jpeg = Vec::new();
    img.to_rgb8()
        .write_to(&mut Cursor::new(&mut jpeg), ImageFormat::Jpeg)
        .unwrap();
    let mut gif = Vec::new();
    img.write_to(&mut Cursor::new(&mut gif), ImageFormat::Gif)
        .unwrap();
    let mut bmp = Vec::new();
    img.to_rgb8()
        .write_to(&mut Cursor::new(&mut bmp), ImageFormat::Bmp)
        .unwrap();
    let mut tiff = Vec::new();
    img.to_rgb8()
        .write_to(&mut Cursor::new(&mut tiff), ImageFormat::Tiff)
        .unwrap();

    for (name, bytes) in [
        ("a.png", png.as_slice()),
        ("a.PNG", png.as_slice()),
        ("a.jpg", jpeg.as_slice()),
        ("a.jpeg", jpeg.as_slice()),
        ("a.webp", webp.as_slice()),
        ("a.gif", gif.as_slice()),
        ("a.bmp", bmp.as_slice()),
        ("a.tif", tiff.as_slice()),
        ("a.tiff", tiff.as_slice()),
    ] {
        assert!(
            ensure_image_format_matches_extension(name, bytes).is_ok(),
            "expected valid match for {name}"
        );
    }

    for (name, bytes) in [
        ("fake.jpg", png.as_slice()),
        ("fake.png", jpeg.as_slice()),
        ("fake.webp", gif.as_slice()),
    ] {
        let err = ensure_image_format_matches_extension(name, bytes).unwrap_err();
        assert_eq!(
            error_code(&err),
            Some(ErrorCode::ImageFormatMismatch),
            "expected ImageFormatMismatch for {name}"
        );
    }

    let decode_err = ensure_image_format_matches_extension("empty.png", &[]).unwrap_err();
    assert_eq!(error_code(&decode_err), Some(ErrorCode::ImageDecode));
    assert!(ensure_image_format_matches_extension("vector.svg", b"<svg/>").is_err());
}

#[test]
fn convert_entries_cancellable_and_target_exists_error_code() {
    use nuflow_epub_optimizer::errors::{error_code, ErrorCode};

    assert!(!ImageTraits::default().must_preserve());
    assert!(ImageTraits::default().describe().is_empty());
    let all = ImageTraits {
        animated: true,
        multi_page: true,
        cmyk: true,
        high_bit_depth: true,
        icc_profile: true,
    };
    assert!(all.must_preserve());
    assert_eq!(
        all.describe(),
        vec!["animated", "multi-page", "CMYK", "16-bit", "ICC profile"]
    );

    let png = png_bytes(4, 4);
    let mut entries: Vec<Entry> = vec![("OEBPS/img/a.png".into(), png.clone(), false)];
    let mut names: HashSet<String> = ["OEBPS/img/a.png".into()].into();
    let mut stats = Stats::default();
    let cancel = CancelToken::new();
    cancel.cancel();
    let err = convert_entries_cancellable(
        &mut entries,
        &mut names,
        Settings::default(),
        &mut stats,
        &cancel,
    )
    .unwrap_err();
    assert_eq!(error_code(&err), Some(ErrorCode::Cancelled));
    assert_eq!(stats.images, 0);
    assert_eq!(entries[0].0, "OEBPS/img/a.png");

    let webp = encode_image(
        &sample_rgba(10, 20, 30, 255),
        Settings {
            format: OutputFormat::Webp,
            ..Default::default()
        },
    )
    .unwrap();
    let mut colliding: Vec<Entry> = vec![
        ("OEBPS/img/a.png".into(), png, false),
        ("OEBPS/img/a.webp".into(), webp, false),
    ];
    let mut col_names: HashSet<String> = colliding.iter().map(|e| e.0.clone()).collect();
    let mut col_stats = Stats::default();
    let col_err = convert_entries(
        &mut colliding,
        &mut col_names,
        Settings {
            format: OutputFormat::Webp,
            ..Default::default()
        },
        &mut col_stats,
    )
    .unwrap_err();
    assert_eq!(error_code(&col_err), Some(ErrorCode::TargetExists));
}

#[test]
fn rev18_lossless_webp_ignores_non_finite_quality() {
    let rgba = sample_rgba(12, 34, 56, 255);
    let encoded = encode_image(
        &rgba,
        Settings {
            format: OutputFormat::Webp,
            lossless: true,
            quality: f32::NAN,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(encoded.starts_with(b"RIFF"));
    assert!(encode_image(
        &rgba,
        Settings {
            format: OutputFormat::Webp,
            lossless: false,
            quality: f32::NAN,
            ..Default::default()
        },
    )
    .is_err());
}

