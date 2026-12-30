use crate::{
    i18n,
    types::{self, OutputFormat},
};
use eframe::egui;

pub(super) struct AppIcons {
    pub book: egui::TextureHandle,
    pub settings: egui::TextureHandle,
    pub about: egui::TextureHandle,
    pub add_files: egui::TextureHandle,
    pub clear: egui::TextureHandle,
    pub image_resizer: egui::TextureHandle,
    pub layout: egui::TextureHandle,
    pub folder: egui::TextureHandle,
    pub preview: egui::TextureHandle,
    pub compress: egui::TextureHandle,
    pub translate: egui::TextureHandle,
    pub sliders: egui::TextureHandle,
    pub sparkles: egui::TextureHandle,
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
    pub(super) fn load(ctx: &egui::Context) -> Self {
        Self {
            book: load_icon_texture(ctx, "book", include_bytes!("../../assets/icons/book.png")),
            settings: load_icon_texture(
                ctx,
                "settings",
                include_bytes!("../../assets/icons/settings.png"),
            ),
            about: load_icon_texture(ctx, "about", include_bytes!("../../assets/icons/about.png")),
            add_files: load_icon_texture(
                ctx,
                "add_files",
                include_bytes!("../../assets/icons/add_files.png"),
            ),
            clear: load_icon_texture(ctx, "clear", include_bytes!("../../assets/icons/clear.png")),
            image_resizer: load_icon_texture(
                ctx,
                "image_resizer",
                include_bytes!("../../assets/icons/image_resizer.png"),
            ),
            layout: load_icon_texture(
                ctx,
                "layout",
                include_bytes!("../../assets/icons/layout.png"),
            ),
            folder: load_icon_texture(
                ctx,
                "folder",
                include_bytes!("../../assets/icons/folder.png"),
            ),
            preview: load_icon_texture(
                ctx,
                "preview",
                include_bytes!("../../assets/icons/preview.png"),
            ),
            compress: load_icon_texture(
                ctx,
                "compress",
                include_bytes!("../../assets/icons/compress.png"),
            ),
            translate: load_icon_texture(
                ctx,
                "translate",
                include_bytes!("../../assets/icons/translate.png"),
            ),
            sliders: load_icon_texture(
                ctx,
                "sliders",
                include_bytes!("../../assets/icons/sliders.png"),
            ),
            sparkles: load_icon_texture(
                ctx,
                "sparkles",
                include_bytes!("../../assets/icons/sparkles.png"),
            ),
        }
    }
}

