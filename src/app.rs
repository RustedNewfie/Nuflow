#[cfg(target_os = "macos")]
use crate::menu;
use crate::{
    i18n, pipeline,
    types::{self, OutputFormat, Settings, Stats},
};
use anyhow::Result;
use eframe::egui;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogKind {
    Info,
    Success,
    Error,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LogLine {
    pub kind: LogKind,
    pub text: String,
    pub bold_range: Option<std::ops::Range<usize>>,
}

pub fn display_file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| path.display().to_string())
}

pub fn format_compact_log_lines(
    display_path: &std::path::Path,
    orig_bytes: Option<u64>,
    new_bytes: Option<u64>,
    s: &Stats,
    format: OutputFormat,
    tr: &i18n::Translations,
) -> Vec<LogLine> {
    let name = display_file_name(display_path);
    let mut text = format!("✓ {name}: ");
    let bold_range = match (orig_bytes, new_bytes) {
        (Some(a), Some(b)) => {
            let pct = if a > 0 {
                100.0 * (a as f64 - b as f64) / a as f64
            } else {
                0.0
            };
            let size_span = format!("{:.2}→{:.2} MB ({pct:+.1}%)", a as f64 / 1e6, b as f64 / 1e6);
            let start = text.len();
            text.push_str(&size_span);
            let end = text.len();
            text.push_str(" · ");
            Some(start..end)
        }
        _ => None,
    };

    let mut parts = vec![format!("{} {} ({})", s.images, tr.log_images, format.label())];
    if s.resized > 0 {
        parts.push(format!("{} {}", s.resized, tr.log_resized));
    }
    if s.alt_stripped > 0 {
        parts.push(format!("{} {}", s.alt_stripped, tr.log_alt_removed));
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
    if s.duplicates > 0 {
        parts.push(format!("{} {}", s.duplicates, tr.log_duplicates_removed));
    }
    if s.unused > 0 {
        parts.push(format!("{} {}", s.unused, tr.log_unused_removed));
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

pub fn format_summary_log_line(
    success_count: usize,
    total_count: usize,
    total_orig_bytes: u64,
    total_new_bytes: u64,
) -> LogLine {
    let saved_bytes = total_orig_bytes as f64 - total_new_bytes as f64;
    let saved_mb = saved_bytes / 1e6;
    let pct = if total_orig_bytes > 0 {
        100.0 * saved_bytes / total_orig_bytes as f64
    } else {
        0.0
    };

    let prefix = format!("{success_count} out of {total_count} successfully converted - ");
    let bold_span = format!("Saved {saved_mb:.2} MB ({pct:.1}%)");
    let start = prefix.len();
    let text = format!("{prefix}{bold_span}");
    let end = text.len();

    let kind = if success_count > 0 {
        LogKind::Success
    } else {
        LogKind::Error
    };

    LogLine {
        kind,
        text,
        bold_range: Some(start..end),
    }
}

pub fn format_full_log(lines: &[LogLine]) -> String {
    lines
        .iter()
        .map(|l| l.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn log_line_color(kind: LogKind, is_dark: bool) -> egui::Color32 {
    match (kind, is_dark) {
        (LogKind::Success, true) => egui::Color32::from_rgb(74, 222, 128),
        (LogKind::Success, false) => egui::Color32::from_rgb(22, 163, 74),
        (LogKind::Error, true) => egui::Color32::from_rgb(248, 113, 113),
        (LogKind::Error, false) => egui::Color32::from_rgb(220, 38, 38),
        (LogKind::Info, true) => egui::Color32::WHITE,
        (LogKind::Info, false) => egui::Color32::BLACK,
    }
}

pub fn build_log_layout_job(
    lines: &[LogLine],
    font_id: egui::FontId,
    wrap_width: f32,
    is_dark: bool,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap_width;
    let bold_font_id = egui::FontId::new(font_id.size, egui::FontFamily::Name("BitterBold".into()));
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            job.append(
                "\n",
                0.0_f32,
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
                    job.append(&line.text[..range.start], 0.0_f32, normal_fmt.clone());
                }
                job.append(
                    &line.text[range.start..range.end],
                    0.0_f32,
                    egui::TextFormat {
                        font_id: bold_font_id.clone(),
                        color,
                        ..Default::default()
                    },
                );
                if range.end < line.text.len() {
                    job.append(&line.text[range.end..], 0.0_f32, normal_fmt);
                }
                continue;
            }
        }
        job.append(&line.text, 0.0_f32, normal_fmt);
    }
    job
}

enum WorkerEvent {
    Log(LogLine),
    Done,
}

struct AppIcons {
    ebook_converter: egui::TextureHandle,
    book: egui::TextureHandle,
    settings: egui::TextureHandle,
    about: egui::TextureHandle,
    add_files: egui::TextureHandle,
    clear: egui::TextureHandle,
    image_resizer: egui::TextureHandle,
    layout: egui::TextureHandle,
    folder: egui::TextureHandle,
    preview: egui::TextureHandle,
    compress: egui::TextureHandle,
    translate: egui::TextureHandle,
    sliders: egui::TextureHandle,
    sparkles: egui::TextureHandle,
}

fn load_icon_texture(ctx: &egui::Context, name: &str, png_bytes: &[u8]) -> egui::TextureHandle {
    let decoded = image::load_from_memory(png_bytes)
        .expect("bundled Lucide PNG icon must decode")
        .to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    ctx.load_texture(
        format!("lucide_{name}"),
        color_image,
        egui::TextureOptions::LINEAR,
    )
}

impl AppIcons {
    fn load(ctx: &egui::Context) -> Self {
        Self {
            ebook_converter: load_icon_texture(
                ctx,
                "ebook_converter",
                include_bytes!("../assets/icons/ebook_converter.png"),
            ),
            book: load_icon_texture(ctx, "book", include_bytes!("../assets/icons/book.png")),
            settings: load_icon_texture(
                ctx,
                "settings",
                include_bytes!("../assets/icons/settings.png"),
            ),
            about: load_icon_texture(ctx, "about", include_bytes!("../assets/icons/about.png")),
            add_files: load_icon_texture(
                ctx,
                "add_files",
                include_bytes!("../assets/icons/add_files.png"),
            ),
            clear: load_icon_texture(ctx, "clear", include_bytes!("../assets/icons/clear.png")),
            image_resizer: load_icon_texture(
                ctx,
                "image_resizer",
                include_bytes!("../assets/icons/image_resizer.png"),
            ),
            layout: load_icon_texture(ctx, "layout", include_bytes!("../assets/icons/layout.png")),
            folder: load_icon_texture(ctx, "folder", include_bytes!("../assets/icons/folder.png")),
            preview: load_icon_texture(
                ctx,
                "preview",
                include_bytes!("../assets/icons/preview.png"),
            ),
            compress: load_icon_texture(
                ctx,
                "compress",
                include_bytes!("../assets/icons/compress.png"),
            ),
            translate: load_icon_texture(
                ctx,
                "translate",
                include_bytes!("../assets/icons/translate.png"),
            ),
            sliders: load_icon_texture(
                ctx,
                "sliders",
                include_bytes!("../assets/icons/sliders.png"),
            ),
            sparkles: load_icon_texture(
                ctx,
                "sparkles",
                include_bytes!("../assets/icons/sparkles.png"),
            ),
        }
    }
}

fn icon_tint(ui: &egui::Ui) -> egui::Color32 {
    ui.visuals().text_color()
}

pub const ABOUT_HEART_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 38, 38);

pub fn made_with_layout_job(
    label: &str,
    font_id: egui::FontId,
    text_color: egui::Color32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let normal_fmt = egui::TextFormat {
        font_id: font_id.clone(),
        color: text_color,
        ..Default::default()
    };
    let heart_fmt = egui::TextFormat {
        font_id,
        color: ABOUT_HEART_COLOR,
        ..Default::default()
    };

    let (token, found_idx) = if let Some(idx) = label.find("\u{2764}\u{FE0F}") {
        ("\u{2764}\u{FE0F}", Some(idx))
    } else if let Some(idx) = label.find('\u{2764}') {
        ("\u{2764}", Some(idx))
    } else if let Some(idx) = label.find('♥') {
        ("♥", Some(idx))
    } else {
        ("", None)
    };

    if let Some(idx) = found_idx {
        let before = &label[..idx];
        let after = &label[idx + token.len()..];
        if !before.is_empty() {
            job.append(before, 0.0_f32, normal_fmt.clone());
        }
        job.append(token, 0.0_f32, heart_fmt);
        if !after.is_empty() {
            job.append(after, 0.0_f32, normal_fmt);
        }
    } else {
        job.append(label, 0.0_f32, normal_fmt);
    }

    job
}

fn icon_widget(
    tex: Option<&egui::TextureHandle>,
    size: f32,
    tint: egui::Color32,
) -> Option<egui::Image<'static>> {
    tex.map(|handle| {
        let sized = egui::load::SizedTexture::new(handle.id(), egui::vec2(size, size));
        egui::Image::from_texture(sized)
            .fit_to_exact_size(egui::vec2(size, size))
            .tint(tint)
    })
}

fn draw_icon(ui: &mut egui::Ui, tex: Option<&egui::TextureHandle>, size: f32) {
    if let Some(img) = icon_widget(tex, size, icon_tint(ui)) {
        ui.add(img);
    }
}

