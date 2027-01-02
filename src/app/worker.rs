use super::console::{
    display_file_name, format_compact_log_lines_localized, format_summary_log_line_localized,
    LogKind, LogLine,
};
use crate::{
    errors::{error_code, ErrorCode},
    i18n, pipeline,
    types::{CancelToken, Settings, Stats},
};
use anyhow::Result;
use std::{
    any::Any,
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc,
    },
    thread,
};

pub type RepaintCallback = Arc<dyn Fn() + Send + Sync>;

struct EventNotifier {
    on_event: Option<RepaintCallback>,
    last_log_repaint: Option<std::time::Instant>,
}

impl EventNotifier {
    fn new(on_event: Option<RepaintCallback>) -> Self {
        Self {
            on_event,
            last_log_repaint: None,
        }
    }

    fn send(&mut self, tx: &SyncSender<WorkerEvent>, event: WorkerEvent) -> bool {
        let is_log = matches!(event, WorkerEvent::Log(_));
        let ok = tx.send(event).is_ok();
        if ok {
            if let Some(cb) = &self.on_event {
                let now = std::time::Instant::now();
                let should_fire = !is_log
                    || self.last_log_repaint.is_none_or(|last| {
                        now.duration_since(last) >= std::time::Duration::from_millis(33)
                    });
                if should_fire {
                    self.last_log_repaint = Some(now);
                    cb();
                }
            }
        }
        ok
    }
}

pub enum WorkerEvent {
    Log(LogLine),
    /// Per-file progress (NF-05): `done` of `total` files finished.
    Progress {
        done: usize,
        total: usize,
        file: String,
    },
    Done,
}

pub enum BatchMode {
    Preview,
    Convert(PathBuf),
}

struct DoneGuard {
    tx: SyncSender<WorkerEvent>,
    on_event: Option<RepaintCallback>,
}

impl Drop for DoneGuard {
    fn drop(&mut self) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            match self.tx.try_send(WorkerEvent::Done) {
                Ok(()) => {
                    if let Some(cb) = &self.on_event {
                        cb();
                    }
                    return;
                }
                Err(mpsc::TrySendError::Disconnected(_)) => return,
                Err(mpsc::TrySendError::Full(_)) => {
                    if std::time::Instant::now() >= deadline {
                        return;
                    }
                    thread::sleep(std::time::Duration::from_millis(10));
                }
            }
        }
    }
}

fn format_panic_payload(payload: &(dyn Any + Send)) -> String {
    if let Some(msg) = payload.downcast_ref::<&str>() {
        (*msg).to_owned()
    } else if let Some(msg) = payload.downcast_ref::<String>() {
        msg.clone()
    } else {
        "unknown panic payload".to_owned()
    }
}

/// Localized headline + English detail secondary (NF-10).
pub fn format_error_localized(err: &anyhow::Error, lang: i18n::Language) -> String {
    match error_code(err) {
        Some(code) => format!("{} ({err:#})", lang.error_label(code)),
        None => format!("{err:#}"),
    }
}

/// NF2-05: preview result cache keyed by (path, length, mtime, settings).
/// Re-running Preview on an unchanged queue/settings no longer redoes the
/// full pipeline per book. Convert never reads the cache (it must write).
const PREVIEW_CACHE_CAP: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct PreviewSettingsKey {
    format: u8,
    lossless: bool,
    quality_bits: u32,
    limits: Option<(u32, u32)>,
    remove_fonts: bool,
    drop_layout: bool,
    remove_unused_css: bool,
    repair: bool,
    clean: bool,
    categories: [bool; 5],
    strip_alt: bool,
    duplicates: bool,
    unused: bool,
    grayscale: bool,
    append_format_suffix: bool,
}

impl From<Settings> for PreviewSettingsKey {
    fn from(s: Settings) -> Self {
        let format = match s.format {
            crate::types::OutputFormat::Webp => 0,
            crate::types::OutputFormat::Jpeg => 1,
            crate::types::OutputFormat::Png => 2,
        };
        let quality_bits = if s.quality == 0.0 {
            0.0f32.to_bits()
        } else {
            s.quality.to_bits()
        };
        Self {
            format,
            lossless: s.lossless,
            quality_bits,
            limits: s.limits,
            remove_fonts: s.remove_fonts,
            drop_layout: s.drop_layout,
            remove_unused_css: s.remove_unused_css,
            repair: s.repair,
            clean: s.clean,
            categories: s.categories.as_array(),
            strip_alt: s.strip_alt,
            duplicates: s.duplicates,
            unused: s.unused,
            grayscale: s.grayscale,
            append_format_suffix: s.append_format_suffix,
        }
    }
}