fn icon_tint(ui: &egui::Ui) -> egui::Color32 {
    ui.visuals().text_color()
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

pub(super) fn draw_icon(ui: &mut egui::Ui, tex: Option<&egui::TextureHandle>, size: f32) {
    if let Some(img) = icon_widget(tex, size, icon_tint(ui)) {
        ui.add(img);
    }
}

pub(super) fn render_app_icon(
    ui: &mut egui::Ui,
    tex: Option<&egui::TextureHandle>,
    size: f32,
    framed: bool,
) {
    let Some(handle) = tex else {
        return;
    };
    let draw = |ui: &mut egui::Ui| {
        let sized = egui::load::SizedTexture::new(handle.id(), egui::vec2(size, size));
        ui.add(egui::Image::from_texture(sized).fit_to_exact_size(egui::vec2(size, size)));
    };
    if framed {
        let ink = ui.visuals().widgets.noninteractive.fg_stroke.color;
        egui::Frame::NONE
            .stroke(egui::Stroke::new(1.0_f32, ink))
            .show(ui, draw);
    } else {
        draw(ui);
    }
}

pub(super) fn secondary_icon_button(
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
            egui::Color32::from_gray(150)
        } else {
            egui::Color32::from_gray(110)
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
        .corner_radius(egui::CornerRadius::ZERO)
}

pub(super) fn primary_icon_button(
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
                egui::Color32::from_gray(150)
            } else {
                egui::Color32::from_gray(95)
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
    let border = if !enabled {
        if is_dark {
            egui::Color32::from_gray(90)
        } else {
            egui::Color32::from_gray(170)
        }
    } else if is_dark {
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
        .corner_radius(egui::CornerRadius::ZERO)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PresetChange {
    None,
    Preset,
    UserDefined,
}

pub(super) fn reader_preset_combo(
    ui: &mut egui::Ui,
    id_salt: &str,
    width_field: &mut String,
    height_field: &mut String,
    user_defined: &mut bool,
    lang: i18n::Language,
    combo_width: f32,
) -> PresetChange {
    let tooltip = lang.tooltip_reader_preset();
    let preset_label = ui
        .label(egui::RichText::new(lang.label_reader_preset()).size(12.0))
        .on_hover_text(tooltip);
    let current = types::match_reader_preset(width_field, height_field);
    let is_user_defined = *user_defined || current.is_none();
    let selected_text = match current {
        Some(preset) if !*user_defined => preset.display_label(lang),
        _ => lang.preset_custom().to_string(),
    };
    let combo_tooltip = match current {
        Some(preset) if !*user_defined => format!("{}\n\n{}", tooltip, preset.hover_text(lang)),
        _ => tooltip.to_string(),
    };
    let clamped_width = combo_width.min(ui.available_width().max(120.0));
    let mut change = PresetChange::None;
    egui::ComboBox::from_id_salt(id_salt)
        .width(clamped_width)
        .height(320.0)
        .selected_text(selected_text)
        .show_ui(ui, |ui| {
            // Rows must fill the popup width; otherwise the scroll area
            // sizes to the widest label and its scrollbar floats inside
            // the wider popup (same fix as the language dropdown).
            let row_width = ui.available_width();
            for preset in types::EINK_PRESETS {
                let selected = !is_user_defined && current.is_some_and(|c| c.id == preset.id);
                if ui
                    .add_sized(
                        [row_width, ui.spacing().interact_size.y],
                        egui::Button::selectable(selected, preset.display_label(lang)),
                    )
                    .on_hover_text(preset.hover_text(lang))
                    .clicked()
                    && !selected
                {
                    *width_field = preset.width.to_string();
                    *height_field = preset.height.to_string();
                    *user_defined = false;
                    change = PresetChange::Preset;
                }
            }
            ui.separator();
            if ui
                .add_sized(
                    [row_width, ui.spacing().interact_size.y],
                    egui::Button::selectable(is_user_defined, lang.preset_custom()),
                )
                .on_hover_text(tooltip)
                .clicked()
            {
                *user_defined = true;
                change = PresetChange::UserDefined;
            }
        })
        .response
        .labelled_by(preset_label.id)
        .on_hover_text(combo_tooltip);
    change
}

pub(super) fn eink_card_frame(ui: &egui::Ui) -> egui::Frame {
    let ink = ui.visuals().widgets.noninteractive.fg_stroke.color;
    let bg = ui.visuals().panel_fill;
    egui::Frame::NONE
        .fill(bg)
        .stroke(egui::Stroke::new(1.0_f32, ink))
        .inner_margin(egui::Margin::same(10))
}

pub(super) fn eink_option_card_frame(ui: &egui::Ui) -> egui::Frame {
    let ink = ui.visuals().widgets.noninteractive.fg_stroke.color;
    let bg = ui.visuals().panel_fill;
    egui::Frame::NONE
        .fill(bg)
        .stroke(egui::Stroke::new(1.0_f32, ink))
        .inner_margin(egui::Margin::same(14))
}

pub(super) fn eink_ink_color(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode {
        egui::Color32::WHITE
    } else {
        egui::Color32::BLACK
    }
}

pub(super) fn eink_bg_color(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode {
        egui::Color32::BLACK
    } else {
        egui::Color32::WHITE
    }
}

fn eink_hover_bg(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode {
        egui::Color32::from_gray(34)
    } else {
        egui::Color32::from_gray(239)
    }
}

pub(super) fn eink_muted_text_color(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode {
        egui::Color32::from_gray(196)
    } else {
        egui::Color32::from_gray(64)
    }
}

pub(super) fn eink_disabled_color(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode {
        egui::Color32::from_gray(105)
    } else {
        egui::Color32::from_gray(150)
    }
}

fn eink_divider_color(ui: &egui::Ui, lighter: bool) -> egui::Color32 {
    match (ui.visuals().dark_mode, lighter) {
        (true, true) => egui::Color32::from_gray(52),
        (true, false) => egui::Color32::from_gray(66),
        (false, true) => egui::Color32::from_gray(208),
        (false, false) => egui::Color32::from_gray(190),
    }
}

pub(super) fn eink_hairline_divider(ui: &mut egui::Ui, lighter: bool) {
    let w = ui.available_width().max(1.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 1.0), egui::Sense::hover());
    let y = rect.center().y;
    let color = eink_divider_color(ui, lighter);
    ui.painter().line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        egui::Stroke::new(1.0_f32, color),
    );
}

pub(super) fn eink_solid_divider(ui: &mut egui::Ui) {
    let w = ui.available_width().max(1.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 1.0), egui::Sense::hover());
    let y = rect.center().y;
    let color = eink_ink_color(ui);
    ui.painter().line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        egui::Stroke::new(1.0_f32, color),
    );
}

