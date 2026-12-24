//! Wave 3 audit tests: NF-01 (streaming/spool + archive caps), NF-06
//! (bounded parallel conversion, deterministic output), NF-12 (proptest
//! properties for href resolution, collision keys, alt cleanup).
mod common;

use nuflow_epub_optimizer::{
    clean_img_alt,
    pipeline::process,
    relative, resolve,
    types::{collision_key, CancelToken, Settings},
};
use proptest::prelude::*;
use std::{
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nuflow-wave3-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_epub(path: &Path, entries: &[(&str, &[u8])]) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    zip.start_file(
        "mimetype",
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
    )
    .unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("META-INF/container.xml", opts).unwrap();
    zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
    for (name, bytes) in entries {
        zip.start_file(*name, opts).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

fn opf(items: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>{items}</manifest><spine><itemref idref="ch1"/></spine></package>"#
    )
    .into_bytes()
}

fn read_entry(epub: &Path, name: &str) -> Option<Vec<u8>> {
    let mut zip = ZipArchive::new(File::open(epub).unwrap()).unwrap();
    let mut f = zip.by_name(name).ok()?;
    let mut out = Vec::new();
    f.read_to_end(&mut out).unwrap();
    Some(out)
}

fn entry_names(epub: &Path) -> Vec<String> {
    let mut zip = ZipArchive::new(File::open(epub).unwrap()).unwrap();
    (0..zip.len())
        .map(|i| zip.by_index(i).unwrap().name().unwrap().into_owned())
        .collect()
}

/// NF-01 memory regression: a large incompressible passthrough entry (audio)
/// is spooled/streamed and preserved byte-identical; output is deterministic.
#[test]
fn large_passthrough_entry_spooled_and_preserved() {
    let dir = temp_dir("spool");
    // 24 MiB deterministic pseudo-random bytes (incompressible, > spool
    // threshold, below ratio/entry caps).
    let mut media = vec![0u8; 24 * 1024 * 1024];
    let mut state = 0x1234_5678_9abc_def0u64;
    for chunk in media.chunks_mut(8) {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        chunk.copy_from_slice(&state.to_le_bytes()[..chunk.len()]);
    }
    let opf = opf(r#"<item id="au" href="audio.mp3" media-type="audio/mpeg"/>"#);
    let xhtml = br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><audio src="audio.mp3"/></body></html>"#;
    let input = dir.join("big.epub");
    write_epub(
        &input,
        &[
            ("OEBPS/package.opf", &opf),
            ("OEBPS/ch1.xhtml", xhtml),
            ("OEBPS/audio.mp3", &media),
        ],
    );
    let out_dir = dir.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let (output, _stats) = process(&input, Settings::default(), &out_dir).unwrap();
    assert_eq!(read_entry(&output, "OEBPS/audio.mp3").unwrap(), media);
    assert_eq!(entry_names(&output)[0], "mimetype");
    // No spool temp files left behind.
    let leftovers: Vec<_> = std::fs::read_dir(&out_dir)
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with(".nuflow-spool-")
        })
        .collect();
    assert!(leftovers.is_empty(), "spool leftovers: {leftovers:?}");
    std::fs::remove_dir_all(&dir).ok();
}

/// NF-01: entry-count and entry-name caps reject before decompression.
#[test]
fn archive_shape_caps_rejected() {
    let dir = temp_dir("caps");
    let opf = opf("");
    let xhtml = br#"<html xmlns="http://www.w3.org/1999/xhtml"><body/></html>"#;

    // Name longer than 1024 bytes.
    let long_name = format!("OEBPS/{}.xhtml", "a".repeat(1100));
    let input = dir.join("long.epub");
    write_epub(
        &input,
        &[
            ("OEBPS/package.opf", &opf),
            ("OEBPS/ch1.xhtml", xhtml),
            (long_name.as_str(), xhtml),
        ],
    );
    let out_dir = dir.join("out1");
    std::fs::create_dir_all(&out_dir).unwrap();
    let err = process(&input, Settings::default(), &out_dir).unwrap_err();
    assert!(format!("{err:#}").contains("Unsafe/duplicate"), "{err:#}");

    // More than 20_000 entries.
    let input2 = dir.join("many.epub");
    {
        let file = File::create(&input2).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        for i in 0..20_001 {
            zip.start_file(format!("OEBPS/f{i}.txt"), opts).unwrap();
            zip.write_all(b"x").unwrap();
        }
        zip.finish().unwrap();
    }
    let out_dir2 = dir.join("out2");
    std::fs::create_dir_all(&out_dir2).unwrap();
    let err = process(&input2, Settings::default(), &out_dir2).unwrap_err();
    assert!(format!("{err:#}").contains("too many entries"), "{err:#}");
    std::fs::remove_dir_all(&dir).ok();
}