type PreviewKey = (
    PathBuf,
    u64,
    Option<std::time::SystemTime>,
    PreviewSettingsKey,
);

struct PreviewCacheState {
    entries: std::collections::HashMap<PreviewKey, (Option<u64>, Stats)>,
    order: std::collections::VecDeque<PreviewKey>,
}

impl PreviewCacheState {
    fn new() -> Self {
        Self {
            entries: std::collections::HashMap::new(),
            order: std::collections::VecDeque::new(),
        }
    }

    fn insert(&mut self, key: PreviewKey, value: (Option<u64>, Stats)) {
        if !self.entries.contains_key(&key) {
            while self.entries.len() >= PREVIEW_CACHE_CAP {
                if let Some(oldest) = self.order.pop_front() {
                    self.entries.remove(&oldest);
                } else {
                    break;
                }
            }
            self.order.push_back(key.clone());
        }
        self.entries.insert(key, value);
    }
}

type PreviewCache = std::sync::Mutex<PreviewCacheState>;
fn preview_cache() -> &'static PreviewCache {
    static CACHE: std::sync::OnceLock<PreviewCache> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(PreviewCacheState::new()))
}

const SMALL_BOOK_LIMIT_BYTES: u64 = 32 * 1024 * 1024;

fn compute_book_threads(file_sizes: &[Option<u64>], available_parallelism: usize) -> usize {
    let all_small = file_sizes
        .iter()
        .all(|size| size.is_some_and(|len| len <= SMALL_BOOK_LIMIT_BYTES));
    if file_sizes.len() < 2 || !all_small {
        1
    } else {
        available_parallelism.clamp(1, 4)
    }
}

fn process_one(
    p: &Path,
    settings: Settings,
    mode: &BatchMode,
    cancel: &CancelToken,
    dir_keys: Option<&mut HashSet<String>>,
) -> Result<(PathBuf, Option<u64>, Stats)> {
    match mode {
        BatchMode::Preview => {
            cancel.check()?;
            let cache_key = p.metadata().ok().and_then(|meta| {
                let mtime = meta.modified().ok()?;
                Some((
                    p.to_path_buf(),
                    meta.len(),
                    Some(mtime),
                    PreviewSettingsKey::from(settings),
                ))
            });
            if let Some(ref key) = cache_key {
                if let Ok(cache) = preview_cache().lock() {
                    if let Some((new_bytes, stats)) = cache.entries.get(key) {
                        return Ok((p.to_path_buf(), *new_bytes, stats.clone()));
                    }
                }
            }
            let tmp = tempfile::tempdir()?;
            let (out, stats) = pipeline::process_cancellable(p, settings, tmp.path(), cancel)?;
            let new_bytes = out.metadata().ok().map(|m| m.len());
            if let Some(key) = cache_key {
                if let Ok(mut cache) = preview_cache().lock() {
                    cache.insert(key, (new_bytes, stats.clone()));
                }
            }
            Ok((p.to_path_buf(), new_bytes, stats))
        }
        BatchMode::Convert(dir) => pipeline::process_cancellable_with_dir_keys(
            p, settings, dir, cancel, dir_keys,
        )
        .map(|(out, stats)| {
            let new_bytes = out.metadata().ok().map(|m| m.len());
            (out, new_bytes, stats)
        }),
    }
}

pub fn spawn_batch_worker(
    files: Vec<PathBuf>,
    settings: Settings,
    lang: i18n::Language,
    mode: BatchMode,
) -> Receiver<WorkerEvent> {
    spawn_batch_worker_cancellable(files, settings, lang, mode, CancelToken::new())
}

pub fn spawn_batch_worker_cancellable(
    files: Vec<PathBuf>,
    settings: Settings,
    lang: i18n::Language,
    mode: BatchMode,
    cancel: CancelToken,
) -> Receiver<WorkerEvent> {
    spawn_batch_worker_with_repaint(files, settings, lang, mode, cancel, None)
}

