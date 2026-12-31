use crate::{
    i18n,
    types::{OutputFormat, Stats},
};
use eframe::egui;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LogLine {
    pub kind: LogKind,
    pub text: String,
    pub bold_range: Option<std::ops::Range<usize>>,
}

pub fn format_byte_size(bytes: u64) -> String {
    if bytes < 1_000_000 {
        format!("{:.1} KB", bytes as f64 / 1e3)
    } else {
        format!("{:.2} MB", bytes as f64 / 1e6)
    }
}

pub fn format_byte_size_pair(orig_bytes: u64, new_bytes: u64) -> String {
    let pct = if orig_bytes > 0 {
        100.0 * (orig_bytes as f64 - new_bytes as f64) / orig_bytes as f64
    } else {
        0.0
    };
    if orig_bytes < 1_000_000 && new_bytes < 1_000_000 {
        format!(
            "{:.1}→{:.1} KB ({pct:+.1}%)",
            orig_bytes as f64 / 1e3,
            new_bytes as f64 / 1e3
        )
    } else {
        format!(
            "{:.2}→{:.2} MB ({pct:+.1}%)",
            orig_bytes as f64 / 1e6,
            new_bytes as f64 / 1e6
        )
    }
}

pub fn display_file_name(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| path.display().to_string())
}

pub fn format_compact_log_lines_localized(
    display_path: &Path,
    orig_bytes: Option<u64>,
    new_bytes: Option<u64>,
    s: &Stats,
    format: OutputFormat,
    lang: i18n::Language,
) -> Vec<LogLine> {
    let tr = lang.tr();
    let name = display_file_name(display_path);
    let mut text = format!("✓ {name}: ");
    let bold_range = match (orig_bytes, new_bytes) {
        (Some(a), Some(b)) => {
            let size_span = format_byte_size_pair(a, b);
            let start = text.len();
            text.push_str(&size_span);
            let end = text.len();
            text.push_str(" · ");
            Some(start..end)
        }
        _ => None,
    };

    let mut parts = vec![format!(
        "{} {} ({})",
        s.images,
        tr.log_images,
        format.label()
    )];
    if s.resized > 0 {
        parts.push(format!("{} {}", s.resized, tr.log_resized));
    }
    if s.alt_stripped > 0 {
        parts.push(format!("{} {}", s.alt_stripped, tr.log_alt_removed));
    }
    if s.os_artifacts_removed > 0 {
        parts.push(format!(
            "{} {}",
            s.os_artifacts_removed,
            lang.log_os_artifacts_removed()
        ));
    }
    if s.fonts_removed > 0 {
        parts.push(format!("{} {}", s.fonts_removed, tr.log_fonts_removed));
    }
    if s.layout_rules_removed > 0 {
        parts.push(format!(
            "{} {}",
            s.layout_rules_removed, tr.log_layout_removed
        ));
    }
    if s.unused_stylesheets_removed > 0 {
        parts.push(format!(
            "{} {}",
            s.unused_stylesheets_removed,
            lang.log_unused_stylesheets_removed()
        ));
    }
    if s.unused_css_rules_removed > 0 {
        parts.push(format!(
            "{} {}",
            s.unused_css_rules_removed,
            lang.log_unused_css_rules_removed()
        ));
    }
    if s.duplicates > 0 {
        parts.push(format!("{} {}", s.duplicates, tr.log_duplicates_removed));
    }
    if s.unused > 0 {
        parts.push(format!("{} {}", s.unused, tr.log_unused_removed));
    }
    if s.images_preserved > 0 {
        parts.push(format!(
            "{} {}",
            s.images_preserved,
            lang.log_images_preserved()
        ));
    }
    if s.grayscale > 0 {
        parts.push(format!("{} {}", s.grayscale, tr.log_grayscale));
    }
    if s.repair_issues > 0 {
        parts.push(format!("{} {}", s.repair_issues, tr.log_repair));
    }
    if s.clean_issues > 0 {
        parts.push(format!("{} {}", s.clean_issues, tr.log_cleanup));
    }
    text.push_str(&parts.join(", "));

    let mut lines = vec![LogLine {
        kind: LogKind::Success,
        text,
        bold_range,
    }];

    for warning in &s.warnings {
        lines.push(LogLine {
            kind: LogKind::Warning,
            text: format!("  ⚠ {warning}"),
            bold_range: None,
        });
    }
    if !s.details.is_empty() {
        let details = s
            .details
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(LogLine {
            kind: LogKind::Info,
            text: format!("  {details}"),
            bold_range: None,
        });
    }

    lines
}