/// NF-06: many images convert (parallel pool), entry order is preserved and
/// two runs are byte-identical; pre-cancelled token aborts with no output.
#[test]
fn parallel_conversion_deterministic_and_cancellable() {
    let dir = temp_dir("parallel");
    let mut items = String::new();
    let mut imgs = String::new();
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    for i in 0..12u8 {
        items.push_str(&format!(
            r#"<item id="im{i}" href="img{i}.png" media-type="image/png"/>"#
        ));
        imgs.push_str(&format!(r#"<img src="img{i}.png" alt="pic {i}"/>"#));
        entries.push((
            format!("OEBPS/img{i}.png"),
            common::tiny_png(
                i.wrapping_mul(17),
                255u8.wrapping_sub(i.wrapping_mul(13)),
                i.wrapping_mul(29),
                255,
            ),
        ));
    }
    let opf = opf(&items);
    let xhtml = format!(r#"<html xmlns="http://www.w3.org/1999/xhtml"><body>{imgs}</body></html>"#)
        .into_bytes();
    let input = dir.join("imgs.epub");
    let mut all: Vec<(&str, &[u8])> =
        vec![("OEBPS/package.opf", &opf), ("OEBPS/ch1.xhtml", &xhtml)];
    for (name, bytes) in &entries {
        all.push((name.as_str(), bytes));
    }
    write_epub(&input, &all);

    let mut outputs = Vec::new();
    for run in 0..2 {
        let out_dir = dir.join(format!("out{run}"));
        std::fs::create_dir_all(&out_dir).unwrap();
        let (output, stats) = process(&input, Settings::default(), &out_dir).unwrap();
        assert_eq!(stats.images, 12);
        outputs.push(std::fs::read(&output).unwrap());
        if run == 0 {
            let names = entry_names(&output);
            let expected: Vec<String> = std::iter::once("mimetype".to_string())
                .chain(std::iter::once("META-INF/container.xml".to_string()))
                .chain(std::iter::once("OEBPS/package.opf".to_string()))
                .chain(std::iter::once("OEBPS/ch1.xhtml".to_string()))
                .chain((0..12).map(|i| format!("OEBPS/img{i}.jpg")))
                .collect();
            assert_eq!(names, expected);
        }
    }
    assert_eq!(
        outputs[0], outputs[1],
        "parallel output must be deterministic"
    );

    let cancel = CancelToken::new();
    cancel.cancel();
    let out_dir = dir.join("out-cancel");
    std::fs::create_dir_all(&out_dir).unwrap();
    let result = nuflow_epub_optimizer::pipeline::process_cancellable(
        &input,
        Settings::default(),
        &out_dir,
        &cancel,
    );
    assert!(result.is_err());
    assert_eq!(std::fs::read_dir(&out_dir).unwrap().count(), 0);
    std::fs::remove_dir_all(&dir).ok();
}

fn path_segment() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_-]{1,12}".prop_map(|s| s)
}

fn archive_path() -> impl Strategy<Value = String> {
    prop::collection::vec(path_segment(), 1..5).prop_map(|segs| segs.join("/"))
}

proptest! {
    /// NF-12: relative() then resolve() round-trips archive paths.
    #[test]
    fn href_relative_resolve_roundtrip(base in archive_path(), target in archive_path()) {
        let base_file = format!("{base}/doc.xhtml");
        let target_file = format!("{target}/img.png");
        let rel = relative(&base_file, &target_file);
        prop_assert_eq!(resolve(&base_file, &rel), Some(target_file));
    }

    /// NF-12: resolve never escapes the archive root.
    #[test]
    fn href_resolve_never_escapes(
        base in archive_path(),
        ups in 0usize..8,
        tail in archive_path(),
    ) {
        let base_file = format!("{base}/doc.xhtml");
        let uri = format!("{}{tail}", "../".repeat(ups));
        if let Some(resolved) = resolve(&base_file, &uri) {
            prop_assert!(!resolved.starts_with(".."));
            prop_assert!(!resolved.contains("/../"));
        }
    }

    /// NF-12: collision_key is idempotent and case-insensitive.
    #[test]
    fn collision_key_idempotent_and_case_folded(name in "[a-zA-Z0-9_./-]{1,40}") {
        let key = collision_key(&name);
        prop_assert_eq!(collision_key(&key), key.clone());
        prop_assert_eq!(collision_key(&name.to_uppercase()), key);
    }

    /// NF-12: alt cleanup is idempotent.
    #[test]
    fn alt_cleanup_idempotent(
        alt in "[a-zA-Z0-9 ._-]{0,30}",
        strip_all in any::<bool>(),
    ) {
        let html = format!(r#"<p><img src="a.png" alt="{alt}"/></p>"#);
        let (once, _) = clean_img_alt(&html, strip_all);
        let (twice, removed) = clean_img_alt(&once, strip_all);
        prop_assert_eq!(once, twice);
        prop_assert_eq!(removed, 0);
    }

    /// R2-20: Unicode collision_key folds Polish, Greek, Cyrillic, and Latin NFC/NFD pairs identically.
    #[test]
    fn collision_key_unicode_nfc_nfd_and_case_folded(
        pair in prop::sample::select(vec![
            ("é", "e\u{301}"),
            ("Łódź", "Ło\u{301}dz\u{301}"),
            ("straße", "STRASSE"),
            ("ΚΌΣΜΟΣ", "κόσμος"),
            ("ό", "ο\u{301}"),
            ("ёлка", "е\u{308}лка"),
            ("й", "и\u{306}"),
        ]),
        suffix in "[a-zA-Z0-9ąćęłńóśźżΑ-Ωα-ωА-Яа-я]{0,8}",
    ) {
        let a = format!("{}{suffix}.epub", pair.0);
        let b = format!("{}{suffix}.epub", pair.1);
        let ka = collision_key(&a);
        let kb = collision_key(&b);
        prop_assert_eq!(ka.clone(), kb);
        prop_assert_eq!(collision_key(&ka), ka);
    }
}
