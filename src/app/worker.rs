use super::console::{
    display_file_name, format_compact_log_lines_localized, format_summary_log_line_localized,
    LogKind, LogLine,
};
use crate::{
    i18n, pipeline,
    types::{Settings, Stats},
};
use anyhow::Result;
use std::{
    any::Any,
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

pub enum WorkerEvent {
    Log(LogLine),
    Done,
}

pub enum BatchMode {
    Preview,
    Convert(PathBuf),
}

struct DoneGuard {
    tx: Sender<WorkerEvent>,
}

impl Drop for DoneGuard {
    fn drop(&mut self) {
        let _ = self.tx.send(WorkerEvent::Done);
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

pub fn spawn_batch_worker(
    files: Vec<PathBuf>,
    settings: Settings,
    lang: i18n::Language,
    mode: BatchMode,
) -> Receiver<WorkerEvent> {
    let tr = lang.tr();
    let (tx, rx) = mpsc::channel();
    let total = files.len();

    thread::spawn(move || {
        let _done_guard = DoneGuard { tx: tx.clone() };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut success_count = 0usize;
            let mut total_orig_bytes = 0u64;
            let mut total_new_bytes = 0u64;

            for p in files {
                let orig_bytes = p.metadata().ok().map(|m| m.len());
                let outcome: Result<(PathBuf, Option<u64>, Stats)> = match &mode {
                    BatchMode::Preview => (|| {
                        let tmp = tempfile::tempdir()?;
                        let (out, stats) = pipeline::process(&p, settings, tmp.path())?;
                        let new_bytes = out.metadata().ok().map(|m| m.len());
                        Ok((p.clone(), new_bytes, stats))
                    })(),
                    BatchMode::Convert(dir) => {
                        pipeline::process(&p, settings, dir).map(|(out, stats)| {
                            let new_bytes = out.metadata().ok().map(|m| m.len());
                            (out, new_bytes, stats)
                        })
                    }
                };

                match outcome {
                    Ok((display_path, new_bytes, stats)) => {
                        success_count += 1;
                        if let (Some(a), Some(b)) = (orig_bytes, new_bytes) {
                            total_orig_bytes += a;
                            total_new_bytes += b;
                        }
                        for line in format_compact_log_lines_localized(
                            &display_path,
                            orig_bytes,
                            new_bytes,
                            &stats,
                            settings.format,
                            lang,
                        ) {
                            let _ = tx.send(WorkerEvent::Log(line));
                        }
                    }
                    Err(e) => {
                        let fail_label = match &mode {
                            BatchMode::Preview => tr.log_preview_failed,
                            BatchMode::Convert(_) => tr.log_failed,
                        };
                        let _ = tx.send(WorkerEvent::Log(LogLine {
                            kind: LogKind::Error,
                            text: format!("✗ {fail_label} {}: {e:#}", display_file_name(&p)),
                            bold_range: None,
                        }));
                    }
                }
            }

            if total > 0 {
                let summary_line = format_summary_log_line_localized(
                    success_count,
                    total,
                    total_orig_bytes,
                    total_new_bytes,
                    lang,
                );
                let _ = tx.send(WorkerEvent::Log(summary_line));
            }
        }));

        if let Err(payload) = result {
            let reason = format_panic_payload(payload.as_ref());
            let _ = tx.send(WorkerEvent::Log(LogLine {
                kind: LogKind::Error,
                text: format!("✗ {} (internal error: {reason})", tr.log_failed),
                bold_range: None,
            }));
        }
    });

    rx
}