#[derive(Clone, Copy)]
pub(super) enum MiniIcon {
    Copy,
    Check,
    None,
}

fn draw_mini_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    kind: MiniIcon,
    color: egui::Color32,
    bg: egui::Color32,
) {
    let stroke = egui::Stroke::new(1.3_f32, color);
    match kind {
        MiniIcon::Copy => {
            let back = egui::Rect::from_center_size(
                egui::pos2(center.x - 1.5, center.y - 1.5),
                egui::vec2(7.5, 8.5),
            );
            let front = egui::Rect::from_center_size(
                egui::pos2(center.x + 1.5, center.y + 1.5),
                egui::vec2(7.5, 8.5),
            );
            painter.rect_stroke(
                back,
                egui::CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Middle,
            );
            painter.rect_filled(front, egui::CornerRadius::same(1), bg);
            painter.rect_stroke(
                front,
                egui::CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Middle,
            );
        }
        MiniIcon::Check => {
            let p1 = egui::pos2(center.x - 4.0, center.y + 0.2);
            let p2 = egui::pos2(center.x - 1.2, center.y + 3.0);
            let p3 = egui::pos2(center.x + 4.2, center.y - 3.0);
            let check_stroke = egui::Stroke::new(1.6_f32, color);
            painter.line_segment([p1, p2], check_stroke);
            painter.line_segment([p2, p3], check_stroke);
        }
        MiniIcon::None => {}
    }
}

pub(super) fn show_action_primary_button(
    ui: &mut egui::Ui,
    tex: Option<&egui::TextureHandle>,
    label: &str,
    enabled: bool,
    tooltip: &str,
) -> egui::Response {
    let ink = eink_ink_color(ui);
    let bg = eink_bg_color(ui);
    let (fill, fg, border) = if enabled {
        (ink, bg, ink)
    } else {
        let dis = eink_disabled_color(ui);
        let fill = if ui.visuals().dark_mode {
            egui::Color32::from_gray(48)
        } else {
            egui::Color32::from_gray(236)
        };
        (
            fill,
            dis,
            if ui.visuals().dark_mode {
                egui::Color32::from_gray(85)
            } else {
                egui::Color32::from_gray(196)
            },
        )
    };
    let text = egui::RichText::new(label)
        .color(fg)
        .family(egui::FontFamily::Name("BitterBold".into()))
        .size(12.0);
    let img = icon_widget(tex, 14.0, fg);
    let resp = ui
        .scope(|ui| {
            ui.spacing_mut().button_padding = egui::vec2(12.0, 5.5);
            ui.add_enabled(
                enabled,
                egui::Button::opt_image_and_text(img, Some(text.into()))
                    .fill(fill)
                    .stroke(egui::Stroke::new(1.0_f32, border))
                    .corner_radius(egui::CornerRadius::ZERO)
                    .min_size(egui::vec2(0.0, 28.0)),
            )
        })
        .inner;
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    resp.on_hover_text(tooltip).on_disabled_hover_text(tooltip)
}