fn secondary_icon_button(
    tex: Option<&egui::TextureHandle>,
    label: &str,
    ui: &egui::Ui,
    enabled: bool,
) -> egui::Button<'static> {
    let is_dark = ui.visuals().dark_mode;
    let bg = if is_dark {
        egui::Color32::from_rgb(0, 0, 0)
    } else {
        egui::Color32::from_rgb(255, 255, 255)
    };
    let fg = if !enabled {
        if is_dark {
            egui::Color32::from_gray(100)
        } else {
            egui::Color32::from_gray(160)
        }
    } else if is_dark {
        egui::Color32::from_rgb(255, 255, 255)
    } else {
        egui::Color32::from_rgb(0, 0, 0)
    };
    let border = if !enabled {
        if is_dark {
            egui::Color32::from_gray(60)
        } else {
            egui::Color32::from_gray(200)
        }
    } else if is_dark {
        egui::Color32::from_rgb(255, 255, 255)
    } else {
        egui::Color32::from_rgb(0, 0, 0)
    };
    let text = egui::RichText::new(label).color(fg).size(12.0);
    let img = icon_widget(tex, 14.0, fg);
    egui::Button::opt_image_and_text(img, Some(text.into()))
        .fill(bg)
        .stroke(egui::Stroke::new(1.0_f32, border))
        .rounding(egui::Rounding::ZERO)
}

fn primary_icon_button(
    tex: Option<&egui::TextureHandle>,
    label: &str,
    ui: &egui::Ui,
    enabled: bool,
) -> egui::Button<'static> {
    let is_dark = ui.visuals().dark_mode;
    let (fill, fg) = if !enabled {
        (
            if is_dark {
                egui::Color32::from_gray(30)
            } else {
                egui::Color32::from_gray(230)
            },
            if is_dark {
                egui::Color32::from_gray(100)
            } else {
                egui::Color32::from_gray(150)
            },
        )
    } else if is_dark {
        (
            egui::Color32::from_rgb(255, 255, 255),
            egui::Color32::from_rgb(0, 0, 0),
        )
    } else {
        (
            egui::Color32::from_rgb(0, 0, 0),
            egui::Color32::from_rgb(255, 255, 255),
        )
    };
    let border = if is_dark {
        egui::Color32::from_rgb(255, 255, 255)
    } else {
        egui::Color32::from_rgb(0, 0, 0)
    };
    let text = egui::RichText::new(label)
        .color(fg)
        .family(egui::FontFamily::Name("BitterBold".into()))
        .size(12.0);
    let img = icon_widget(tex, 14.0, fg);
    egui::Button::opt_image_and_text(img, Some(text.into()))
        .fill(fill)
        .stroke(egui::Stroke::new(1.0_f32, border))
        .rounding(egui::Rounding::ZERO)
}

fn format_toggle_button(
    ui: &mut egui::Ui,
    current: &mut OutputFormat,
    target: OutputFormat,
    label: &str,
    tooltip: &str,
) {
    let is_selected = *current == target;
    let is_dark = ui.visuals().dark_mode;
    let (bg, fg, stroke) = if is_selected {
        if is_dark {
            (
                egui::Color32::WHITE,
                egui::Color32::BLACK,
                egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
            )
        } else {
            (
                egui::Color32::BLACK,
                egui::Color32::WHITE,
                egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
            )
        }
    } else if is_dark {
        (
            egui::Color32::BLACK,
            egui::Color32::WHITE,
            egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
        )
    } else {
        (
            egui::Color32::WHITE,
            egui::Color32::BLACK,
            egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
        )
    };
    let text = egui::RichText::new(label)
        .family(egui::FontFamily::Monospace)
        .color(fg)
        .size(12.0);
    let btn = egui::Button::new(text)
        .fill(bg)
        .stroke(stroke)
        .rounding(egui::Rounding::ZERO)
        .min_size(egui::vec2(50.0, 22.0));
    if ui.add(btn).on_hover_text(tooltip).clicked() {
        *current = target;
    }
}

fn eink_card_frame(ui: &egui::Ui) -> egui::Frame {
    let ink = ui.visuals().widgets.noninteractive.fg_stroke.color;
    let bg = ui.visuals().panel_fill;
    egui::Frame::none()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0_f32, ink))
        .inner_margin(egui::Margin::same(10.0))
}

pub fn load_app_icon_data(choice: types::AppIconChoice) -> std::sync::Arc<egui::IconData> {
    let decoded = image::load_from_memory(choice.png_bytes())
        .expect("bundled app icon PNG must decode")
        .to_rgba8();
    let (width, height) = decoded.dimensions();
    std::sync::Arc::new(egui::IconData {
        rgba: decoded.into_raw(),
        width,
        height,
    })
}

fn apply_app_icon(ctx: &egui::Context, choice: types::AppIconChoice) {
    let icon = load_app_icon_data(choice);
    ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(icon)));
}

pub fn eink_visuals(theme: types::AppTheme) -> egui::Visuals {
    let mut visuals = if theme.is_dark() {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    let (bg, ink, hover_bg, track_bg) = if theme.is_dark() {
        (
            egui::Color32::from_rgb(0, 0, 0),
            egui::Color32::from_rgb(255, 255, 255),
            egui::Color32::from_gray(38),
            egui::Color32::from_gray(72),
        )
    } else {
        (
            egui::Color32::from_rgb(255, 255, 255),
            egui::Color32::from_rgb(0, 0, 0),
            egui::Color32::from_gray(232),
            egui::Color32::from_gray(216),
        )
    };

    visuals.dark_mode = theme.is_dark();
    visuals.override_text_color = None;
    visuals.button_frame = true;
    visuals.panel_fill = bg;
    visuals.window_fill = bg;
    visuals.window_stroke = egui::Stroke::new(1.5_f32, ink);
    visuals.window_rounding = egui::Rounding::ZERO;
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;

    visuals.widgets.noninteractive.bg_fill = bg;
    visuals.widgets.noninteractive.weak_bg_fill = bg;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, ink);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, ink);
    visuals.widgets.noninteractive.rounding = egui::Rounding::ZERO;
    visuals.widgets.noninteractive.expansion = 0.0;

    visuals.widgets.inactive.bg_fill = track_bg;
    visuals.widgets.inactive.weak_bg_fill = bg;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, ink);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, ink);
    visuals.widgets.inactive.rounding = egui::Rounding::ZERO;
    visuals.widgets.inactive.expansion = 0.0;

    visuals.widgets.hovered.bg_fill = hover_bg;
    visuals.widgets.hovered.weak_bg_fill = hover_bg;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(2.0_f32, ink);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, ink);
    visuals.widgets.hovered.rounding = egui::Rounding::ZERO;
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = hover_bg;
    visuals.widgets.active.weak_bg_fill = hover_bg;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(2.0_f32, ink);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5_f32, ink);
    visuals.widgets.active.rounding = egui::Rounding::ZERO;
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.bg_fill = bg;
    visuals.widgets.open.weak_bg_fill = bg;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.5_f32, ink);
    visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, ink);
    visuals.widgets.open.rounding = egui::Rounding::ZERO;
    visuals.widgets.open.expansion = 0.0;

    visuals.selection.bg_fill = ink;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, bg);

    visuals.extreme_bg_color = bg;
    visuals.faint_bg_color = bg;
    visuals.code_bg_color = bg;

    visuals
}

pub struct App {
    pub files: Vec<PathBuf>,
    output: Option<PathBuf>,
    log: Vec<LogLine>,
    log_copied_at: Option<std::time::Instant>,
    rx: Option<Receiver<WorkerEvent>>,
    busy: bool,
    format: OutputFormat,
    quality: f32,
    lossless: bool,
    resize: bool,
    pub width: String,
    pub height: String,
    pub default_width: u32,
    pub default_height: u32,
    pub lang: i18n::Language,
    remove_fonts: bool,
    drop_layout: bool,
    repair: bool,
    clean: bool,
    categories: [bool; 5],
    duplicates: bool,
    unused: bool,
    grayscale: bool,
    show_about: bool,
    show_settings: bool,
    pub settings_width: String,
    pub settings_height: String,
    pub settings_lang: i18n::Language,
    pub settings_theme: types::AppTheme,
    pub settings_app_icon: types::AppIconChoice,
    pub settings_status: Option<(bool, String)>,
    pub theme: types::AppTheme,
    pub app_icon: types::AppIconChoice,
    icons: Option<AppIcons>,
    app_icon_textures: Option<[egui::TextureHandle; 3]>,
    #[cfg(target_os = "macos")]
    native_menu: Option<menu::NativeMenu>,
}

