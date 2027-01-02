use nuflow_epub_optimizer::pipeline::{process, validate};
use nuflow_epub_optimizer::types::{OutputFormat, Settings};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

const ALL_LANGUAGES: &[&str] = &[
    "en", "es", "fr", "pt", "de", "tr", "pl", "cs", "sv", "fi", "nb", "da", "sk", "sl", "hr", "it",
    "nl", "hu", "ro", "lt", "lv", "et", "is", "ca", "eu", "gl", "cy", "ga", "mt", "sq", "vi", "id",
    "ms", "fil", "sw", "uk", "bg", "sr", "ru", "be", "mk", "el", "hy", "ka",
];

fn corpus_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus")
}

#[test]
fn test_corpus_inventory_and_license_coverage() {
    let root = corpus_root();
    assert!(root.exists(), "tests/corpus directory must exist");
    assert!(
        root.join("LICENSE-CORPUS.md").exists(),
        "LICENSE-CORPUS.md must exist in tests/corpus"
    );
    assert!(
        root.join("CORPUS.md").exists(),
        "CORPUS.md must exist in tests/corpus"
    );

    let mut total_epubs = 0;
    for &lang in ALL_LANGUAGES {
        let lang_dir = root.join(lang);
        assert!(
            lang_dir.is_dir(),
            "Corpus directory for language '{lang}' must exist"
        );
        let entries: Vec<_> = fs::read_dir(&lang_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "epub"))
            .collect();
        assert_eq!(
            entries.len(),
            3,
            "Language '{lang}' must have exactly 3 open-source EPUBs"
        );
        total_epubs += entries.len();
    }
    assert_eq!(
        total_epubs, 132,
        "Total open-source EPUB corpus must be exactly 132 books"
    );
}

#[test]
fn test_corpus_mimetype_and_container_conformance() {
    let root = corpus_root();
    for &lang in ALL_LANGUAGES {
        let lang_dir = root.join(lang);
        let entries: Vec<_> = fs::read_dir(&lang_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "epub"))
            .collect();

        for entry in entries {
            let file = fs::File::open(entry.path()).unwrap();
            let mut archive = zip::ZipArchive::new(file).unwrap();
            assert!(
                !archive.is_empty(),
                "EPUB {:?} must not be empty",
                entry.path()
            );

            let mut m0 = archive.by_index(0).unwrap();
            assert_eq!(m0.name().unwrap(), "mimetype");
            assert_eq!(
                m0.compression(),
                zip::CompressionMethod::Stored,
                "Member 0 mimetype must be uncompressed in {:?}",
                entry.path()
            );
            let mut mime_buf = String::new();
            m0.read_to_string(&mut mime_buf).unwrap();
            assert_eq!(mime_buf.trim(), "application/epub+zip");
            drop(m0);

            assert!(
                archive.by_name("META-INF/container.xml").is_ok(),
                "Missing container.xml in {:?}",
                entry.path()
            );
            let mut opf = archive
                .by_name("OEBPS/content.opf")
                .expect("Missing content.opf");
            let mut opf_text = String::new();
            opf.read_to_string(&mut opf_text).unwrap();
            assert!(
                opf_text.contains("Public Domain") || opf_text.contains("CC0"),
                "dc:rights must declare Public Domain/CC0 in {:?}",
                entry.path()
            );
        }
    }
}

#[test]
fn test_corpus_process_and_validate_all_44_languages() {
    let root = corpus_root();
    let tmp = tempfile::tempdir().unwrap();

    let settings = Settings {
        format: OutputFormat::Webp,
        lossless: false,
        quality: 80.0,
        limits: Some((800, 1280)),
        remove_fonts: true,
        drop_layout: true,
        remove_unused_css: false,
        repair: true,
        clean: true,
        categories: nuflow_epub_optimizer::types::CleanCategories::ALL,
        duplicates: true,
        unused: true,
        grayscale: false,
        append_format_suffix: true,
        strip_alt: false,
    };

    for (i, &lang) in ALL_LANGUAGES.iter().enumerate() {
        let lang_dir = root.join(lang);
        let mut epubs: Vec<_> = fs::read_dir(&lang_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "epub"))
            .map(|e| e.path())
            .collect();
        epubs.sort();

        let src_book = &epubs[0];
        let out_dir = tmp.path().join(format!("out_{i}_{lang}"));
        fs::create_dir_all(&out_dir).unwrap();

        let (dst_book, stats) = process(src_book, settings, &out_dir)
            .unwrap_or_else(|e| panic!("Process failed on {:?}: {e:#}", src_book));
        assert_eq!(stats.fonts_removed, 1);

        validate(&dst_book, OutputFormat::Webp)
            .unwrap_or_else(|e| panic!("Validation failed on {:?}: {e:#}", dst_book));

        let in_len = fs::metadata(src_book).unwrap().len();
        let out_len = fs::metadata(&dst_book).unwrap().len();
        assert!(
            out_len > 0 && out_len <= in_len * 2,
            "Unexpected output size for {:?}: in={in_len}, out={out_len}",
            src_book
        );
    }
}