pub(super) fn show_action_secondary_button(
    ui: &mut egui::Ui,
    tex: Option<&egui::TextureHandle>,
    label: &str,
    enabled: bool,
    tooltip: &str,
) -> egui::Response {
    let ink = eink_ink_color(ui);
    let bg = eink_bg_color(ui);
    let (fg, border) = if enabled {
        (ink, ink)
    } else {
        let dis = eink_disabled_color(ui);
        let border = if ui.visuals().dark_mode {
            egui::Color32::from_gray(72)
        } else {
            egui::Color32::from_gray(204)
        };
        (dis, border)
    };
    let text = egui::RichText::new(label).color(fg).size(12.0);
    let img = icon_widget(tex, 14.0, fg);
    let resp = ui
        .scope(|ui| {
            ui.spacing_mut().button_padding = egui::vec2(11.0, 5.5);
            ui.add_enabled(
                enabled,
                egui::Button::opt_image_and_text(img, Some(text.into()))
                    .fill(bg)
                    .stroke(egui::Stroke::new(1.0_f32, border))
                    .corner_radius(egui::CornerRadius::ZERO)
                    .min_size(egui::vec2(0.0, 28.0)),
            )
        })
        .inner;
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    resp.on_hover_text(tooltip).on_disabled_hover_text(tooltip)
}

pub(super) fn show_small_button(
    ui: &mut egui::Ui,
    label: &str,
    enabled: bool,
    tooltip: &str,
) -> egui::Response {
    let ink = eink_ink_color(ui);
    let bg = eink_bg_color(ui);
    let (fg, border) = if enabled {
        (ink, ink)
    } else {
        let dis = eink_disabled_color(ui);
        let border = if ui.visuals().dark_mode {
            egui::Color32::from_gray(72)
        } else {
            egui::Color32::from_gray(204)
        };
        (dis, border)
    };
    let resp = ui
        .scope(|ui| {
            ui.spacing_mut().button_padding = egui::vec2(9.0, 3.0);
            ui.add_enabled(
                enabled,
                egui::Button::new(egui::RichText::new(label).color(fg).size(11.0))
                    .fill(bg)
                    .stroke(egui::Stroke::new(1.0_f32, border))
                    .corner_radius(egui::CornerRadius::ZERO)
                    .min_size(egui::vec2(0.0, 24.0)),
            )
        })
        .inner;
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    resp.on_hover_text(tooltip).on_disabled_hover_text(tooltip)
}

pub(super) fn show_console_button(
    ui: &mut egui::Ui,
    tex: Option<&egui::TextureHandle>,
    mini_icon: MiniIcon,
    label: &str,
    enabled: bool,
    tooltip: &str,
) -> egui::Response {
    let ink = eink_ink_color(ui);
    let bg = eink_bg_color(ui);
    let (fg, border) = if enabled {
        (ink, ink)
    } else {
        let dis = eink_disabled_color(ui);
        let border = if ui.visuals().dark_mode {
            egui::Color32::from_gray(72)
        } else {
            egui::Color32::from_gray(200)
        };
        (dis, border)
    };
    let font_id = egui::FontId::new(11.0, egui::FontFamily::Proportional);
    let galley = ui.fonts_mut(|f| {
        let mut job = egui::text::LayoutJob::default();
        job.append(
            label,
            0.0,
            egui::TextFormat {
                font_id: font_id.clone(),
                color: fg,
                ..Default::default()
            },
        );
        f.layout_job(job)
    });
    let has_icon = tex.is_some() || !matches!(mini_icon, MiniIcon::None);
    let icon_w = if has_icon { 12.0 } else { 0.0 };
    let gap = if has_icon { 5.0 } else { 0.0 };
    let pad_x = 8.0;
    let height = 22.0;
    let width = pad_x + icon_w + gap + galley.size().x + pad_x;
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), sense);
    if ui.is_rect_visible(rect) {
        let fill = if enabled && (resp.hovered() || resp.is_pointer_button_down_on()) {
            eink_hover_bg(ui)
        } else {
            bg
        };
        let stroke_w = if enabled && resp.has_focus() {
            1.5_f32
        } else {
            1.0_f32
        };
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::ZERO, fill);
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(stroke_w, border),
            egui::StrokeKind::Middle,
        );
        let mut cursor_x = rect.left() + pad_x;
        if let Some(handle) = tex {
            let img_rect = egui::Rect::from_center_size(
                egui::pos2(cursor_x + icon_w * 0.5, rect.center().y),
                egui::vec2(12.0, 12.0),
            );
            ui.painter().image(
                handle.id(),
                img_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                fg,
            );
            cursor_x += icon_w + gap;
        } else if !matches!(mini_icon, MiniIcon::None) {
            draw_mini_icon(
                ui.painter(),
                egui::pos2(cursor_x + icon_w * 0.5, rect.center().y),
                mini_icon,
                fg,
                fill,
            );
            cursor_x += icon_w + gap;
        }
        let text_pos = egui::pos2(cursor_x, rect.center().y - galley.size().y * 0.5);
        ui.painter().galley(text_pos, galley, fg);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    resp.on_hover_text(tooltip).on_disabled_hover_text(tooltip)
}

