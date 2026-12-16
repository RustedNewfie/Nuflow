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

enum LogKind {
    Info,
    Success,
    Error,
}

struct LogLine {
    kind: LogKind,
    text: String,
}

enum WorkerEvent {
    Log(LogLine),
    Done,
}

struct ArcticonsIcons {
    ebook_converter: egui::TextureHandle,
    book: egui::TextureHandle,
    settings: egui::TextureHandle,
    about: egui::TextureHandle,
    add_files: egui::TextureHandle,
    clear: egui::TextureHandle,
    image_converter: egui::TextureHandle,
    image_resizer: egui::TextureHandle,
    fonts: egui::TextureHandle,
    layout: egui::TextureHandle,
    clean: egui::TextureHandle,
    folder: egui::TextureHandle,
    preview: egui::TextureHandle,
    compress: egui::TextureHandle,
    translate: egui::TextureHandle,
}

fn load_icon_texture(ctx: &egui::Context, name: &str, png_bytes: &[u8]) -> egui::TextureHandle {
    let decoded = image::load_from_memory(png_bytes)
        .expect("bundled Arcticons PNG icon must decode")
        .to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    ctx.load_texture(
        format!("arcticons_{name}"),
        color_image,
        egui::TextureOptions::LINEAR,
    )
}

impl ArcticonsIcons {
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
            image_converter: load_icon_texture(
                ctx,
                "image_converter",
                include_bytes!("../assets/icons/image_converter.png"),
            ),
            image_resizer: load_icon_texture(
                ctx,
                "image_resizer",
                include_bytes!("../assets/icons/image_resizer.png"),
            ),
            fonts: load_icon_texture(ctx, "fonts", include_bytes!("../assets/icons/fonts.png")),
            layout: load_icon_texture(ctx, "layout", include_bytes!("../assets/icons/layout.png")),
            clean: load_icon_texture(ctx, "clean", include_bytes!("../assets/icons/clean.png")),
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
        }
    }
}

fn icon_tint(ui: &egui::Ui, enabled: bool) -> egui::Color32 {
    let base = ui.visuals().text_color();
    if enabled {
        base
    } else {
        base.gamma_multiply(0.45)
    }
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

fn draw_icon(ui: &mut egui::Ui, tex: Option<&egui::TextureHandle>, size: f32, enabled: bool) {
    if let Some(img) = icon_widget(tex, size, icon_tint(ui, enabled)) {
        ui.add(img);
    }
}

fn icon_button(
    tex: Option<&egui::TextureHandle>,
    label: impl Into<egui::WidgetText>,
    ui: &egui::Ui,
    enabled: bool,
) -> egui::Button<'static> {
    let img = icon_widget(tex, 15.0, icon_tint(ui, enabled));
    egui::Button::opt_image_and_text(img, Some(label.into()))
}

pub struct App {
    pub files: Vec<PathBuf>,
    output: Option<PathBuf>,
    log: Vec<LogLine>,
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
    pub settings_status: Option<(bool, String)>,
    icons: Option<ArcticonsIcons>,
    #[cfg(target_os = "macos")]
    native_menu: Option<menu::NativeMenu>,
}

