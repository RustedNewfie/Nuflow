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

fn process_one(
    p: &Path,
    settings: Settings,
    mode: &BatchMode,
    cancel: &CancelToken,
    dir_keys: Option<&mut HashSet<String>>,
) -> Result<(PathBuf, Option<u64>, Stats)> {
    match mode {
        BatchMode::Preview => {
            let tmp = tempfile::tempdir()?;
            let (out, stats) = pipeline::process_cancellable(p, settings, tmp.path(), cancel)?;
            let new_bytes = out.metadata().ok().map(|m| m.len());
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

        for (index, p) in files.into_iter().enumerate() {
            if disconnected || cancel.is_cancelled() {
                cancelled = !disconnected;
                break;
            }
            let current_name = display_file_name(&p);
            if !notifier.send(
                &tx,
                WorkerEvent::Progress {
                    done: index,
                    total,
                    file: current_name.clone(),
                },
            ) {
                disconnected = true;
                cancel.cancel();
                break;
            }
            let orig_bytes = p.metadata().ok().map(|m| m.len());
            // Per-file catch_unwind (NF-05): one panic must not abort the batch.
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                process_one(&p, settings, &mode, &cancel, convert_dir_keys.as_mut())
            }));
            match outcome {
                Ok(Ok((display_path, new_bytes, stats))) => {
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
                Ok(Err(e)) => {
                    if error_code(&e) == Some(ErrorCode::Cancelled) {
                        cancelled = true;
                        break;
                    }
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
                Err(payload) => {
                    let reason = format_panic_payload(payload.as_ref());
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
                        done: index + 1,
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