pub(super) fn format_segmented_control(
    ui: &mut egui::Ui,
    current: &mut OutputFormat,
    items: [(OutputFormat, &str, &str); 3],
    enabled: bool,
) {
    let ink = eink_ink_color(ui);
    let bg = eink_bg_color(ui);
    let border_col = if enabled {
        ink
    } else {
        eink_disabled_color(ui)
    };
    egui::Frame::NONE
        .fill(bg)
        .stroke(egui::Stroke::new(1.0_f32, border_col))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                for (idx, (target, label, tooltip)) in items.into_iter().enumerate() {
                    if idx > 0 {
                        let (sep_rect, _) =
                            ui.allocate_exact_size(egui::vec2(1.0, 26.0), egui::Sense::hover());
                        ui.painter().line_segment(
                            [sep_rect.center_top(), sep_rect.center_bottom()],
                            egui::Stroke::new(1.0_f32, border_col),
                        );
                    }
                    let is_selected = *current == target;
                    let (seg_fill, fg) = if !enabled {
                        if is_selected {
                            (
                                if ui.visuals().dark_mode {
                                    egui::Color32::from_gray(85)
                                } else {
                                    egui::Color32::from_gray(170)
                                },
                                bg,
                            )
                        } else {
                            (bg, eink_disabled_color(ui))
                        }
                    } else if is_selected {
                        (ink, bg)
                    } else {
                        (bg, ink)
                    };
                    let text = egui::RichText::new(label)
                        .family(egui::FontFamily::Monospace)
                        .strong()
                        .color(fg)
                        .size(11.5);
                    let resp = ui
                        .scope(|ui| {
                            ui.spacing_mut().button_padding = egui::vec2(11.0, 4.0);
                            let mut btn = egui::Button::new(text)
                                .fill(seg_fill)
                                .stroke(egui::Stroke::NONE)
                                .corner_radius(egui::CornerRadius::ZERO)
                                .min_size(egui::vec2(50.0, 26.0));
                            if !is_selected && enabled {
                                btn = btn.fill(bg);
                            }
                            ui.add_enabled(enabled, btn)
                        })
                        .inner;
                    resp.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::Role::RadioButton,
                            enabled,
                            is_selected,
                            label,
                        )
                    });
                    let resp = if enabled {
                        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                    } else {
                        resp
                    };
                    let resp = resp.on_hover_text(tooltip).on_disabled_hover_text(tooltip);
                    if resp.clicked() {
                        *current = target;
                    }
                }
            });
        });
}