/// Spawns a batch worker backed by a bounded `sync_channel(64)`.
/// If the receiver stops draining (e.g. during a modal OS dialog), sends may
/// block for backpressure. The `JoinHandle` is detached; internal callers that
/// need explicit reaping should use `spawn_batch_worker_with_handle`.
pub fn spawn_batch_worker_with_repaint(
    files: Vec<PathBuf>,
    settings: Settings,
    lang: i18n::Language,
    mode: BatchMode,
    cancel: CancelToken,
    on_event: Option<RepaintCallback>,
) -> Receiver<WorkerEvent> {
    spawn_batch_worker_with_handle(files, settings, lang, mode, cancel, on_event).0
}

pub(super) fn spawn_batch_worker_with_handle(
    files: Vec<PathBuf>,
    settings: Settings,
    lang: i18n::Language,
    mode: BatchMode,
    cancel: CancelToken,
    on_event: Option<RepaintCallback>,
) -> (
    Receiver<WorkerEvent>,
    thread::JoinHandle<()>,
    Arc<AtomicBool>,
) {
    let tr = lang.tr();
    // Bounded channel (NF-05): a stalled UI cannot accumulate unbounded events.
    let (tx, rx) = mpsc::sync_channel(64);
    let total = files.len();
    let completed = Arc::new(AtomicBool::new(false));
    let completed_worker = Arc::clone(&completed);

    let handle = thread::spawn(move || {
        let _done_guard = DoneGuard {
            tx: tx.clone(),
            on_event: on_event.clone(),
        };
        let mut notifier = EventNotifier::new(on_event.clone());
        let mut success_count = 0usize;
        let mut total_orig_bytes = 0u64;
        let mut total_new_bytes = 0u64;
        let mut cancelled = false;
        let mut disconnected = false;
        let mut convert_dir_keys: Option<HashSet<String>> = match &mode {
            BatchMode::Convert(dir) => {
                let scan = std::fs::read_dir(dir).and_then(|entries| {
                    let mut keys = HashSet::new();
                    for entry in entries {
                        let e = entry?;
                        keys.insert(crate::types::collision_key(
                            &e.file_name().to_string_lossy(),
                        ));
                    }
                    Ok(keys)
                });
                match scan {
                    Ok(keys) => Some(keys),
                    Err(err) => {
                        if !notifier.send(
                            &tx,
                            WorkerEvent::Log(LogLine {
                                kind: LogKind::Warning,
                                text: format!(
                                    "⚠ {}",
                                    lang.msg_output_scan_failed(
                                        &dir.display().to_string(),
                                        &err.to_string(),
                                    )
                                ),
                                bold_range: None,
                            }),
                        ) {
                            disconnected = true;
                        }
                        None
                    }
                }
            }
            BatchMode::Preview => None,
        };

        // NF2-05: bounded book-level parallelism for batches of small books
        // (image parallelism inside one book cannot help many-small-books).
        // Large or un-stat-able books stay sequential so per-book memory budgets
        // are not multiplied. Logs/progress are emitted in queue order after each
        // chunk, so output order stays deterministic; output-name keys are
        // reserved sequentially before a chunk runs, preserving collision
        // semantics.
        let file_sizes: Vec<Option<u64>> = files
            .iter()
            .map(|p| p.metadata().ok().map(|m| m.len()))
            .collect();
        let available = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        let book_threads = compute_book_threads(&file_sizes, available);
        enum Outcome {
            Ok(PathBuf, Option<u64>, Stats),
            Err(anyhow::Error),
            Panic(String),
        }
        let mut index = 0usize;
        while index < files.len() {
            if disconnected || cancel.is_cancelled() {
                cancelled = !disconnected;
                break;
            }
            let chunk_end = (index + book_threads).min(files.len());
            let chunk = &files[index..chunk_end];
            if !notifier.send(
                &tx,
                WorkerEvent::Progress {
                    done: index,
                    total,
                    file: display_file_name(&chunk[0]),
                },
            ) {
                disconnected = true;
                cancel.cancel();
                break;
            }
            let orig_sizes: Vec<Option<u64>> = chunk
                .iter()
                .map(|p| p.metadata().ok().map(|m| m.len()))
                .collect();
            // Reserve output keys sequentially (Convert only).
            let mut reserved: Vec<(bool, Option<String>)> = Vec::with_capacity(chunk.len());
            for p in chunk {
                let entry = match (&mode, convert_dir_keys.as_mut()) {
                    (BatchMode::Convert(_), Some(keys)) => {
                        let key =
                            crate::types::collision_key(&pipeline::output_filename(p, settings));
                        if keys.insert(key.clone()) {
                            (true, Some(key))
                        } else {
                            (false, None)
                        }
                    }
                    _ => (true, None),
                };
                reserved.push(entry);
            }
            let outcomes: Vec<Outcome> = if book_threads <= 1 {
                chunk
                    .iter()
                    .zip(&reserved)
                    .map(|(p, &(ok, _))| {
                        if !ok {
                            return Outcome::Err(
                                crate::errors::NuflowError::new(
                                    ErrorCode::OutputExists,
                                    format!("Output exists or matches original: {}", p.display()),
                                )
                                .into(),
                            );
                        }
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            process_one(p, settings, &mode, &cancel, None)
                        })) {
                            Ok(Ok((d, n, st))) => Outcome::Ok(d, n, st),
                            Ok(Err(e)) => Outcome::Err(e),
                            Err(payload) => Outcome::Panic(format_panic_payload(payload.as_ref())),
                        }
                    })
                    .collect()
            } else {
                std::thread::scope(|scope| {
                    let handles: Vec<_> = chunk
                        .iter()
                        .zip(&reserved)
                        .map(|(p, &(ok, _))| {
                            let mode_ref = &mode;
                            let cancel_ref = &cancel;
                            scope.spawn(move || {
                                if !ok {
                                    return Outcome::Err(
                                        crate::errors::NuflowError::new(
                                            ErrorCode::OutputExists,
                                            format!(
                                                "Output exists or matches original: {}",
                                                p.display()
                                            ),
                                        )
                                        .into(),
                                    );
                                }
                                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                    process_one(p, settings, mode_ref, cancel_ref, None)
                                })) {
                                    Ok(Ok((d, n, st))) => Outcome::Ok(d, n, st),
                                    Ok(Err(e)) => Outcome::Err(e),
                                    Err(payload) => {
                                        Outcome::Panic(format_panic_payload(payload.as_ref()))
                                    }
                                }
                            })
                        })
                        .collect();
                    handles
                        .into_iter()
                        .map(|h| {
                            h.join().unwrap_or_else(|payload| {
                                Outcome::Panic(format_panic_payload(payload.as_ref()))
                            })
                        })
                        .collect()
                })
            };
            for (offset, (outcome, (_, reserved_key))) in
                outcomes.into_iter().zip(reserved).enumerate()
            {
                let p = &chunk[offset];
                let current_name = display_file_name(p);
                let orig_bytes = orig_sizes[offset];
                let should_release_key = match &outcome {
                    Outcome::Ok(_, _, _) => false,
                    Outcome::Err(e) => error_code(e) != Some(ErrorCode::OutputExists),
                    Outcome::Panic(_) => true,
                };
                if should_release_key {
                    if let (BatchMode::Convert(dir), Some(keys), Some(key)) =
                        (&mode, convert_dir_keys.as_mut(), reserved_key.as_ref())
                    {
                        let target = dir.join(pipeline::output_filename(p, settings));
                        if std::fs::symlink_metadata(&target).is_err() {
                            keys.remove(key);
                        }
                    }
                }
                match outcome {
                    Outcome::Ok(display_path, new_bytes, stats) => {
                        success_count += 1;
                        if let (Some(a), Some(b)) = (orig_bytes, new_bytes) {
                            total_orig_bytes = total_orig_bytes.saturating_add(a);
                            total_new_bytes = total_new_bytes.saturating_add(b);
                        }
                        for line in format_compact_log_lines_localized(
                            &display_path,
                            orig_bytes,
                            new_bytes,
                            &stats,
                            settings.format,
                            lang,
                        ) {
                            if !notifier.send(&tx, WorkerEvent::Log(line)) {
                                disconnected = true;
                                break;
                            }
                        }
                    }
                    Outcome::Err(e) => {
                        if error_code(&e) == Some(ErrorCode::Cancelled) {
                            cancelled = true;
                        } else {
                            let fail_label = match &mode {
                                BatchMode::Preview => tr.log_preview_failed,
                                BatchMode::Convert(_) => tr.log_failed,
                            };
                            if !notifier.send(
                                &tx,
                                WorkerEvent::Log(LogLine {
                                    kind: LogKind::Error,
                                    text: format!(
                                        "✗ {fail_label} {}: {}",
                                        current_name,
                                        format_error_localized(&e, lang)
                                    ),
                                    bold_range: None,
                                }),
                            ) {
                                disconnected = true;
                            }
                        }
                    }
                    Outcome::Panic(reason) => {
                        if !notifier.send(
                            &tx,
                            WorkerEvent::Log(LogLine {
                                kind: LogKind::Error,
                                text: format!(
                                    "✗ {} {}: {} ({reason})",
                                    tr.log_failed,
                                    current_name,
                                    lang.error_label(ErrorCode::Internal)
                                ),
                                bold_range: None,
                            }),
                        ) {
                            disconnected = true;
                        }
                    }
                }
                let done = index + offset + 1;
                let progress_file = if done == total {
                    String::new()
                } else {
                    current_name
                };
                if disconnected
                    || !notifier.send(
                        &tx,
                        WorkerEvent::Progress {
                            done,
                            total,
                            file: progress_file,
                        },
                    )
                {
                    disconnected = true;
                    cancel.cancel();
                    break;
                }
            }
            index = chunk_end;
            if cancelled {
                break;
            }
        }

        if !disconnected && cancelled {
            let _ = notifier.send(
                &tx,
                WorkerEvent::Log(LogLine {
                    kind: LogKind::Error,
                    text: format!("✗ {}", lang.log_cancelled()),
                    bold_range: None,
                }),
            );
        }
        if !disconnected && total > 0 {
            let summary_line = format_summary_log_line_localized(
                success_count,
                total,
                total_orig_bytes,
                total_new_bytes,
                lang,
            );
            let _ = notifier.send(&tx, WorkerEvent::Log(summary_line));
        }
        completed_worker.store(true, Ordering::Release);
    });

    (rx, handle, completed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_cache_evicts_oldest_without_clearing_all_entries() {
        let mut cache = PreviewCacheState::new();
        let settings_key = PreviewSettingsKey::from(Settings::default());
        for i in 0..=PREVIEW_CACHE_CAP {
            let key = (
                PathBuf::from(format!("/tmp/book_{i}.epub")),
                100 + i as u64,
                None,
                settings_key,
            );
            cache.insert(key, (Some(50), Stats::default()));
        }
        assert_eq!(cache.entries.len(), PREVIEW_CACHE_CAP);
        assert_eq!(cache.order.len(), PREVIEW_CACHE_CAP);
        let evicted_key = (PathBuf::from("/tmp/book_0.epub"), 100, None, settings_key);
        let retained_key = (PathBuf::from("/tmp/book_1.epub"), 101, None, settings_key);
        assert!(!cache.entries.contains_key(&evicted_key));
        assert!(cache.entries.contains_key(&retained_key));
    }

    #[test]
    fn preview_settings_key_distinguishes_all_settings_and_normalizes_zero() {
        let mut a = Settings {
            quality: 0.0,
            ..Default::default()
        };
        let b = Settings {
            quality: -0.0,
            ..Default::default()
        };
        assert_eq!(PreviewSettingsKey::from(a), PreviewSettingsKey::from(b));
        a.remove_unused_css = true;
        assert_ne!(PreviewSettingsKey::from(a), PreviewSettingsKey::from(b));
    }

    #[test]
    fn compute_book_threads_stays_sequential_for_unknown_or_large_sizes() {
        assert_eq!(compute_book_threads(&[Some(1024)], 8), 1);
        assert_eq!(compute_book_threads(&[Some(1024), Some(2048)], 8), 4);
        assert_eq!(compute_book_threads(&[Some(1024), Some(2048)], 2), 2);
        assert_eq!(compute_book_threads(&[Some(1024), None], 8), 1);
        assert_eq!(
            compute_book_threads(&[Some(1024), Some(32 * 1024 * 1024 + 1)], 8),
            1
        );
        assert_eq!(
            compute_book_threads(&[Some(32 * 1024 * 1024), Some(32 * 1024 * 1024)], 8),
            4
        );
    }
}