#[test]
fn test_corpus_format_conversion_jpeg_and_png() {
    let root = corpus_root();
    let tmp = tempfile::tempdir().unwrap();
    let sample_langs = ["pl", "en", "de", "uk", "el", "ka", "hy", "vi"];

    for (i, &lang) in sample_langs.iter().enumerate() {
        let mut epubs: Vec<_> = fs::read_dir(root.join(lang))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "epub"))
            .map(|e| e.path())
            .collect();
        epubs.sort();
        let book_path = &epubs[0];

        let jpeg_dir = tmp.path().join(format!("jpeg_{i}_{lang}"));
        fs::create_dir_all(&jpeg_dir).unwrap();
        let jpeg_settings = Settings {
            format: OutputFormat::Jpeg,
            quality: 85.0,
            ..Default::default()
        };
        let (dst_jpeg, _) = process(book_path, jpeg_settings, &jpeg_dir).unwrap();
        validate(&dst_jpeg, OutputFormat::Jpeg).unwrap();

        let png_dir = tmp.path().join(format!("png_{i}_{lang}"));
        fs::create_dir_all(&png_dir).unwrap();
        let png_settings = Settings {
            format: OutputFormat::Png,
            ..Default::default()
        };
        let (dst_png, _) = process(book_path, png_settings, &png_dir).unwrap();
        validate(&dst_png, OutputFormat::Png).unwrap();
    }
}

#[test]
fn test_corpus_eink_grayscale_and_alt_preservation() {
    let root = corpus_root();
    let tmp = tempfile::tempdir().unwrap();

    let book_path = root.join("pl/pan-tadeusz.epub");
    let settings = Settings {
        grayscale: true,
        format: OutputFormat::Png,
        ..Default::default()
    };

    let (dst_book, _) = process(&book_path, settings, tmp.path())
        .unwrap_or_else(|e| panic!("Process with E-Ink grayscale failed: {e:#}"));
    validate(&dst_book, OutputFormat::Png).expect("Validation failed");

    let file = fs::File::open(&dst_book).unwrap();
    let mut zip = zip::ZipArchive::new(file).unwrap();
    let mut ch = zip
        .by_name("OEBPS/text/ch1.xhtml")
        .expect("ch1.xhtml missing");
    let mut text = String::new();
    ch.read_to_string(&mut text).unwrap();

    assert!(
        text.contains("alt=\"Cover"),
        "Meaningful alt must be preserved by default (NF-04): {text}"
    );
    assert!(text.contains("<img"), "Image tag must remain in ch1.xhtml");
}

#[test]
fn test_corpus_remove_unused_css_sample() {
    let root = corpus_root();
    let tmp = tempfile::tempdir().unwrap();
    let sample_langs = ["en", "pl", "de", "uk", "el", "ka"];

    for (i, &lang) in sample_langs.iter().enumerate() {
        let mut epubs: Vec<_> = fs::read_dir(root.join(lang))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "epub"))
            .map(|e| e.path())
            .collect();
        epubs.sort();
        let book_path = &epubs[0];

        let out_dir = tmp.path().join(format!("unused_css_{i}_{lang}"));
        fs::create_dir_all(&out_dir).unwrap();
        let settings = Settings {
            remove_unused_css: true,
            format: OutputFormat::Png,
            ..Default::default()
        };
        let (dst_book, _) = process(book_path, settings, &out_dir).unwrap_or_else(|e| {
            panic!(
                "Process with remove_unused_css failed on {:?}: {e:#}",
                book_path
            )
        });
        validate(&dst_book, OutputFormat::Png)
            .unwrap_or_else(|e| panic!("Validation failed on {:?}: {e:#}", dst_book));

        let mut zip = zip::ZipArchive::new(fs::File::open(&dst_book).unwrap()).unwrap();
        for idx in 0..zip.len() {
            let mut entry = zip.by_index(idx).unwrap();
            let name = entry.name().unwrap().to_string();
            if name.to_ascii_lowercase().ends_with(".css") {
                let mut css = String::new();
                entry.read_to_string(&mut css).unwrap();
                let opens = css.bytes().filter(|&b| b == b'{').count();
                let closes = css.bytes().filter(|&b| b == b'}').count();
                assert_eq!(
                    opens, closes,
                    "Unbalanced braces in {name} of {:?}",
                    dst_book
                );
            }
        }
    }
}