pub(super) fn eink_checkbox(
    ui: &mut egui::Ui,
    checked: &mut bool,
    label: &str,
    tooltip: &str,
) -> egui::Response {
    let enabled = ui.is_enabled();
    let ink = eink_ink_color(ui);
    let bg = eink_bg_color(ui);
    let box_size = 14.0_f32;
    let gap = 9.0_f32;
    let font_id = egui::FontId::new(12.5, egui::FontFamily::Proportional);
    let fg = if enabled {
        ink
    } else {
        eink_disabled_color(ui)
    };
    let avail_w = ui.available_width().max(box_size + gap + 40.0);
    let text_wrap_w = (avail_w - box_size - gap).max(40.0);
    let galley = ui.fonts_mut(|f| {
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = text_wrap_w;
        job.append(
            label,
            0.0,
            egui::TextFormat {
                font_id: font_id.clone(),
                color: fg,
                ..Default::default()
            },
        );
        f.layout_job(job)
    });
    let total_w = (box_size + gap + galley.size().x).min(avail_w);
    let total_h = galley.size().y.max(box_size + 2.0);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(total_w, total_h), sense);
    if enabled && resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let box_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left(), rect.top() + 1.5),
            egui::vec2(box_size, box_size),
        );
        let radius = egui::CornerRadius::same(3);
        let hovered = enabled && resp.hovered();
        if *checked {
            let fill = if enabled {
                ink
            } else {
                eink_disabled_color(ui)
            };
            ui.painter().rect_filled(box_rect, radius, fill);
            let check_stroke = egui::Stroke::new(1.8_f32, bg);
            let c = box_rect.center();
            let p1 = egui::pos2(c.x - 3.6, c.y + 0.1);
            let p2 = egui::pos2(c.x - 1.1, c.y + 2.7);
            let p3 = egui::pos2(c.x + 3.8, c.y - 2.6);
            ui.painter().line_segment([p1, p2], check_stroke);
            ui.painter().line_segment([p2, p3], check_stroke);
        } else {
            let border = if !enabled {
                if ui.visuals().dark_mode {
                    egui::Color32::from_gray(82)
                } else {
                    egui::Color32::from_gray(192)
                }
            } else if hovered || resp.has_focus() {
                ink
            } else if ui.visuals().dark_mode {
                egui::Color32::from_gray(172)
            } else {
                egui::Color32::from_gray(102)
            };
            let fill = if hovered { eink_hover_bg(ui) } else { bg };
            ui.painter().rect_filled(box_rect, radius, fill);
            ui.painter().rect_stroke(
                box_rect,
                radius,
                egui::Stroke::new(1.2_f32, border),
                egui::StrokeKind::Middle,
            );
        }
        if enabled && resp.has_focus() {
            ui.painter().rect_stroke(
                box_rect.expand(2.0),
                egui::CornerRadius::same(4),
                egui::Stroke::new(1.0_f32, ink),
                egui::StrokeKind::Middle,
            );
        }
        let text_pos = egui::pos2(rect.left() + box_size + gap, rect.top());
        ui.painter().galley(text_pos, galley, fg);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, *checked, label));
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    resp.on_hover_text(tooltip).on_disabled_hover_text(tooltip)
}

