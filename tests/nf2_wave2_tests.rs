//! NF2 audit waves 2-3: NF2-05..16 (worker parallelism/preview cache,
//! queue/log bounds, error sources, dedup bucketing, prefs robustness,
//! i18n parity). GUI-only parts are cfg-gated so the file also runs headless.
mod common;

use common::{tiny_png, write_custom_epub};
use nuflow_epub_optimizer::{
    errors::{ErrorCode, NuflowError},
    i18n::Language,
    optimize,
    types::{load_saved_prefs_from, save_prefs_to, OutputFormat, Settings},
};
use std::error::Error as _;

#[test]
fn nf2_09_error_source_chaining_and_checked_settings() {
    let io = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "nope");
    let err = NuflowError::with_source(ErrorCode::Io, "saving", io);
    assert_eq!(err.code, ErrorCode::Io);
    assert!(err.source().is_some());
    assert!(format!("{}", err.source().unwrap()).contains("nope"));

    assert!(Settings::default().checked().is_ok());
    let bad = Settings {
        format: OutputFormat::Jpeg,
        lossless: true,
        ..Default::default()
    };
    assert!(bad.checked().is_err());
}

#[test]
fn nf2_12_dedup_length_bucketing_still_finds_duplicates() {
    // Two identical PNGs (same length -> hashed) + one unique-length image
    // (skipped by bucketing) + OPF/chapter referencing them.
    let dup = tiny_png(10, 20, 30, 255);
    let mut entries: Vec<nuflow_epub_optimizer::types::Entry> = vec![
        (
            "OEBPS/package.opf".into(),
            br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="a" href="img/a.png" media-type="image/png"/><item id="b" href="img/b.png" media-type="image/png"/><item id="c" href="img/c.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#.to_vec(),
            false,
        ),
        (
            "OEBPS/ch1.xhtml".into(),
            br#"<html><body><img src="img/a.png"/><img src="img/b.png"/><img src="img/c.png"/></body></html>"#.to_vec(),
            false,
        ),
        ("OEBPS/img/a.png".into(), dup.clone(), false),
        ("OEBPS/img/b.png".into(), dup, false),
        ("OEBPS/img/c.png".into(), tiny_png(1, 2, 3, 128), false),
    ];
    // Make c.png a different length so bucketing skips it.
    entries[4]
        .1
        .extend_from_slice(b"trailing-padding-to-change-length");
    let (duplicates, _unused) = optimize(&mut entries, OutputFormat::Png, true, false).unwrap();
    assert_eq!(duplicates, 1);
    assert!(entries.iter().any(|(n, _, _)| n == "OEBPS/img/c.png"));
}

#[test]
fn nf2_14_prefs_preserve_unknown_keys_and_warn_duplicates() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = tmp.path().join("settings.cfg");
    std::fs::write(
        &cfg,
        "default_width=1024\ndefault_width=1152\ndefault_height=1448\nfuture_key=hello\n",
    )
    .unwrap();
    let prefs = load_saved_prefs_from(&cfg);
    assert_eq!(prefs.default_width, 1152, "duplicate: last wins");

    save_prefs_to(&cfg, "1024", "1448", None, None, true, Language::En.tr()).unwrap();
    let body = std::fs::read_to_string(&cfg).unwrap();
    assert!(body.contains("version=1"), "version key written: {body}");
    assert!(
        body.contains("future_key=hello"),
        "unknown key preserved across save: {body}"
    );
    // Round-trip again: still preserved, no duplication.
    save_prefs_to(&cfg, "1024", "1448", None, None, true, Language::En.tr()).unwrap();
    let body = std::fs::read_to_string(&cfg).unwrap();
    assert_eq!(body.matches("future_key").count(), 1);
}

