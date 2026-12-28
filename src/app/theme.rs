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

fn load_icon_texture(
    ctx: &egui::Context,
    name: &str,
    png_bytes: &[u8],
) -> egui::TextureHandle {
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

pub(super) fn format_toggle_button(
    ui: &mut egui::Ui,
    current: &mut OutputFormat,
    target: OutputFormat,
    label: &str,
    tooltip: &str,
) {
    let is_selected = *current == target;
    let is_dark = ui.visuals().dark_mode;
    let fg = if is_selected {
        if is_dark {
            egui::Color32::BLACK
        } else {
            egui::Color32::WHITE
        }
    } else if is_dark {
        egui::Color32::WHITE
    } else {
        egui::Color32::BLACK
    };
    let text = egui::RichText::new(label)
        .family(egui::FontFamily::Monospace)
        .color(fg)
        .size(12.0);
    let mut btn = egui::Button::new(text)
        .corner_radius(egui::CornerRadius::ZERO)
        .min_size(egui::vec2(50.0, 24.0));
    if is_selected {
        let (bg, stroke_col) = if is_dark {
            (egui::Color32::WHITE, egui::Color32::WHITE)
        } else {
            (egui::Color32::BLACK, egui::Color32::BLACK)
        };
        btn = btn.fill(bg).stroke(egui::Stroke::new(1.0_f32, stroke_col));
    }
    let resp = ui.add(btn).on_hover_text(tooltip);
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::RadioButton, ui.is_enabled(), is_selected, label)
    });
    if resp.clicked() {
        *current = target;
    }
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