impl Default for App {
    fn default() -> Self {
        let prefs = types::load_saved_prefs();
        let lang = prefs.language.unwrap_or_else(i18n::detect_system_language);
        Self {
            files: vec![],
            output: None,
            log: vec![],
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
            settings_status: None,
            icons: None,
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
            "unicode".into(),
            egui::FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf")),
        );
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, "unicode".into());
        }
        cc.egui_ctx.set_fonts(fonts);

        let mut app = Self {
            icons: Some(ArcticonsIcons::load(&cc.egui_ctx)),
            ..Self::default()
        };
        #[cfg(target_os = "macos")]
        {
            app.native_menu = menu::setup_macos_menu(&cc.egui_ctx, app.lang.tr());
        }
        app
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
        let files = self.files.clone();
        let tr = self.lang.tr();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            for p in files {
                let result = (|| -> Result<(u64, u64, Stats)> {
                    let tmp = tempfile::tempdir()?;
                    let (out, stats) = pipeline::process(&p, settings, tmp.path())?;
                    Ok((p.metadata()?.len(), out.metadata()?.len(), stats))
                })();
                match result {
                    Ok((a, b, s)) => {
                        let pct = if a > 0 {
                            100. * (a as f64 - b as f64) / a as f64
                        } else {
                            0.
                        };
                        let _ = tx.send(WorkerEvent::Log(LogLine {
                            kind: LogKind::Success,
                            text: format!(
                                "✓ {}: {:.2} → {:.2} MB ({:+.1}% {}); {} {} ({}), {} {}, {} {}, {} {}, {} {}; {} {}, {} {}",
                                p.display(),
                                a as f64 / 1e6,
                                b as f64 / 1e6,
                                pct,
                                tr.log_saved_pct,
                                s.images,
                                tr.log_images,
                                settings.format.label(),
                                s.resized,
                                tr.log_resized,
                                s.alt_stripped,
                                tr.log_alt_removed,
                                s.fonts_removed,
                                tr.log_fonts_removed,
                                s.layout_rules_removed,
                                tr.log_layout_removed,
                                tr.log_repair,
                                s.repair_issues,
                                tr.log_cleanup,
                                s.clean_issues,
                            ),
                        }));
                        let _ = tx.send(WorkerEvent::Log(LogLine {
                            kind: LogKind::Info,
                            text: format!(
                                "  {}: {} {}, {} {}, {} {}\n{}",
                                tr.log_image_report,
                                s.duplicates,
                                tr.log_duplicates_removed,
                                s.unused,
                                tr.log_unused_removed,
                                s.grayscale,
                                tr.log_grayscale,
                                s.report_with_empty(tr.log_no_text_issues)
                            ),
                        }));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Log(LogLine {
                            kind: LogKind::Error,
                            text: format!("✗ {} {}: {e:#}", tr.log_preview_failed, p.display()),
                        }));
                    }
                }
            }
            let _ = tx.send(WorkerEvent::Done);
        });
    }

    fn start_convert(&mut self, settings: Settings, dir: PathBuf) {
        self.busy = true;
        self.log.clear();
        let files = self.files.clone();
        let tr = self.lang.tr();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            for p in files {
                match pipeline::process(&p, settings, &dir) {
                    Ok((out, s)) => {
                        let _ = tx.send(WorkerEvent::Log(LogLine {
                            kind: LogKind::Success,
                            text: format!(
                                "✓ {}: {} ({} {} [{}], {} {}, {} {}, {} {}, {} {}, {} {}, {} {})",
                                tr.log_validated,
                                out.display(),
                                s.images,
                                tr.log_images,
                                settings.format.label(),
                                s.resized,
                                tr.log_resized,
                                s.alt_stripped,
                                tr.log_alt_removed,
                                s.fonts_removed,
                                tr.log_fonts_removed,
                                s.layout_rules_removed,
                                tr.log_layout_removed,
                                tr.log_repair,
                                s.repair_issues,
                                tr.log_cleanup,
                                s.clean_issues,
                            ),
                        }));
                        let _ = tx.send(WorkerEvent::Log(LogLine {
                            kind: LogKind::Info,
                            text: format!(
                                "  {}: {} {}, {} {}, {} {}\n{}",
                                tr.log_image_report,
                                s.duplicates,
                                tr.log_duplicates_removed,
                                s.unused,
                                tr.log_unused_removed,
                                s.grayscale,
                                tr.log_grayscale,
                                s.report_with_empty(tr.log_no_text_issues)
                            ),
                        }));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Log(LogLine {
                            kind: LogKind::Error,
                            text: format!("✗ {} {}: {e:#}", tr.log_failed, p.display()),
                        }));
                    }
                }
            }
            let _ = tx.send(WorkerEvent::Done);
        });
    }

    pub fn open_settings(&mut self) {
        self.settings_width = self.default_width.to_string();
        self.settings_height = self.default_height.to_string();
        self.settings_lang = self.lang;
        self.settings_status = None;
        self.show_settings = true;
    }

    pub fn apply_and_save_settings(
        &mut self,
        path_override: Option<&std::path::Path>,
        lang_override: Option<i18n::Language>,
    ) {
        let active_tr = self.settings_lang.tr();
        let res = match path_override {
            Some(path) => types::save_prefs_to(
                path,
                &self.settings_width,
                &self.settings_height,
                lang_override,
                active_tr,
            ),
            None => types::save_prefs(
                &self.settings_width,
                &self.settings_height,
                lang_override,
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
                let tr = resolved_lang.tr();
                self.settings_status = Some((
                    true,
                    format!(
                        "{}: {} × {} {}, {}",
                        tr.msg_saved_defaults,
                        prefs.default_width,
                        prefs.default_height,
                        tr.unit_px,
                        resolved_lang.native_name(),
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
                    draw_icon(
                        ui,
                        self.icons.as_ref().map(|i| &i.ebook_converter),
                        22.0,
                        true,
                    );
                    ui.heading("Nuflow - EPUB Optimizer");
                });
                ui.label(format!(
                    "{} {}",
                    tr.label_version,
                    env!("CARGO_PKG_VERSION")
                ));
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
                        "Arcticons (CC BY-SA 4.0)",
                        "https://github.com/Arcticons-Team/Arcticons",
                    );
                });
                ui.add_space(4.0);
                ui.label(tr.label_made_with);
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
                ui.set_min_width(420.0);
                ui.horizontal(|ui| {
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.image_resizer), 17.0, true);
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
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.translate), 17.0, true);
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
                        egui::Color32::from_rgb(22, 163, 74)
                    } else {
                        egui::Color32::from_rgb(220, 38, 38)
                    };
                    ui.colored_label(color, msg);
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .button(self.lang.tr().btn_save_default)
                        .on_hover_text(self.lang.tr().tooltip_save_default)
                        .clicked()
                    {
                        self.apply_and_save_settings(None, Some(self.settings_lang));
                        refresh_menu = true;
                    }
                    if ui
                        .button(self.lang.tr().btn_reset_defaults)
                        .on_hover_text(self.lang.tr().tooltip_reset_defaults)
                        .clicked()
                    {
                        self.settings_width = types::DEFAULT_MAX_WIDTH.to_string();
                        self.settings_height = types::DEFAULT_MAX_HEIGHT.to_string();
                        self.apply_and_save_settings(None, None);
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
                draw_icon(
                    ui,
                    self.icons.as_ref().map(|i| &i.ebook_converter),
                    22.0,
                    true,
                );
                ui.heading(format!(
                    "Nuflow - EPUB Optimizer v{}",
                    env!("CARGO_PKG_VERSION")
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(icon_button(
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
                        .add(icon_button(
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
            ui.label(tr.subtitle);

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !self.busy,
                        icon_button(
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
                        icon_button(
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
                }
                ui.label(format!("{} {}", self.files.len(), tr.queued_suffix));
            });

            if !self.files.is_empty() {
                let mut remove_idx = None;
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(96.).show(ui, |ui| {
                        for (idx, p) in self.files.iter().enumerate() {
                            ui.horizontal(|ui| {
                                draw_icon(
                                    ui,
                                    self.icons.as_ref().map(|i| &i.book),
                                    14.0,
                                    !self.busy,
                                );
                                let name = p
                                    .file_name()
                                    .map(|s| s.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| "book.epub".into());
                                ui.label(name).on_hover_text(p.display().to_string());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add_enabled(!self.busy, egui::Button::new("×").small())
                                            .on_hover_text(tr.tooltip_remove_queue)
                                            .clicked()
                                        {
                                            remove_idx = Some(idx);
                                        }
                                    },
                                );
                            });
                        }
                    });
                });
                if let Some(idx) = remove_idx {
                    self.files.remove(idx);
                }
            }

            ui.separator();
            ui.add_enabled_ui(!self.busy, |ui| {
                ui.horizontal(|ui| {
                    draw_icon(
                        ui,
                        self.icons.as_ref().map(|i| &i.image_converter),
                        15.0,
                        !self.busy,
                    );
                    ui.label(tr.label_output_format);
                    egui::Frame::group(ui.style())
                        .inner_margin(egui::Margin::symmetric(6.0, 3.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.selectable_value(&mut self.format, OutputFormat::Webp, "WebP")
                                    .on_hover_text(tr.tooltip_format_webp);
                                ui.selectable_value(&mut self.format, OutputFormat::Jpeg, "JPEG")
                                    .on_hover_text(tr.tooltip_format_jpeg);
                                ui.selectable_value(&mut self.format, OutputFormat::Png, "PNG")
                                    .on_hover_text(tr.tooltip_format_png);
                            });
                        });
                });

                if self.format == OutputFormat::Webp {
                    ui.checkbox(&mut self.lossless, tr.chk_lossless_webp)
                        .on_hover_text(tr.tooltip_lossless_webp);
                }

                let quality_enabled = match self.format {
                    OutputFormat::Webp => !self.lossless,
                    OutputFormat::Jpeg => true,
                    OutputFormat::Png => false,
                };
                let quality_label = match self.format {
                    OutputFormat::Webp => tr.label_quality_webp,
                    OutputFormat::Jpeg => tr.label_quality_jpeg,
                    OutputFormat::Png => tr.label_quality_png,
                };
                ui.add_enabled(
                    quality_enabled,
                    egui::Slider::new(&mut self.quality, 1.0..=100.0).text(quality_label),
                )
                .on_hover_text(tr.tooltip_quality)
                .on_disabled_hover_text(tr.tooltip_quality);

                let dim_result =
                    types::validate_dimensions_localized(&self.width, &self.height, tr);
                ui.horizontal(|ui| {
                    draw_icon(
                        ui,
                        self.icons.as_ref().map(|i| &i.image_resizer),
                        15.0,
                        !self.busy,
                    );
                    ui.checkbox(&mut self.resize, tr.chk_resize)
                        .on_hover_text(tr.tooltip_resize);
                });
                ui.horizontal(|ui| {
                    ui.label(tr.label_max_width)
                        .on_hover_text(tr.tooltip_dimensions);
                    ui.add_enabled(
                        self.resize,
                        egui::TextEdit::singleline(&mut self.width).desired_width(65.),
                    )
                    .on_hover_text(tr.tooltip_dimensions)
                    .on_disabled_hover_text(tr.tooltip_dimensions);
                    ui.label(tr.label_max_height)
                        .on_hover_text(tr.tooltip_dimensions);
                    ui.add_enabled(
                        self.resize,
                        egui::TextEdit::singleline(&mut self.height).desired_width(65.),
                    )
                    .on_hover_text(tr.tooltip_dimensions)
                    .on_disabled_hover_text(tr.tooltip_dimensions);
                    ui.label(tr.unit_px);
                    if ui
                        .add_enabled(self.resize, egui::Button::new(tr.btn_use_default).small())
                        .on_hover_text(tr.tooltip_use_default)
                        .on_disabled_hover_text(tr.tooltip_use_default)
                        .clicked()
                    {
                        self.width = self.default_width.to_string();
                        self.height = self.default_height.to_string();
                    }
                });
                if let (true, Err(err)) = (self.resize, &dim_result) {
                    ui.colored_label(egui::Color32::from_rgb(220, 38, 38), err);
                }
                ui.horizontal(|ui| {
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.fonts), 15.0, !self.busy);
                    ui.checkbox(&mut self.remove_fonts, tr.chk_remove_fonts)
                        .on_hover_text(tr.tooltip_remove_fonts);
                });
                ui.small(tr.note_standard_cleanup);

                ui.separator();
                ui.heading(tr.heading_experimental);
                ui.horizontal(|ui| {
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.layout), 15.0, !self.busy);
                    ui.checkbox(&mut self.drop_layout, tr.chk_drop_layout)
                        .on_hover_text(tr.tooltip_drop_layout);
                });
                ui.checkbox(&mut self.repair, tr.chk_repair_html)
                    .on_hover_text(tr.tooltip_repair_html);
                ui.horizontal(|ui| {
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.clean), 15.0, !self.busy);
                    ui.checkbox(&mut self.clean, tr.chk_clean_text)
                        .on_hover_text(tr.tooltip_clean_text);
                });
                ui.indent("text_cleanup_categories", |ui| {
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
                ui.checkbox(&mut self.duplicates, tr.chk_duplicates)
                    .on_hover_text(tr.tooltip_duplicates);
                ui.checkbox(&mut self.unused, tr.chk_unused)
                    .on_hover_text(tr.tooltip_unused);
                ui.checkbox(&mut self.grayscale, tr.chk_grayscale)
                    .on_hover_text(tr.tooltip_grayscale);
                ui.small(tr.note_experimental_warning);

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .add(icon_button(
                            self.icons.as_ref().map(|i| &i.folder),
                            tr.btn_select_output,
                            ui,
                            !self.busy,
                        ))
                        .on_hover_text(tr.tooltip_select_output)
                        .clicked()
                    {
                        if let Some(p) = rfd::FileDialog::new().pick_folder() {
                            self.output = Some(p);
                        }
                    }
                    ui.label(
                        self.output
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|| tr.label_no_output_folder.into()),
                    );
                });
            });

            let limits = if self.resize {
                types::validate_dimensions_localized(&self.width, &self.height, tr).ok()
            } else {
                None
            };
            let ready = !self.busy && !self.files.is_empty() && (!self.resize || limits.is_some());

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

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        ready,
                        icon_button(
                            self.icons.as_ref().map(|i| &i.preview),
                            tr.btn_preview,
                            ui,
                            ready,
                        ),
                    )
                    .on_hover_text(tr.tooltip_preview)
                    .on_disabled_hover_text(tr.tooltip_preview)
                    .clicked()
                {
                    self.start_preview(settings);
                }
                let convert_ready = ready && self.output.is_some();
                if ui
                    .add_enabled(
                        convert_ready,
                        icon_button(
                            self.icons.as_ref().map(|i| &i.compress),
                            tr.btn_convert,
                            ui,
                            convert_ready,
                        ),
                    )
                    .on_hover_text(tr.tooltip_convert)
                    .on_disabled_hover_text(tr.tooltip_convert)
                    .clicked()
                {
                    if let Some(dir) = self.output.clone() {
                        self.start_convert(settings, dir);
                    }
                }
                if self.busy {
                    ui.spinner();
                    ui.label(tr.label_processing);
                }
            });

            ui.separator();
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for line in &self.log {
                        match line.kind {
                            LogKind::Success => {
                                ui.colored_label(egui::Color32::from_rgb(22, 163, 74), &line.text);
                            }
                            LogKind::Error => {
                                ui.colored_label(egui::Color32::from_rgb(220, 38, 38), &line.text);
                            }
                            LogKind::Info => {
                                ui.label(&line.text);
                            }
                        }
                    }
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
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([840., 760.])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Nuflow - EPUB Optimizer",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