pub(super) fn eink_quality_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    enabled: bool,
    label_text: &str,
    tooltip: &str,
) -> egui::Response {
    let ink = eink_ink_color(ui);
    let bg = eink_bg_color(ui);
    let is_dark = ui.visuals().dark_mode;
    let readout_w = 32.0_f32;
    let gap = ui.spacing().item_spacing.x;
    let thumb_r = 7.5_f32;
    let track_h = 6.0_f32;
    let widget_h = 22.0_f32;
    let slider_w = (ui.available_width() - readout_w - gap).max(60.0);

    let (rect, mut resp) = ui.allocate_exact_size(
        egui::vec2(slider_w, widget_h),
        if enabled {
            egui::Sense::click_and_drag()
        } else {
            egui::Sense::hover()
        },
    );
    let track_left = rect.left() + thumb_r;
    let track_right = (rect.right() - thumb_r).max(track_left + 1.0);
    let track_span = (track_right - track_left).max(1.0);

    if enabled && (resp.clicked() || resp.dragged()) {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - track_left) / track_span).clamp(0.0, 1.0);
            let next = (1.0 + t * 99.0).round().clamp(1.0, 100.0);
            if (next - *value).abs() > f32::EPSILON {
                *value = next;
                resp.mark_changed();
            }
        }
    }
    if enabled && resp.has_focus() {
        let delta = ui.input(|i| {
            let step = if i.modifiers.shift { 10.0 } else { 1.0 };
            if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::ArrowUp) {
                step
            } else if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowDown) {
                -step
            } else {
                0.0
            }
        });
        if delta != 0.0 {
            *value = (*value + delta).clamp(1.0, 100.0).round();
            resp.mark_changed();
        }
    }

    if ui.is_rect_visible(rect) {
        let cy = rect.center().y;
        let t = ((*value - 1.0) / 99.0).clamp(0.0, 1.0);
        let thumb_x = track_left + t * track_span;
        let track_rect = egui::Rect::from_min_max(
            egui::pos2(rect.left(), cy - track_h * 0.5),
            egui::pos2(rect.right(), cy + track_h * 0.5),
        );
        let unfilled_col = if is_dark {
            egui::Color32::from_gray(58)
        } else {
            egui::Color32::from_gray(230)
        };
        let filled_col = if enabled {
            ink
        } else if is_dark {
            egui::Color32::from_gray(96)
        } else {
            egui::Color32::from_gray(172)
        };
        let track_r = egui::CornerRadius::same(3);
        ui.painter().rect_filled(track_rect, track_r, unfilled_col);
        let active_rect = egui::Rect::from_min_max(
            egui::pos2(rect.left(), cy - track_h * 0.5),
            egui::pos2(thumb_x.max(rect.left() + 3.0), cy + track_h * 0.5),
        );
        ui.painter().rect_filled(active_rect, track_r, filled_col);

        let thumb_center = egui::pos2(thumb_x, cy);
        let thumb_border = if !enabled {
            if is_dark {
                egui::Color32::from_gray(96)
            } else {
                egui::Color32::from_gray(196)
            }
        } else if resp.hovered() || resp.dragged() || resp.has_focus() {
            ink
        } else if is_dark {
            egui::Color32::from_gray(140)
        } else {
            egui::Color32::from_gray(202)
        };
        let thumb_fill = if enabled {
            bg
        } else if is_dark {
            egui::Color32::from_gray(36)
        } else {
            egui::Color32::from_gray(244)
        };
        let thumb_stroke_w = if enabled && (resp.hovered() || resp.dragged() || resp.has_focus()) {
            1.6_f32
        } else {
            1.1_f32
        };
        ui.painter()
            .circle_filled(thumb_center, thumb_r, thumb_fill);
        ui.painter().circle_stroke(
            thumb_center,
            thumb_r,
            egui::Stroke::new(thumb_stroke_w, thumb_border),
        );
    }

    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Slider,
            enabled,
            format!("{label_text} {:.0}", *value),
        )
    });
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    let resp = resp.on_hover_text(tooltip).on_disabled_hover_text(tooltip);

    let readout = if enabled {
        format!("{:.0}", *value)
    } else {
        "—".to_string()
    };
    let readout_col = if enabled {
        ink
    } else {
        eink_disabled_color(ui)
    };
    ui.allocate_ui_with_layout(
        egui::vec2(readout_w, widget_h),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            ui.label(
                egui::RichText::new(readout)
                    .family(egui::FontFamily::Monospace)
                    .size(12.0)
                    .color(readout_col),
            );
        },
    );

    resp
}