impl Default for App {
    fn default() -> Self {
        let prefs = types::load_saved_prefs();
        let lang = prefs.language.unwrap_or_else(i18n::detect_system_language);
        let theme = prefs.theme.unwrap_or_default();
        let app_icon = prefs.app_icon.unwrap_or_default();
        Self {
            files: vec![],
            output: None,
            log: vec![],
            log_copied_at: None,
            rx: None,
            busy: false,
            format: OutputFormat::Webp,
            quality: 80.,
            lossless: false,
            resize: true,
            width: prefs.default_width.to_string(),
            height: prefs.default_height.to_string(),
            default_width: prefs.default_width,
            default_height: prefs.default_height,
            lang,
            remove_fonts: true,
            drop_layout: false,
            repair: false,
            clean: false,
            categories: [true, true, true, true, true],
            duplicates: false,
            unused: false,
            grayscale: false,
            show_about: false,
            show_settings: false,
            settings_width: prefs.default_width.to_string(),
            settings_height: prefs.default_height.to_string(),
            settings_lang: lang,
            settings_theme: theme,
            settings_app_icon: app_icon,
            settings_status: None,
            theme,
            app_icon,
            icons: None,
            app_icon_textures: None,
            #[cfg(target_os = "macos")]
            native_menu: None,
        }
    }
}

