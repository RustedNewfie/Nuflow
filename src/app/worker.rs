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
type PreviewCache = std::sync::Mutex<
    std::collections::HashMap<
        (PathBuf, u64, Option<std::time::SystemTime>, String),
        (Option<u64>, Stats),
    >,
>;
fn preview_cache() -> &'static PreviewCache {
    static CACHE: std::sync::OnceLock<PreviewCache> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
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
            let meta = p.metadata().ok();
            let key = (
                p.to_path_buf(),
                meta.as_ref().map(|m| m.len()).unwrap_or(0),
                meta.and_then(|m| m.modified().ok()),
                format!("{settings:?}"),
            );
            if let Ok(cache) = preview_cache().lock() {
                if let Some((new_bytes, stats)) = cache.get(&key) {
                    return Ok((p.to_path_buf(), *new_bytes, stats.clone()));
                }
            }
            let tmp = tempfile::tempdir()?;
            let (out, stats) = pipeline::process_cancellable(p, settings, tmp.path(), cancel)?;
            let new_bytes = out.metadata().ok().map(|m| m.len());
            if let Ok(mut cache) = preview_cache().lock() {
                if cache.len() >= 256 {
                    cache.clear();
                }
                cache.insert(key, (new_bytes, stats.clone()));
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
            BatchMode::Convert(dir) => match std::fs::read_dir(dir) {
                Ok(entries) => Some(
                    entries
                        .flatten()
                        .map(|e| crate::types::collision_key(&e.file_name().to_string_lossy()))
                        .collect(),
                ),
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
            },
            BatchMode::Preview => None,
        };

        // NF2-05: bounded book-level parallelism for batches of small books
        // (image parallelism inside one book cannot help many-small-books).
        // Large books stay sequential so per-book memory budgets are not
        // multiplied. Logs/progress are emitted in queue order after each
        // chunk, so output order stays deterministic; output-name keys are
        // reserved sequentially before a chunk runs, preserving collision
        // semantics.
        let book_threads = {
            let small = files
                .iter()
                .all(|p| p.metadata().map(|m| m.len()).unwrap_or(0) <= 32 * 1024 * 1024);
            if files.len() < 2 || !small {
                1
            } else {
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(1)
                    .clamp(1, 4)
            }
        };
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
            // Reserve output keys sequentially (Convert only).
            let mut reserved: Vec<bool> = Vec::with_capacity(chunk.len());
            for p in chunk {
                let ok = match (&mode, convert_dir_keys.as_mut()) {
                    (BatchMode::Convert(_), Some(keys)) => {
                        let key =
                            crate::types::collision_key(&pipeline::output_filename(p, settings));
                        keys.insert(key)
                    }
                    _ => true,
                };
                reserved.push(ok);
            }
            let outcomes: Vec<Outcome> = if book_threads <= 1 {
                chunk
                    .iter()
                    .zip(&reserved)
                    .map(|(p, &ok)| {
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
                        .map(|(p, &ok)| {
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
            for (offset, outcome) in outcomes.into_iter().enumerate() {
                let p = &chunk[offset];
                let current_name = display_file_name(p);
                let orig_bytes = p.metadata().ok().map(|m| m.len());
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
                if disconnected
                    || !notifier.send(
                        &tx,
                        WorkerEvent::Progress {
                            done: index + offset + 1,
                            total,
                            file: String::new(),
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