#[test]
fn nf2_13_i18n_number_parity_and_helper_counts() {
    // Dimension numbers must match English in every language (placeholder
    // parity for the numeric fields), and count helpers must embed counts.
    for lang in Language::ALL {
        let t = lang.tr();
        for field in [t.dim_range_info, t.err_width_range, t.err_height_range] {
            assert!(
                field.contains("240") || field.contains("320"),
                "{:?} numeric field lost its bounds: {field}",
                lang.code()
            );
        }
        let warning = lang.format_add_skipped_warning(3, 2);
        assert!(warning.contains('3') && warning.contains('2'), "{warning}");
    }
}

#[cfg(feature = "gui")]
#[test]
fn nf2_05_worker_parallel_batch_and_preview_cache() {
    use nuflow_epub_optimizer::app::{spawn_batch_worker, BatchMode, WorkerEvent};
    let tmp = tempfile::tempdir().unwrap();
    let mut books = Vec::new();
    for i in 0..4 {
        let book = tmp.path().join(format!("book{i}.epub"));
        write_custom_epub(
            &book,
            &[
                (
                    "OEBPS/package.opf",
                    br#"<package><metadata><dc:title>T</dc:title><dc:identifier>urn:t:1</dc:identifier><dc:language>en</dc:language></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/><item id="p1" href="img/a.png" media-type="image/png"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
                ),
                (
                    "OEBPS/ch1.xhtml",
                    br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><img src="img/a.png"/></body></html>"#,
                ),
                ("OEBPS/img/a.png", &tiny_png(i as u8 * 40, 10, 10, 255)),
            ],
        );
        books.push(book);
    }
    let settings = Settings {
        format: OutputFormat::Png,
        ..Default::default()
    };
    // Preview twice: second run hits the preview cache, same result.
    for _ in 0..2 {
        let rx = spawn_batch_worker(books.clone(), settings, Language::En, BatchMode::Preview);
        let mut logs = 0;
        while let Ok(ev) = rx.recv() {
            match ev {
                WorkerEvent::Log(_) => logs += 1,
                WorkerEvent::Done => break,
                WorkerEvent::Progress { .. } => {}
            }
        }
        assert!(logs >= 4, "expected per-book logs, got {logs}");
    }
    // Convert in parallel: all four outputs exist.
    let out = tmp.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let rx = spawn_batch_worker(
        books,
        settings,
        Language::En,
        BatchMode::Convert(out.clone()),
    );
    while let Ok(ev) = rx.recv() {
        if matches!(ev, WorkerEvent::Done) {
            break;
        }
    }
    for i in 0..4 {
        assert!(out.join(format!("book{i}_png.epub")).is_file(), "book{i}");
    }
}

#[cfg(feature = "gui")]
#[test]
fn nf2_06_07_drop_detaches_and_queue_cap() {
    use nuflow_epub_optimizer::app::{App, MAX_QUEUE_FILES};
    use nuflow_epub_optimizer::types::AppPrefs;
    // Drop with an attached (never-finishing) worker channel returns fast.
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    let mut app = App::with_prefs(AppPrefs::default(), Language::En);
    app.attach_worker(rx);
    let start = std::time::Instant::now();
    drop(app);
    assert!(start.elapsed() < std::time::Duration::from_secs(2));
    drop(tx);

    // Queue cap: excess files counted as skipped_over_cap.
    let tmp = tempfile::tempdir().unwrap();
    let mut app = App::with_prefs(AppPrefs::default(), Language::En);
    // Prefill to the cap directly (creating 10k files would be slow/flaky).
    for i in 0..MAX_QUEUE_FILES {
        app.files.push(tmp.path().join(format!("prefill{i}.epub")));
    }
    let paths: Vec<_> = (0..5)
        .map(|i| {
            let p = tmp.path().join(format!("b{i}.epub"));
            std::fs::write(&p, b"x").unwrap();
            p
        })
        .collect();
    let report = app.add_with_report(paths);
    assert_eq!(report.added, 0);
    assert_eq!(report.skipped_over_cap, 5);
}