fn paint_flag_icon(ui: &mut egui::Ui, lang: i18n::Language) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 12.0), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    let r = egui::Rounding::same(1.5);
    let band_h = |top: f32, bot: f32| {
        egui::Rect::from_min_max(
            egui::pos2(rect.left(), rect.top() + rect.height() * top),
            egui::pos2(rect.right(), rect.top() + rect.height() * bot),
        )
    };
    let band_v = |left: f32, right: f32| {
        egui::Rect::from_min_max(
            egui::pos2(rect.left() + rect.width() * left, rect.top()),
            egui::pos2(rect.left() + rect.width() * right, rect.bottom()),
        )
    };
    let white = egui::Color32::from_rgb(248, 250, 252);
    let black = egui::Color32::from_rgb(24, 24, 27);
    let red = egui::Color32::from_rgb(214, 40, 40);
    let blue = egui::Color32::from_rgb(29, 78, 216);
    let dark_blue = egui::Color32::from_rgb(17, 56, 130);
    let light_blue = egui::Color32::from_rgb(56, 146, 227);
    let yellow = egui::Color32::from_rgb(250, 204, 21);
    let green = egui::Color32::from_rgb(21, 128, 61);
    let orange = egui::Color32::from_rgb(234, 88, 12);
    let maroon = egui::Color32::from_rgb(140, 30, 60);

    match lang {
        i18n::Language::En => {
            p.rect_filled(rect, r, dark_blue);
            let s_w = egui::Stroke::new(2.2_f32, white);
            let s_r = egui::Stroke::new(1.1_f32, red);
            p.line_segment([rect.left_top(), rect.right_bottom()], s_w);
            p.line_segment([rect.left_bottom(), rect.right_top()], s_w);
            p.line_segment([rect.left_top(), rect.right_bottom()], s_r);
            p.line_segment([rect.left_bottom(), rect.right_top()], s_r);
            p.rect_filled(band_h(0.36, 0.64), 0.0, white);
            p.rect_filled(band_v(0.40, 0.60), 0.0, white);
            p.rect_filled(band_h(0.42, 0.58), 0.0, red);
            p.rect_filled(band_v(0.44, 0.56), 0.0, red);
        }
        i18n::Language::Es => {
            p.rect_filled(band_h(0.0, 0.25), 0.0, red);
            p.rect_filled(band_h(0.25, 0.75), 0.0, yellow);
            p.rect_filled(band_h(0.75, 1.0), 0.0, red);
        }
        i18n::Language::Fr => {
            p.rect_filled(band_v(0.0, 0.34), 0.0, blue);
            p.rect_filled(band_v(0.33, 0.67), 0.0, white);
            p.rect_filled(band_v(0.66, 1.0), 0.0, red);
        }
        i18n::Language::Pt => {
            p.rect_filled(band_v(0.0, 0.40), 0.0, green);
            p.rect_filled(band_v(0.40, 1.0), 0.0, red);
            p.circle_filled(
                egui::pos2(rect.left() + rect.width() * 0.40, rect.center().y),
                2.5,
                yellow,
            );
        }
        i18n::Language::De => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, black);
            p.rect_filled(band_h(0.33, 0.67), 0.0, red);
            p.rect_filled(band_h(0.66, 1.0), 0.0, yellow);
        }
        i18n::Language::Tr => {
            p.rect_filled(rect, r, red);
            let c = egui::pos2(rect.left() + rect.width() * 0.40, rect.center().y);
            p.circle_filled(c, 3.3, white);
            p.circle_filled(egui::pos2(c.x + 1.1, c.y), 2.5, red);
            p.circle_filled(
                egui::pos2(rect.left() + rect.width() * 0.68, rect.center().y),
                1.1,
                white,
            );
        }
        i18n::Language::Pl => {
            p.rect_filled(band_h(0.0, 0.50), 0.0, white);
            p.rect_filled(band_h(0.50, 1.0), 0.0, red);
        }
        i18n::Language::Cs => {
            p.rect_filled(band_h(0.0, 0.50), 0.0, white);
            p.rect_filled(band_h(0.50, 1.0), 0.0, red);
            p.add(egui::Shape::convex_polygon(
                vec![
                    rect.left_top(),
                    egui::pos2(rect.left() + rect.width() * 0.50, rect.center().y),
                    rect.left_bottom(),
                ],
                dark_blue,
                egui::Stroke::NONE,
            ));
        }
        i18n::Language::Sv => {
            p.rect_filled(rect, r, blue);
            p.rect_filled(band_h(0.40, 0.60), 0.0, yellow);
            p.rect_filled(band_v(0.28, 0.41), 0.0, yellow);
        }
        i18n::Language::Fi => {
            p.rect_filled(rect, r, white);
            p.rect_filled(band_h(0.38, 0.62), 0.0, blue);
            p.rect_filled(band_v(0.28, 0.43), 0.0, blue);
        }
        i18n::Language::Nb => {
            p.rect_filled(rect, r, red);
            p.rect_filled(band_h(0.35, 0.65), 0.0, white);
            p.rect_filled(band_v(0.26, 0.44), 0.0, white);
            p.rect_filled(band_h(0.42, 0.58), 0.0, dark_blue);
            p.rect_filled(band_v(0.30, 0.40), 0.0, dark_blue);
        }
        i18n::Language::Da => {
            p.rect_filled(rect, r, red);
            p.rect_filled(band_h(0.41, 0.59), 0.0, white);
            p.rect_filled(band_v(0.28, 0.40), 0.0, white);
        }
        i18n::Language::Sk => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, white);
            p.rect_filled(band_h(0.33, 0.67), 0.0, blue);
            p.rect_filled(band_h(0.66, 1.0), 0.0, red);
            p.rect_filled(
                egui::Rect::from_center_size(
                    egui::pos2(rect.left() + rect.width() * 0.30, rect.center().y),
                    egui::vec2(4.2, 5.2),
                ),
                1.0,
                red,
            );
        }
        i18n::Language::Sl => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, white);
            p.rect_filled(band_h(0.33, 0.67), 0.0, blue);
            p.rect_filled(band_h(0.66, 1.0), 0.0, red);
            p.rect_filled(
                egui::Rect::from_center_size(
                    egui::pos2(
                        rect.left() + rect.width() * 0.28,
                        rect.top() + rect.height() * 0.32,
                    ),
                    egui::vec2(3.4, 3.6),
                ),
                0.8,
                dark_blue,
            );
        }
        i18n::Language::Hr => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, red);
            p.rect_filled(band_h(0.33, 0.67), 0.0, white);
            p.rect_filled(band_h(0.66, 1.0), 0.0, blue);
            p.rect_filled(
                egui::Rect::from_center_size(rect.center(), egui::vec2(3.8, 4.4)),
                0.6,
                red,
            );
        }
        i18n::Language::It => {
            p.rect_filled(band_v(0.0, 0.34), 0.0, green);
            p.rect_filled(band_v(0.33, 0.67), 0.0, white);
            p.rect_filled(band_v(0.66, 1.0), 0.0, red);
        }
        i18n::Language::Nl => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, red);
            p.rect_filled(band_h(0.33, 0.67), 0.0, white);
            p.rect_filled(band_h(0.66, 1.0), 0.0, dark_blue);
        }
        i18n::Language::Hu => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, red);
            p.rect_filled(band_h(0.33, 0.67), 0.0, white);
            p.rect_filled(band_h(0.66, 1.0), 0.0, green);
        }
        i18n::Language::Ro => {
            p.rect_filled(band_v(0.0, 0.34), 0.0, dark_blue);
            p.rect_filled(band_v(0.33, 0.67), 0.0, yellow);
            p.rect_filled(band_v(0.66, 1.0), 0.0, red);
        }
        i18n::Language::Lt => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, yellow);
            p.rect_filled(band_h(0.33, 0.67), 0.0, green);
            p.rect_filled(band_h(0.66, 1.0), 0.0, red);
        }
        i18n::Language::Lv => {
            p.rect_filled(band_h(0.0, 0.40), 0.0, maroon);
            p.rect_filled(band_h(0.40, 0.60), 0.0, white);
            p.rect_filled(band_h(0.60, 1.0), 0.0, maroon);
        }
        i18n::Language::Et => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, blue);
            p.rect_filled(band_h(0.33, 0.67), 0.0, black);
            p.rect_filled(band_h(0.66, 1.0), 0.0, white);
        }
        i18n::Language::Is => {
            p.rect_filled(rect, r, blue);
            p.rect_filled(band_h(0.35, 0.65), 0.0, white);
            p.rect_filled(band_v(0.26, 0.44), 0.0, white);
            p.rect_filled(band_h(0.42, 0.58), 0.0, red);
            p.rect_filled(band_v(0.30, 0.40), 0.0, red);
        }
        i18n::Language::Ca => {
            p.rect_filled(rect, r, yellow);
            for i in [1, 3, 5, 7] {
                let t = i as f32 / 9.0;
                let b = (i + 1) as f32 / 9.0;
                p.rect_filled(band_h(t, b), 0.0, red);
            }
        }
        i18n::Language::Eu => {
            p.rect_filled(rect, r, red);
            let s_g = egui::Stroke::new(2.0_f32, green);
            p.line_segment([rect.left_top(), rect.right_bottom()], s_g);
            p.line_segment([rect.left_bottom(), rect.right_top()], s_g);
            p.rect_filled(band_h(0.40, 0.60), 0.0, white);
            p.rect_filled(band_v(0.42, 0.58), 0.0, white);
        }
        i18n::Language::Gl => {
            p.rect_filled(rect, r, white);
            p.line_segment(
                [rect.left_top(), rect.right_bottom()],
                egui::Stroke::new(2.6_f32, light_blue),
            );
        }
        i18n::Language::Cy => {
            p.rect_filled(band_h(0.0, 0.50), 0.0, white);
            p.rect_filled(band_h(0.50, 1.0), 0.0, green);
            p.rect_filled(
                egui::Rect::from_center_size(rect.center(), egui::vec2(7.0, 4.0)),
                1.0,
                red,
            );
        }
        i18n::Language::Ga => {
            p.rect_filled(band_v(0.0, 0.34), 0.0, green);
            p.rect_filled(band_v(0.33, 0.67), 0.0, white);
            p.rect_filled(band_v(0.66, 1.0), 0.0, orange);
        }
        i18n::Language::Mt => {
            p.rect_filled(band_v(0.0, 0.50), 0.0, white);
            p.rect_filled(band_v(0.50, 1.0), 0.0, red);
            p.rect_filled(
                egui::Rect::from_center_size(
                    egui::pos2(rect.left() + 3.2, rect.top() + 3.2),
                    egui::vec2(2.6, 2.6),
                ),
                0.4,
                egui::Color32::from_gray(170),
            );
        }
        i18n::Language::Sq => {
            p.rect_filled(rect, r, red);
            p.rect_filled(
                egui::Rect::from_center_size(rect.center(), egui::vec2(5.2, 5.4)),
                1.0,
                black,
            );
        }
        i18n::Language::Vi => {
            p.rect_filled(rect, r, red);
            p.circle_filled(rect.center(), 2.6, yellow);
        }
        i18n::Language::Id => {
            p.rect_filled(band_h(0.0, 0.50), 0.0, red);
            p.rect_filled(band_h(0.50, 1.0), 0.0, white);
        }
        i18n::Language::Ms => {
            p.rect_filled(rect, r, white);
            for i in [0, 2, 4, 6] {
                let t = i as f32 / 7.0;
                let b = (i + 1) as f32 / 7.0;
                p.rect_filled(band_h(t, b), 0.0, red);
            }
            p.rect_filled(
                egui::Rect::from_min_max(
                    rect.left_top(),
                    egui::pos2(rect.left() + rect.width() * 0.50, rect.center().y),
                ),
                0.0,
                dark_blue,
            );
            p.circle_filled(
                egui::pos2(
                    rect.left() + rect.width() * 0.24,
                    rect.top() + rect.height() * 0.26,
                ),
                1.7,
                yellow,
            );
        }
        i18n::Language::Fil => {
            p.rect_filled(band_h(0.0, 0.50), 0.0, blue);
            p.rect_filled(band_h(0.50, 1.0), 0.0, red);
            p.add(egui::Shape::convex_polygon(
                vec![
                    rect.left_top(),
                    egui::pos2(rect.left() + rect.width() * 0.48, rect.center().y),
                    rect.left_bottom(),
                ],
                white,
                egui::Stroke::NONE,
            ));
            p.circle_filled(
                egui::pos2(rect.left() + rect.width() * 0.17, rect.center().y),
                1.6,
                yellow,
            );
        }
        i18n::Language::Sw => {
            p.rect_filled(band_h(0.0, 0.30), 0.0, black);
            p.rect_filled(band_h(0.30, 0.70), 0.0, red);
            p.rect_filled(band_h(0.70, 1.0), 0.0, green);
            p.rect_filled(band_h(0.30, 0.35), 0.0, white);
            p.rect_filled(band_h(0.65, 0.70), 0.0, white);
        }
        i18n::Language::Uk => {
            p.rect_filled(band_h(0.0, 0.50), 0.0, blue);
            p.rect_filled(band_h(0.50, 1.0), 0.0, yellow);
        }
        i18n::Language::Bg => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, white);
            p.rect_filled(band_h(0.33, 0.67), 0.0, green);
            p.rect_filled(band_h(0.66, 1.0), 0.0, red);
        }
        i18n::Language::Sr => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, red);
            p.rect_filled(band_h(0.33, 0.67), 0.0, blue);
            p.rect_filled(band_h(0.66, 1.0), 0.0, white);
            p.rect_filled(
                egui::Rect::from_center_size(
                    egui::pos2(rect.left() + rect.width() * 0.33, rect.center().y),
                    egui::vec2(3.6, 4.6),
                ),
                0.7,
                yellow,
            );
        }
        i18n::Language::Ru => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, white);
            p.rect_filled(band_h(0.33, 0.67), 0.0, blue);
            p.rect_filled(band_h(0.66, 1.0), 0.0, red);
        }
        i18n::Language::Be => {
            p.rect_filled(band_h(0.0, 0.66), 0.0, red);
            p.rect_filled(band_h(0.66, 1.0), 0.0, green);
            p.rect_filled(band_v(0.0, 0.16), 0.0, white);
        }
        i18n::Language::Mk => {
            p.rect_filled(rect, r, red);
            let s_y = egui::Stroke::new(1.3_f32, yellow);
            p.line_segment([rect.left_top(), rect.right_bottom()], s_y);
            p.line_segment([rect.left_bottom(), rect.right_top()], s_y);
            p.rect_filled(band_h(0.42, 0.58), 0.0, yellow);
            p.rect_filled(band_v(0.44, 0.56), 0.0, yellow);
            p.circle_filled(rect.center(), 2.6, yellow);
        }
        i18n::Language::El => {
            p.rect_filled(rect, r, white);
            for i in [0, 2, 4, 6, 8] {
                let t = i as f32 / 9.0;
                let b = (i + 1) as f32 / 9.0;
                p.rect_filled(band_h(t, b), 0.0, blue);
            }
            p.rect_filled(
                egui::Rect::from_min_max(
                    rect.left_top(),
                    egui::pos2(
                        rect.left() + rect.width() * 0.44,
                        rect.top() + rect.height() * 0.56,
                    ),
                ),
                0.0,
                blue,
            );
            p.rect_filled(band_h(0.22, 0.34), 0.0, white);
            p.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(rect.left() + rect.width() * 0.17, rect.top()),
                    egui::pos2(
                        rect.left() + rect.width() * 0.27,
                        rect.top() + rect.height() * 0.56,
                    ),
                ),
                0.0,
                white,
            );
        }
        i18n::Language::Hy => {
            p.rect_filled(band_h(0.0, 0.34), 0.0, red);
            p.rect_filled(band_h(0.33, 0.67), 0.0, blue);
            p.rect_filled(band_h(0.66, 1.0), 0.0, orange);
        }
        i18n::Language::Ka => {
            p.rect_filled(rect, r, white);
            p.rect_filled(band_h(0.39, 0.61), 0.0, red);
            p.rect_filled(band_v(0.42, 0.58), 0.0, red);
            for (fx, fy) in [(0.20, 0.20), (0.80, 0.20), (0.20, 0.80), (0.80, 0.80)] {
                p.circle_filled(
                    egui::pos2(
                        rect.left() + rect.width() * fx,
                        rect.top() + rect.height() * fy,
                    ),
                    1.1,
                    red,
                );
            }
        }
    }
    p.rect_stroke(
        rect,
        r,
        egui::Stroke::new(0.6_f32, egui::Color32::from_gray(135)),
    );
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "eink_bitter_regular".into(),
            egui::FontData::from_static(include_bytes!("../assets/BitterPro-Regular.ttf")),
        );
        fonts.font_data.insert(
            "eink_bitter_bold".into(),
            egui::FontData::from_static(include_bytes!("../assets/BitterPro-Bold.ttf")),
        );
        fonts.font_data.insert(
            "unicode".into(),
            egui::FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf")),
        );

        let prop = fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default();
        prop.clear();
        prop.push("eink_bitter_regular".into());
        prop.push("unicode".into());

        let bold_fam = fonts
            .families
            .entry(egui::FontFamily::Name("BitterBold".into()))
            .or_default();
        bold_fam.clear();
        bold_fam.push("eink_bitter_bold".into());
        bold_fam.push("unicode".into());

        let mono = fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default();
        mono.insert(0, "unicode".into());

        cc.egui_ctx.set_fonts(fonts);
        cc.egui_ctx.style_mut(|style| {
            style.text_styles.insert(
                egui::TextStyle::Heading,
                egui::FontId::new(16.0, egui::FontFamily::Name("BitterBold".into())),
            );
            style.text_styles.insert(
                egui::TextStyle::Body,
                egui::FontId::new(13.0, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Button,
                egui::FontId::new(12.0, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Small,
                egui::FontId::new(11.0, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Monospace,
                egui::FontId::new(12.0, egui::FontFamily::Monospace),
            );
            style.spacing.scroll.floating = false;
            style.spacing.scroll.bar_width = 10.0;
        });

        let app_icon_textures = Some([
            load_icon_texture(
                &cc.egui_ctx,
                "app_icon_lineart",
                types::AppIconChoice::LineArtSquircle.png_bytes(),
            ),
            load_icon_texture(
                &cc.egui_ctx,
                "app_icon_woodcut",
                types::AppIconChoice::WoodcutHalftone.png_bytes(),
            ),
            load_icon_texture(
                &cc.egui_ctx,
                "app_icon_minimal",
                types::AppIconChoice::MinimalSilhouette.png_bytes(),
            ),
        ]);

        let mut app = Self {
            icons: Some(AppIcons::load(&cc.egui_ctx)),
            app_icon_textures,
            ..Self::default()
        };
        cc.egui_ctx.set_visuals(eink_visuals(app.theme));
        apply_app_icon(&cc.egui_ctx, app.app_icon);
        #[cfg(target_os = "macos")]
        {
            app.native_menu = menu::setup_macos_menu(&cc.egui_ctx, app.lang.tr());
        }
        app
    }

    fn app_icon_texture(&self, choice: types::AppIconChoice) -> Option<&egui::TextureHandle> {
        let texs = self.app_icon_textures.as_ref()?;
        let idx = match choice {
            types::AppIconChoice::LineArtSquircle => 0,
            types::AppIconChoice::WoodcutHalftone => 1,
            types::AppIconChoice::MinimalSilhouette => 2,
        };
        Some(&texs[idx])
    }

    pub fn add(&mut self, paths: Vec<PathBuf>) {
        for p in paths {
            if p.is_dir() {
                // Non-recursive by design: a dropped folder adds its immediate EPUB files.
                if let Ok(items) = std::fs::read_dir(&p) {
                    let mut files: Vec<_> = items
                        .filter_map(|e| e.ok().map(|e| e.path()))
                        .filter(|p| {
                            p.is_file()
                                && p.extension()
                                    .is_some_and(|e| e.eq_ignore_ascii_case("epub"))
                        })
                        .collect();
                    files.sort();
                    for f in files {
                        if !self.files.contains(&f) {
                            self.files.push(f);
                        }
                    }
                }
            } else if p.is_file()
                && p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("epub"))
                && !self.files.contains(&p)
            {
                self.files.push(p);
            }
        }
    }

    fn start_preview(&mut self, settings: Settings) {
        self.busy = true;
        self.log.clear();
        self.log_copied_at = None;
        let files = self.files.clone();
        let tr = self.lang.tr();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let total = files.len();
        thread::spawn(move || {
            let mut success_count = 0;
            let mut total_orig_bytes = 0u64;
            let mut total_new_bytes = 0u64;
            for p in files {
                let result = (|| -> Result<(u64, u64, Stats)> {
                    let tmp = tempfile::tempdir()?;
                    let (out, stats) = pipeline::process(&p, settings, tmp.path())?;
                    Ok((p.metadata()?.len(), out.metadata()?.len(), stats))
                })();
                match result {
                    Ok((a, b, s)) => {
                        success_count += 1;
                        total_orig_bytes += a;
                        total_new_bytes += b;
                        for line in format_compact_log_lines(
                            &p,
                            Some(a),
                            Some(b),
                            &s,
                            settings.format,
                            tr,
                        ) {
                            let _ = tx.send(WorkerEvent::Log(line));
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Log(LogLine {
                            kind: LogKind::Error,
                            text: format!("✗ {} {}: {e:#}", tr.log_preview_failed, display_file_name(&p)),
                            bold_range: None,
                        }));
                    }
                }
            }
            if total > 0 {
                let summary_line = format_summary_log_line(
                    success_count,
                    total,
                    total_orig_bytes,
                    total_new_bytes,
                );
                let _ = tx.send(WorkerEvent::Log(summary_line));
            }
            let _ = tx.send(WorkerEvent::Done);
        });
    }

    fn start_convert(&mut self, settings: Settings, dir: PathBuf) {
        self.busy = true;
        self.log.clear();
        self.log_copied_at = None;
        let files = self.files.clone();
        let tr = self.lang.tr();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let total = files.len();
        thread::spawn(move || {
            let mut success_count = 0;
            let mut total_orig_bytes = 0u64;
            let mut total_new_bytes = 0u64;
            for p in files {
                let orig_bytes = p.metadata().ok().map(|m| m.len());
                match pipeline::process(&p, settings, &dir) {
                    Ok((out, s)) => {
                        let new_bytes = out.metadata().ok().map(|m| m.len());
                        if let (Some(a), Some(b)) = (orig_bytes, new_bytes) {
                            total_orig_bytes += a;
                            total_new_bytes += b;
                        }
                        success_count += 1;
                        for line in format_compact_log_lines(
                            &out,
                            orig_bytes,
                            new_bytes,
                            &s,
                            settings.format,
                            tr,
                        ) {
                            let _ = tx.send(WorkerEvent::Log(line));
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Log(LogLine {
                            kind: LogKind::Error,
                            text: format!("✗ {} {}: {e:#}", tr.log_failed, display_file_name(&p)),
                            bold_range: None,
                        }));
                    }
                }
            }
            if total > 0 {
                let summary_line = format_summary_log_line(
                    success_count,
                    total,
                    total_orig_bytes,
                    total_new_bytes,
                );
                let _ = tx.send(WorkerEvent::Log(summary_line));
            }
            let _ = tx.send(WorkerEvent::Done);
        });
    }

    pub fn open_settings(&mut self) {
        self.settings_width = self.default_width.to_string();
        self.settings_height = self.default_height.to_string();
        self.settings_lang = self.lang;
        self.settings_theme = self.theme;
        self.settings_app_icon = self.app_icon;
        self.settings_status = None;
        self.show_settings = true;
    }

    pub fn apply_and_save_settings(
        &mut self,
        path_override: Option<&std::path::Path>,
        lang_override: Option<i18n::Language>,
        theme_override: Option<types::AppTheme>,
        app_icon_override: Option<types::AppIconChoice>,
    ) {
        let active_tr = self.settings_lang.tr();
        let target_theme = theme_override.unwrap_or(self.settings_theme);
        let target_icon = app_icon_override.unwrap_or(self.settings_app_icon);
        let res = match path_override {
            Some(path) => types::save_prefs_to(
                path,
                &self.settings_width,
                &self.settings_height,
                lang_override,
                Some(target_theme),
                Some(target_icon),
                active_tr,
            ),
            None => types::save_prefs(
                &self.settings_width,
                &self.settings_height,
                lang_override,
                Some(target_theme),
                Some(target_icon),
                active_tr,
            ),
        };
        match res {
            Ok(prefs) => {
                self.default_width = prefs.default_width;
                self.default_height = prefs.default_height;
                self.width = prefs.default_width.to_string();
                self.height = prefs.default_height.to_string();
                let resolved_lang = prefs.language.unwrap_or_else(i18n::detect_system_language);
                self.lang = resolved_lang;
                self.settings_lang = resolved_lang;
                let resolved_theme = prefs.theme.unwrap_or_default();
                self.theme = resolved_theme;
                self.settings_theme = resolved_theme;
                let resolved_icon = prefs.app_icon.unwrap_or_default();
                self.app_icon = resolved_icon;
                self.settings_app_icon = resolved_icon;
                let tr = resolved_lang.tr();
                self.settings_status = Some((
                    true,
                    format!(
                        "{}: {} × {} {}, {}, {}, {}",
                        tr.msg_saved_defaults,
                        prefs.default_width,
                        prefs.default_height,
                        tr.unit_px,
                        resolved_lang.native_name(),
                        resolved_theme.label(resolved_lang),
                        resolved_icon.label(resolved_lang),
                    ),
                ));
            }
            Err(err) => {
                self.settings_status = Some((false, err));
            }
        }
    }

    fn render_about_window(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        let tr = self.lang.tr();
        let mut open = self.show_about;
        let mut close_clicked = false;
        egui::Window::new(tr.about_title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(310.0);
                ui.horizontal(|ui| {
                    if let Some(handle) = self.app_icon_texture(self.app_icon) {
                        let sized =
                            egui::load::SizedTexture::new(handle.id(), egui::vec2(32.0, 32.0));
                        ui.add(
                            egui::Image::from_texture(sized)
                                .fit_to_exact_size(egui::vec2(32.0, 32.0)),
                        );
                    } else {
                        draw_icon(ui, self.icons.as_ref().map(|i| &i.ebook_converter), 22.0);
                    }
                    ui.heading("Nuflow - EPUB Optimizer");
                });
                let version_line = format!("{} {}", tr.label_version, env!("CARGO_PKG_VERSION"));
                ui.label(version_line);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(tr.label_website);
                    ui.hyperlink_to("RustedNewfie.github.io", "https://RustedNewfie.github.io");
                });
                ui.horizontal(|ui| {
                    ui.label(tr.label_email);
                    ui.hyperlink_to("RustedNewfie@iCloud.com", "mailto:RustedNewfie@iCloud.com");
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.small("Icons:");
                    ui.hyperlink_to(
                        "Lucide Icons (ISC)",
                        "https://lucide.dev",
                    );
                });
                ui.add_space(4.0);
                let body_font = ui
                    .style()
                    .text_styles
                    .get(&egui::TextStyle::Body)
                    .cloned()
                    .unwrap_or_else(|| egui::FontId::new(13.0, egui::FontFamily::Proportional));
                ui.label(made_with_layout_job(
                    tr.label_made_with,
                    body_font,
                    ui.visuals().text_color(),
                ));
                ui.add_space(8.0);
                if ui.button(tr.btn_close).clicked() {
                    close_clicked = true;
                }
            });
        self.show_about = open && !close_clicked;
    }

    fn refresh_native_menu(&mut self, #[allow(unused_variables)] ctx: &egui::Context) {
        #[cfg(target_os = "macos")]
        {
            self.native_menu = menu::setup_macos_menu(ctx, self.lang.tr());
        }
    }

    fn render_settings_window(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }
        let tr = self.lang.tr();
        let mut open = self.show_settings;
        let mut close_clicked = false;
        let mut refresh_menu = false;

        egui::Window::new(tr.settings_title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(480.0);
                ui.horizontal(|ui| {
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.image_resizer), 17.0);
                    ui.heading(tr.settings_dims_heading);
                });
                ui.label(tr.settings_dims_desc);
                ui.small(tr.dim_range_info);
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label(tr.label_default_width)
                        .on_hover_text(tr.tooltip_dimensions);
                    let w_resp = ui
                        .add(
                            egui::TextEdit::singleline(&mut self.settings_width).desired_width(65.),
                        )
                        .on_hover_text(tr.tooltip_dimensions);
                    ui.label(tr.label_default_height)
                        .on_hover_text(tr.tooltip_dimensions);
                    let h_resp = ui
                        .add(
                            egui::TextEdit::singleline(&mut self.settings_height)
                                .desired_width(65.),
                        )
                        .on_hover_text(tr.tooltip_dimensions);
                    ui.label(tr.unit_px);
                    if w_resp.changed() || h_resp.changed() {
                        self.settings_status = None;
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.horizontal(|ui| {
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.translate), 17.0);
                    ui.heading(tr.settings_lang_heading);
                });
                ui.label(tr.settings_lang_desc);
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(tr.label_app_language)
                        .on_hover_text(tr.tooltip_app_language);
                    paint_flag_icon(ui, self.settings_lang);
                    egui::ComboBox::from_id_salt("app_language_combo")
                        .width(210.0)
                        .height(260.0)
                        .selected_text(self.settings_lang.native_name())
                        .show_ui(ui, |ui| {
                            for candidate in i18n::Language::ALL {
                                let selected = self.settings_lang == candidate;
                                let clicked = ui
                                    .horizontal(|ui| {
                                        paint_flag_icon(ui, candidate);
                                        ui.selectable_label(selected, candidate.native_name())
                                            .clicked()
                                    })
                                    .inner;
                                if clicked && self.settings_lang != candidate {
                                    self.settings_lang = candidate;
                                    self.lang = candidate;
                                    self.settings_status = None;
                                    refresh_menu = true;
                                }
                            }
                        })
                        .response
                        .on_hover_text(tr.tooltip_app_language);
                });

                ui.add_space(8.0);
                ui.separator();
                ui.horizontal(|ui| {
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.layout), 17.0);
                    ui.heading(match self.settings_lang {
                        i18n::Language::Pl => "Motyw i wygląd",
                        i18n::Language::De => "Design & Erscheinungsbild",
                        i18n::Language::Fr => "Thème et apparence",
                        i18n::Language::Es => "Tema y apariencia",
                        _ => "Appearance & Theme",
                    });
                });
                ui.label(match self.settings_lang {
                    i18n::Language::Pl => "Wybierz tryb wyświetlania o wysokim kontraście E-Ink.",
                    i18n::Language::De => "Wählen Sie den kontrastreichen E-Ink-Anzeigemodus.",
                    i18n::Language::Fr => "Choisissez le mode d'affichage E-Ink à fort contraste.",
                    i18n::Language::Es => "Elija el modo E-Ink de alto contraste.",
                    _ => "Choose your high-contrast E-Ink display mode.",
                });
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    for candidate in types::AppTheme::ALL {
                        let selected = self.settings_theme == candidate;
                        if ui
                            .selectable_label(selected, candidate.label(self.settings_lang))
                            .clicked()
                            && self.settings_theme != candidate
                        {
                            self.settings_theme = candidate;
                            self.theme = candidate;
                            ctx.set_visuals(eink_visuals(candidate));
                            self.settings_status = None;
                        }
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.horizontal(|ui| {
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.book), 17.0);
                    ui.heading(match self.settings_lang {
                        i18n::Language::Pl => "Ikona aplikacji",
                        i18n::Language::De => "App-Symbol",
                        i18n::Language::Fr => "Icône de l'application",
                        i18n::Language::Es => "Icono de la aplicación",
                        _ => "App Icon Style",
                    });
                });
                ui.label(match self.settings_lang {
                    i18n::Language::Pl => {
                        "Wybierz styl ikony nowofundlanda kompresującego książki \
                         (domyślnie: Opcja 1)."
                    }
                    i18n::Language::De => {
                        "Wählen Sie das App-Symbol (Standard: Option 1 Linienkunst)."
                    }
                    i18n::Language::Fr => {
                        "Choisissez le style d'icône (par défaut : Option 1 trait)."
                    }
                    i18n::Language::Es => {
                        "Elija el estilo del icono (predeterminado: Opción 1 línea)."
                    }
                    _ => "Choose your Newfoundland dog app icon style (default: Option 1).",
                });
                ui.add_space(4.0);

                ui.columns(3, |cols| {
                    for (idx, candidate) in types::AppIconChoice::ALL.into_iter().enumerate() {
                        let ui = &mut cols[idx];
                        let selected = self.settings_app_icon == candidate;
                        let ink = ui.visuals().widgets.noninteractive.fg_stroke.color;
                        let bg = ui.visuals().panel_fill;
                        let stroke_w = if selected { 2.0_f32 } else { 1.0_f32 };
                        egui::Frame::none()
                            .fill(bg)
                            .stroke(egui::Stroke::new(stroke_w, ink))
                            .inner_margin(egui::Margin::same(6.0))
                            .show(ui, |ui| {
                                ui.set_min_height(96.0);
                                ui.vertical_centered(|ui| {
                                    if let Some(handle) = self.app_icon_texture(candidate) {
                                        let sized = egui::load::SizedTexture::new(
                                            handle.id(),
                                            egui::vec2(52.0, 52.0),
                                        );
                                        let img = egui::Image::from_texture(sized)
                                            .fit_to_exact_size(egui::vec2(52.0, 52.0));
                                        if ui
                                            .add(egui::ImageButton::new(img).frame(false))
                                            .clicked()
                                            && self.settings_app_icon != candidate
                                        {
                                            self.settings_app_icon = candidate;
                                            self.app_icon = candidate;
                                            apply_app_icon(ctx, candidate);
                                            self.settings_status = None;
                                        }
                                    }
                                    ui.add_space(4.0);
                                    if ui
                                        .selectable_label(
                                            selected,
                                            candidate.label(self.settings_lang),
                                        )
                                        .clicked()
                                        && self.settings_app_icon != candidate
                                    {
                                        self.settings_app_icon = candidate;
                                        self.app_icon = candidate;
                                        apply_app_icon(ctx, candidate);
                                        self.settings_status = None;
                                    }
                                });
                            });
                    }
                });

                ui.add_space(6.0);
                let live_check = types::validate_dimensions_localized(
                    &self.settings_width,
                    &self.settings_height,
                    self.lang.tr(),
                );
                if let Err(err) = &live_check {
                    ui.colored_label(egui::Color32::from_rgb(220, 38, 38), err);
                } else if let Some((ok, msg)) = &self.settings_status {
                    let color = if *ok {
                        if self.theme.is_dark() {
                            egui::Color32::from_rgb(74, 222, 128)
                        } else {
                            egui::Color32::from_rgb(22, 163, 74)
                        }
                    } else if self.theme.is_dark() {
                        egui::Color32::from_rgb(248, 113, 113)
                    } else {
                        egui::Color32::from_rgb(220, 38, 38)
                    };
                    ui.colored_label(color, msg);
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(primary_icon_button(
                            None,
                            self.lang.tr().btn_save_default,
                            ui,
                            true,
                        ))
                        .on_hover_text(self.lang.tr().tooltip_save_default)
                        .clicked()
                    {
                        self.apply_and_save_settings(
                            None,
                            Some(self.settings_lang),
                            Some(self.settings_theme),
                            Some(self.settings_app_icon),
                        );
                        ctx.set_visuals(eink_visuals(self.theme));
                        apply_app_icon(ctx, self.app_icon);
                        refresh_menu = true;
                    }
                    if ui
                        .button(self.lang.tr().btn_reset_defaults)
                        .on_hover_text(self.lang.tr().tooltip_reset_defaults)
                        .clicked()
                    {
                        self.settings_width = types::DEFAULT_MAX_WIDTH.to_string();
                        self.settings_height = types::DEFAULT_MAX_HEIGHT.to_string();
                        self.settings_theme = types::AppTheme::Light;
                        self.theme = types::AppTheme::Light;
                        let default_icon = types::AppIconChoice::default();
                        self.settings_app_icon = default_icon;
                        self.app_icon = default_icon;
                        ctx.set_visuals(eink_visuals(types::AppTheme::Light));
                        apply_app_icon(ctx, default_icon);
                        self.apply_and_save_settings(
                            None,
                            None,
                            Some(types::AppTheme::Light),
                            Some(default_icon),
                        );
                        refresh_menu = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(self.lang.tr().btn_close).clicked() {
                            close_clicked = true;
                        }
                    });
                });
            });

        if refresh_menu {
            self.refresh_native_menu(ctx);
        }

        self.show_settings = open && !close_clicked;
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        #[cfg(target_os = "macos")]
        if let Some(menu) = &self.native_menu {
            for action in menu.poll_actions() {
                match action {
                    menu::MenuAction::About => self.show_about = true,
                    menu::MenuAction::Settings => self.open_settings(),
                }
            }
        }

        let dropped = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !self.busy {
            self.add(dropped);
        }

        if let Some(rx) = &self.rx {
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    WorkerEvent::Log(line) => self.log.push(line),
                    WorkerEvent::Done => self.busy = false,
                }
            }
        }

        let tr = self.lang.tr();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(handle) = self.app_icon_texture(self.app_icon) {
                    let ink = ui.visuals().widgets.noninteractive.fg_stroke.color;
                    egui::Frame::none()
                        .stroke(egui::Stroke::new(1.0_f32, ink))
                        .show(ui, |ui| {
                            let sized =
                                egui::load::SizedTexture::new(handle.id(), egui::vec2(24.0, 24.0));
                            ui.add(
                                egui::Image::from_texture(sized)
                                    .fit_to_exact_size(egui::vec2(24.0, 24.0)),
                            );
                        });
                } else {
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.ebook_converter), 22.0);
                }
                let app_title = format!("Nuflow - EPUB Optimizer v{}", env!("CARGO_PKG_VERSION"));
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(app_title)
                            .family(egui::FontFamily::Name("BitterBold".into()))
                            .size(16.0),
                    ),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(secondary_icon_button(
                            self.icons.as_ref().map(|i| &i.about),
                            tr.btn_about,
                            ui,
                            true,
                        ))
                        .on_hover_text(tr.tooltip_about)
                        .clicked()
                    {
                        self.show_about = true;
                    }
                    if ui
                        .add(secondary_icon_button(
                            self.icons.as_ref().map(|i| &i.settings),
                            tr.btn_settings,
                            ui,
                            true,
                        ))
                        .on_hover_text(tr.tooltip_settings)
                        .clicked()
                    {
                        self.open_settings();
                    }
                });
            });
            ui.add_space(4.0);

            let is_dragging_files = ctx.input(|i| !i.raw.hovered_files.is_empty());
            let queue_ink = ui.visuals().widgets.noninteractive.fg_stroke.color;
            let queue_bg = if is_dragging_files {
                ui.visuals().widgets.hovered.bg_fill
            } else {
                ui.visuals().panel_fill
            };
            let queue_stroke = if is_dragging_files { 2.0_f32 } else { 1.0_f32 };
            let mut remove_idx = None;
            egui::Frame::none()
                .fill(queue_bg)
                .stroke(egui::Stroke::new(queue_stroke, queue_ink))
                .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    ui.horizontal(|ui| {
                        draw_icon(ui, self.icons.as_ref().map(|i| &i.book), 15.0);
                        ui.label(tr.subtitle);
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                !self.busy,
                                primary_icon_button(
                                    self.icons.as_ref().map(|i| &i.add_files),
                                    tr.btn_add_files,
                                    ui,
                                    !self.busy,
                                ),
                            )
                            .on_hover_text(tr.tooltip_add_files)
                            .on_disabled_hover_text(tr.tooltip_add_files)
                            .clicked()
                        {
                            if let Some(v) = rfd::FileDialog::new()
                                .add_filter("EPUB", &["epub"])
                                .pick_files()
                            {
                                self.add(v);
                            }
                        }
                        let clear_enabled = !self.busy && !self.files.is_empty();
                        if ui
                            .add_enabled(
                                clear_enabled,
                                secondary_icon_button(
                                    self.icons.as_ref().map(|i| &i.clear),
                                    tr.btn_clear_all,
                                    ui,
                                    clear_enabled,
                                ),
                            )
                            .on_hover_text(tr.tooltip_clear_all)
                            .on_disabled_hover_text(tr.tooltip_clear_all)
                            .clicked()
                        {
                            self.files.clear();
                            self.log.clear();
                            self.log_copied_at = None;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "{} {}",
                                        self.files.len(),
                                        tr.queued_suffix
                                    ))
                                    .family(egui::FontFamily::Name("BitterBold".into()))
                                    .size(12.0),
                                ),
                            );
                        });
                    });

                    if !self.files.is_empty() {
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(4.0);
                        let bar_vis = if self.files.len() > 4 {
                            egui::scroll_area::ScrollBarVisibility::AlwaysVisible
                        } else {
                            egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded
                        };
                        egui::ScrollArea::vertical()
                            .id_salt("epub_queue_scroll")
                            .max_height(108.0)
                            .auto_shrink([false, true])
                            .scroll_bar_visibility(bar_vis)
                            .show(ui, |ui| {
                                for (idx, p) in self.files.iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.set_width(ui.available_width());
                                        draw_icon(ui, self.icons.as_ref().map(|i| &i.book), 14.0);
                                        let name = p
                                            .file_name()
                                            .map(|s| s.to_string_lossy().into_owned())
                                            .unwrap_or_else(|| "book.epub".into());
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let btn = egui::Button::new(
                                                    egui::RichText::new("×")
                                                        .family(egui::FontFamily::Monospace)
                                                        .size(12.0)
                                                        .strong(),
                                                )
                                                .fill(queue_bg)
                                                .stroke(egui::Stroke::new(1.0_f32, queue_ink))
                                                .rounding(egui::Rounding::ZERO)
                                                .min_size(egui::vec2(20.0, 20.0));
                                                if ui
                                                    .add_enabled(!self.busy, btn)
                                                    .on_hover_text(tr.tooltip_remove_queue)
                                                    .clicked()
                                                {
                                                    remove_idx = Some(idx);
                                                }
                                                ui.with_layout(
                                                    egui::Layout::left_to_right(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        ui.add(
                                                            egui::Label::new(
                                                                egui::RichText::new(format!(
                                                                    "{}. {}",
                                                                    idx + 1,
                                                                    name
                                                                ))
                                                                .family(egui::FontFamily::Monospace)
                                                                .size(12.0),
                                                            )
                                                            .truncate(),
                                                        )
                                                        .on_hover_text(p.display().to_string());
                                                    },
                                                );
                                            },
                                        );
                                    });
                                }
                            });
                    }
                });
            if let Some(idx) = remove_idx {
                self.files.remove(idx);
            }

            ui.add_space(6.0);
            let dim_result = types::validate_dimensions_localized(&self.width, &self.height, tr);
            let limits = if self.resize {
                dim_result.as_ref().ok().copied()
            } else {
                None
            };
            let ready = !self.busy && !self.files.is_empty() && (!self.resize || limits.is_some());
            let convert_ready = ready && self.output.is_some();

            let settings = Settings {
                format: self.format,
                lossless: self.lossless,
                quality: self.quality,
                limits,
                remove_fonts: self.remove_fonts,
                drop_layout: self.drop_layout,
                repair: self.repair,
                clean: self.clean,
                categories: self.categories,
                duplicates: self.duplicates,
                unused: self.unused,
                grayscale: self.grayscale,
            };

            ui.add_enabled_ui(!self.busy, |ui| {
                ui.columns(2, |cols| {
                    let left_ui = &mut cols[0];
                    eink_card_frame(left_ui).show(left_ui, |ui| {
                        ui.set_min_height(340.0);
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

                        // Header: Sliders icon + STANDARD OPTIMIZATIONS
                        ui.horizontal(|ui| {
                            draw_icon(ui, self.icons.as_ref().map(|i| &i.sliders), 15.0);
                            let title = if self.lang == i18n::Language::Pl {
                                "OPTYMALIZACJE STANDARDOWE"
                            } else {
                                "STANDARD OPTIMIZATIONS"
                            };
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(title)
                                        .family(egui::FontFamily::Name("BitterBold".into()))
                                        .size(13.0),
                                ),
                            );
                        });
                        ui.add_space(6.0);

                        // Format row
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(tr.label_output_format).size(12.0));
                            format_toggle_button(
                                ui,
                                &mut self.format,
                                OutputFormat::Webp,
                                "WebP",
                                tr.tooltip_format_webp,
                            );
                            format_toggle_button(
                                ui,
                                &mut self.format,
                                OutputFormat::Jpeg,
                                "JPEG",
                                tr.tooltip_format_jpeg,
                            );
                            format_toggle_button(
                                ui,
                                &mut self.format,
                                OutputFormat::Png,
                                "PNG",
                                tr.tooltip_format_png,
                            );
                        });

                        // Max size & Quality line
                        let quality_enabled = match self.format {
                            OutputFormat::Webp => !self.lossless,
                            OutputFormat::Jpeg => true,
                            OutputFormat::Png => false,
                        };
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Max size:")
                                    .family(egui::FontFamily::Monospace)
                                    .size(12.0),
                            )
                            .on_hover_text(tr.tooltip_dimensions);
                            ui.add_enabled(
                                self.resize,
                                egui::TextEdit::singleline(&mut self.width)
                                    .desired_width(46.0)
                                    .font(egui::TextStyle::Monospace),
                            )
                            .on_hover_text(tr.tooltip_dimensions)
                            .on_disabled_hover_text(tr.tooltip_dimensions);
                            ui.label(
                                egui::RichText::new("×")
                                    .family(egui::FontFamily::Monospace)
                                    .size(12.0),
                            );
                            ui.add_enabled(
                                self.resize,
                                egui::TextEdit::singleline(&mut self.height)
                                    .desired_width(46.0)
                                    .font(egui::TextStyle::Monospace),
                            )
                            .on_hover_text(tr.tooltip_dimensions)
                            .on_disabled_hover_text(tr.tooltip_dimensions);
                            ui.label(
                                egui::RichText::new("px · Quality:")
                                    .family(egui::FontFamily::Monospace)
                                    .size(12.0),
                            )
                            .on_hover_text(tr.tooltip_quality);
                            ui.add_enabled(
                                quality_enabled,
                                egui::Slider::new(&mut self.quality, 1.0..=100.0)
                                    .show_value(true)
                                    .step_by(1.0)
                                    .max_decimals(0),
                            )
                            .on_hover_text(tr.tooltip_quality)
                            .on_disabled_hover_text(tr.tooltip_quality);
                        });

                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(
                                    self.resize,
                                    egui::Button::new(
                                        egui::RichText::new(tr.btn_use_default).size(10.0),
                                    )
                                    .small(),
                                )
                                .on_hover_text(tr.tooltip_use_default)
                                .on_disabled_hover_text(tr.tooltip_use_default)
                                .clicked()
                            {
                                self.width = self.default_width.to_string();
                                self.height = self.default_height.to_string();
                            }
                            if self.format == OutputFormat::Webp {
                                ui.add_space(8.0);
                                ui.checkbox(&mut self.lossless, tr.chk_lossless_webp)
                                    .on_hover_text(tr.tooltip_lossless_webp);
                            }
                        });

                        if let (true, Err(err)) = (self.resize, &dim_result) {
                            ui.colored_label(egui::Color32::from_rgb(220, 38, 38), err);
                        }

                        ui.add_space(6.0);
                        ui.checkbox(&mut self.duplicates, tr.chk_duplicates)
                            .on_hover_text(tr.tooltip_duplicates);
                        ui.checkbox(&mut self.unused, tr.chk_unused)
                            .on_hover_text(tr.tooltip_unused);
                        ui.checkbox(&mut self.grayscale, tr.chk_grayscale)
                            .on_hover_text(tr.tooltip_grayscale);

                        ui.add_space(4.0);
                        ui.checkbox(&mut self.remove_fonts, tr.chk_remove_fonts)
                            .on_hover_text(tr.tooltip_remove_fonts);
                        ui.small(tr.note_standard_cleanup);
                    });

                    let right_ui = &mut cols[1];
                    eink_card_frame(right_ui).show(right_ui, |ui| {
                        ui.set_min_height(340.0);
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

                        // Header: Sparkles icon + EXPERIMENTAL FEATURES
                        ui.horizontal(|ui| {
                            draw_icon(ui, self.icons.as_ref().map(|i| &i.sparkles), 15.0);
                            let title = if self.lang == i18n::Language::Pl {
                                "FUNKCJE EKSPERYMENTALNE"
                            } else {
                                "EXPERIMENTAL FEATURES"
                            };
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(title)
                                        .family(egui::FontFamily::Name("BitterBold".into()))
                                        .size(13.0),
                                ),
                            );
                        });
                        ui.add_space(6.0);

                        ui.checkbox(&mut self.drop_layout, tr.chk_drop_layout)
                            .on_hover_text(tr.tooltip_drop_layout);
                        ui.checkbox(&mut self.repair, tr.chk_repair_html)
                            .on_hover_text(tr.tooltip_repair_html);
                        ui.checkbox(&mut self.clean, tr.chk_clean_text)
                            .on_hover_text(tr.tooltip_clean_text);

                        ui.indent("text_cleanup_categories", |ui| {
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                            ui.add_enabled_ui(self.clean, |ui| {
                                for (i, label) in [
                                    tr.cat_zero_width,
                                    tr.cat_soft_hyphen,
                                    tr.cat_ligatures,
                                    tr.cat_spaces,
                                    tr.cat_nbsp,
                                ]
                                .iter()
                                .enumerate()
                                {
                                    ui.checkbox(&mut self.categories[i], *label)
                                        .on_hover_text(tr.tooltip_clean_text)
                                        .on_disabled_hover_text(tr.tooltip_clean_text);
                                }
                            });
                        });

                        ui.add_space(4.0);
                        ui.small(tr.note_experimental_warning);
                    });
                });

                ui.add_space(6.0);
                ui.separator();
            });

            // Bottom row:
            ui.horizontal(|ui| {
                let out_label = self
                    .output
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| tr.label_no_output_folder.into());
                let folder_btn = secondary_icon_button(
                    self.icons.as_ref().map(|i| &i.folder),
                    &out_label,
                    ui,
                    !self.busy,
                );
                if ui
                    .add_enabled(!self.busy, folder_btn)
                    .on_hover_text(tr.tooltip_select_output)
                    .on_disabled_hover_text(tr.tooltip_select_output)
                    .clicked()
                {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        self.output = Some(p);
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let convert_btn = primary_icon_button(
                        self.icons.as_ref().map(|i| &i.compress),
                        tr.btn_convert,
                        ui,
                        convert_ready,
                    );
                    if ui
                        .add_enabled(convert_ready, convert_btn)
                        .on_hover_text(tr.tooltip_convert)
                        .on_disabled_hover_text(tr.tooltip_convert)
                        .clicked()
                    {
                        if let Some(dir) = self.output.clone() {
                            self.start_convert(settings, dir);
                        }
                    }

                    let preview_btn = secondary_icon_button(
                        self.icons.as_ref().map(|i| &i.preview),
                        tr.btn_preview,
                        ui,
                        ready,
                    );
                    if ui
                        .add_enabled(ready, preview_btn)
                        .on_hover_text(tr.tooltip_preview)
                        .on_disabled_hover_text(tr.tooltip_preview)
                        .clicked()
                    {
                        self.start_preview(settings);
                    }

                    if self.busy {
                        ui.spinner();
                        ui.label(tr.label_processing);
                    }
                });
            });

            let full_log = format_full_log(&self.log);
            let just_copied = self
                .log_copied_at
                .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(2));
            if just_copied {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
            } else if self.log_copied_at.is_some() {
                self.log_copied_at = None;
            }

            ui.add_space(6.0);
            eink_card_frame(ui).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if !self.log.is_empty() {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let copy_label = if just_copied {
                                self.lang.copied_log_label()
                            } else {
                                self.lang.copy_log_label()
                            };
                            if ui
                                .add(secondary_icon_button(None, copy_label, ui, true))
                                .clicked()
                            {
                                ctx.copy_text(full_log.clone());
                                self.log_copied_at = Some(std::time::Instant::now());
                            }
                        });
                    });
                    ui.add_space(2.0);
                }

                let is_dark = self.theme.is_dark();
                let font_id = egui::FontId::new(12.0, egui::FontFamily::Proportional);
                let log_lines = &self.log;

                egui::ScrollArea::vertical()
                    .id_salt("console_log_scroll")
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        let mut log_slice: &str = &full_log;
                        let mut layouter =
                            |ui: &egui::Ui, _text: &str, wrap_width: f32| {
                                let job = build_log_layout_job(
                                    log_lines,
                                    font_id.clone(),
                                    wrap_width,
                                    is_dark,
                                );
                                ui.fonts(|f| f.layout_job(job))
                            };
                        ui.add(
                            egui::TextEdit::multiline(&mut log_slice)
                                .id(egui::Id::new("console_log_text"))
                                .frame(false)
                                .desired_width(f32::INFINITY)
                                .desired_rows(5)
                                .layouter(&mut layouter),
                        );
                    });
            });
        });

        self.render_about_window(ctx);
        self.render_settings_window(ctx);

        if self.busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

pub fn run() -> eframe::Result<()> {
    let initial_icon = types::load_saved_prefs().app_icon.unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960., 800.])
            .with_icon(load_app_icon_data(initial_icon))
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Nuflow - EPUB Optimizer",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