pub fn format_summary_log_line_localized(
    success_count: usize,
    total_count: usize,
    total_orig_bytes: u64,
    total_new_bytes: u64,
    lang: i18n::Language,
) -> LogLine {
    let saved_bytes = total_orig_bytes as f64 - total_new_bytes as f64;
    let saved_mb = saved_bytes / 1e6;
    let pct = if total_orig_bytes > 0 {
        100.0 * saved_bytes / total_orig_bytes as f64
    } else {
        0.0
    };

    let (prefix, bold_span) = lang.format_batch_summary(success_count, total_count, saved_mb, pct);
    let start = prefix.len();
    let text = format!("{prefix}{bold_span}");
    let end = text.len();

    let kind = if total_count > 0 && success_count == total_count {
        LogKind::Success
    } else if success_count > 0 {
        LogKind::Warning
    } else {
        LogKind::Error
    };

    LogLine {
        kind,
        text,
        bold_range: Some(start..end),
    }
}

pub fn format_full_log<'a>(lines: impl IntoIterator<Item = &'a LogLine>) -> String {
    lines
        .into_iter()
        .map(|l| l.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn log_line_color(kind: LogKind, is_dark: bool) -> egui::Color32 {
    match (kind, is_dark) {
        (LogKind::Success, true) => egui::Color32::from_rgb(74, 222, 128),
        (LogKind::Success, false) => egui::Color32::from_rgb(21, 128, 61),
        (LogKind::Warning, true) => egui::Color32::from_rgb(251, 191, 36),
        (LogKind::Warning, false) => egui::Color32::from_rgb(180, 83, 9),
        (LogKind::Error, true) => egui::Color32::from_rgb(248, 113, 113),
        (LogKind::Error, false) => egui::Color32::from_rgb(185, 28, 28),
        (LogKind::Info, true) => egui::Color32::WHITE,
        (LogKind::Info, false) => egui::Color32::BLACK,
    }
}

pub fn build_log_layout_job<'a>(
    lines: impl IntoIterator<Item = &'a LogLine>,
    font_id: egui::FontId,
    wrap_width: f32,
    is_dark: bool,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap_width;
    // Push sections directly instead of `LayoutJob::append`, which merges
    // adjacent same-format sections: with a Monospace base font the bold
    // range keeps the same font_id/color as normal text, and merging would
    // silently drop the bold-range section boundary.
    fn push_section(job: &mut egui::text::LayoutJob, text: &str, format: egui::TextFormat) {
        let start = job.text.len();
        job.text += text;
        let byte_range = egui::text::ByteIndex(start)..egui::text::ByteIndex(job.text.len());
        job.sections
            .push(egui::text::LayoutSection::new(byte_range, format));
    }
    let bold_font_id = if font_id.family == egui::FontFamily::Monospace {
        font_id.clone()
    } else {
        egui::FontId::new(font_id.size, egui::FontFamily::Name("BitterBold".into()))
    };
    for (idx, line) in lines.into_iter().enumerate() {
        if idx > 0 {
            push_section(
                &mut job,
                "\n",
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: log_line_color(LogKind::Info, is_dark),
                    ..Default::default()
                },
            );
        }
        let color = log_line_color(line.kind, is_dark);
        let normal_fmt = egui::TextFormat {
            font_id: font_id.clone(),
            color,
            ..Default::default()
        };
        if let Some(range) = &line.bold_range {
            if range.start < range.end
                && range.end <= line.text.len()
                && line.text.is_char_boundary(range.start)
                && line.text.is_char_boundary(range.end)
            {
                if range.start > 0 {
                    push_section(&mut job, &line.text[..range.start], normal_fmt.clone());
                }
                push_section(
                    &mut job,
                    &line.text[range.start..range.end],
                    egui::TextFormat {
                        font_id: bold_font_id.clone(),
                        color,
                        ..Default::default()
                    },
                );
                if range.end < line.text.len() {
                    push_section(&mut job, &line.text[range.end..], normal_fmt);
                }
                continue;
            }
        }
        push_section(&mut job, &line.text, normal_fmt);
    }
    job
}