pub(super) fn reader_preset_combo_full(
    ui: &mut egui::Ui,
    id_salt: &str,
    width_field: &mut String,
    height_field: &mut String,
    user_defined: &mut bool,
    lang: i18n::Language,
) -> PresetChange {
    let tooltip = lang.tooltip_reader_preset();
    let preset_label = ui
        .label(
            egui::RichText::new(lang.label_reader_preset())
                .size(12.0)
                .color(eink_ink_color(ui)),
        )
        .on_hover_text(tooltip);
    let current = types::match_reader_preset(width_field, height_field);
    let is_user_defined = *user_defined || current.is_none();
    let selected_text = match current {
        Some(preset) if !*user_defined => preset.display_label(lang),
        _ => lang.preset_custom().to_string(),
    };
    let combo_tooltip = match current {
        Some(preset) if !*user_defined => format!("{}\n\n{}", tooltip, preset.hover_text(lang)),
        _ => tooltip.to_string(),
    };
    let combo_width = ui.available_width().max(120.0);
    let mut change = PresetChange::None;
    let combo_resp = ui
        .scope(|ui| {
            ui.spacing_mut().button_padding = egui::vec2(8.0, 4.5);
            egui::ComboBox::from_id_salt(id_salt)
                .width(combo_width)
                .height(320.0)
                .selected_text(
                    egui::RichText::new(selected_text)
                        .family(egui::FontFamily::Monospace)
                        .size(11.5),
                )
                .show_ui(ui, |ui| {
                    let row_width = ui.available_width();
                    for preset in types::EINK_PRESETS {
                        let selected =
                            !is_user_defined && current.is_some_and(|c| c.id == preset.id);
                        if ui
                            .add_sized(
                                [row_width, ui.spacing().interact_size.y],
                                egui::Button::selectable(
                                    selected,
                                    egui::RichText::new(preset.display_label(lang))
                                        .family(egui::FontFamily::Monospace)
                                        .size(11.5),
                                ),
                            )
                            .on_hover_text(preset.hover_text(lang))
                            .clicked()
                            && !selected
                        {
                            *width_field = preset.width.to_string();
                            *height_field = preset.height.to_string();
                            *user_defined = false;
                            change = PresetChange::Preset;
                        }
                    }
                    ui.separator();
                    if ui
                        .add_sized(
                            [row_width, ui.spacing().interact_size.y],
                            egui::Button::selectable(is_user_defined, lang.preset_custom()),
                        )
                        .on_hover_text(tooltip)
                        .clicked()
                    {
                        *user_defined = true;
                        change = PresetChange::UserDefined;
                    }
                })
                .response
        })
        .inner;
    combo_resp
        .labelled_by(preset_label.id)
        .on_hover_text(combo_tooltip);
    change
}

pub const DEFAULT_APP_ICON_BYTES: &[u8] = include_bytes!("../../assets/icon.png");

pub fn load_app_icon_data() -> std::sync::Arc<egui::IconData> {
    static ICON_DATA: std::sync::OnceLock<std::sync::Arc<egui::IconData>> =
        std::sync::OnceLock::new();
    std::sync::Arc::clone(ICON_DATA.get_or_init(|| {
        let decoded = image::load_from_memory(DEFAULT_APP_ICON_BYTES)
            .expect("bundled app icon PNG must decode")
            .to_rgba8();
        let (width, height) = decoded.dimensions();
        std::sync::Arc::new(egui::IconData {
            rgba: decoded.into_raw(),
            width,
            height,
        })
    }))
}

pub(super) fn load_app_icon_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let icon = load_app_icon_data();
    let size = [icon.width as usize, icon.height as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &icon.rgba);
    ctx.load_texture(
        "app_icon_default",
        color_image,
        egui::TextureOptions::LINEAR,
    )
}

pub(super) fn apply_app_icon(ctx: &egui::Context) {
    let icon = load_app_icon_data();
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
    visuals.window_corner_radius = egui::CornerRadius::ZERO;
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;

    visuals.widgets.noninteractive.bg_fill = bg;
    visuals.widgets.noninteractive.weak_bg_fill = bg;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, ink);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, ink);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.noninteractive.expansion = 0.0;

    visuals.widgets.inactive.bg_fill = track_bg;
    visuals.widgets.inactive.weak_bg_fill = bg;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, ink);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, ink);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.inactive.expansion = 0.0;

    visuals.widgets.hovered.bg_fill = hover_bg;
    visuals.widgets.hovered.weak_bg_fill = hover_bg;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(2.0_f32, ink);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, ink);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = hover_bg;
    visuals.widgets.active.weak_bg_fill = hover_bg;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(2.0_f32, ink);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5_f32, ink);
    visuals.widgets.active.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.bg_fill = bg;
    visuals.widgets.open.weak_bg_fill = bg;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.5_f32, ink);
    visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, ink);
    visuals.widgets.open.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.open.expansion = 0.0;

    visuals.selection.bg_fill = ink;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, bg);

    visuals.extreme_bg_color = bg;
    visuals.faint_bg_color = bg;

    visuals
}
