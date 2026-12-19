mod console;
mod dialogs;
mod flags;
mod theme;
mod worker;

pub use console::{
    build_log_layout_job, display_file_name, format_compact_log_lines,
    format_compact_log_lines_localized, format_full_log, format_summary_log_line,
    format_summary_log_line_localized, log_line_color, LogKind, LogLine,
};
pub use dialogs::{made_with_layout_job, ABOUT_HEART_COLOR};
pub use theme::{eink_visuals, load_app_icon_data, DEFAULT_APP_ICON_BYTES};

#[cfg(target_os = "macos")]
use crate::menu;
use crate::{
    i18n,
    types::{self, OutputFormat, Settings},
};
use eframe::egui;
use std::{path::PathBuf, sync::mpsc::Receiver};
use theme::{
    apply_app_icon, draw_icon, eink_card_frame, format_toggle_button, load_icon_texture,
    primary_icon_button, secondary_icon_button, AppIcons,
};
use worker::{spawn_batch_worker, BatchMode, WorkerEvent};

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
    remove_unused_css: bool,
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
    pub settings_status: Option<(bool, String)>,
    pub theme: types::AppTheme,
    icons: Option<AppIcons>,
    app_icon_texture: Option<egui::TextureHandle>,
    #[cfg(target_os = "macos")]
    native_menu: Option<menu::NativeMenu>,
}

impl Default for App {
    fn default() -> Self {
        let prefs = types::load_saved_prefs();
        let lang = prefs.language.unwrap_or_else(i18n::detect_system_language);
        let theme = prefs.theme.unwrap_or_default();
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
            remove_unused_css: false,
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
            settings_status: None,
            theme,
            icons: None,
            app_icon_texture: None,
            #[cfg(target_os = "macos")]
            native_menu: None,
        }
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "eink_bitter_regular".into(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../../assets/BitterPro-Regular.ttf"
            ))),
        );
        fonts.font_data.insert(
            "eink_bitter_bold".into(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../../assets/BitterPro-Bold.ttf"
            ))),
        );
        fonts.font_data.insert(
            "unicode".into(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../../assets/DejaVuSans.ttf"
            ))),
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
        cc.egui_ctx.all_styles_mut(|style| {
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

        let app_icon_texture = Some(load_icon_texture(
            &cc.egui_ctx,
            "app_icon_default",
            DEFAULT_APP_ICON_BYTES,
        ));

        #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
        let mut app = Self {
            icons: Some(AppIcons::load(&cc.egui_ctx)),
            app_icon_texture,
            ..Self::default()
        };
        cc.egui_ctx.set_visuals(eink_visuals(app.theme));
        apply_app_icon(&cc.egui_ctx);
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

    fn start_batch(&mut self, settings: Settings, mode: BatchMode) {
        self.busy = true;
        self.log.clear();
        self.rx = Some(spawn_batch_worker(
            self.files.clone(),
            settings,
            self.lang,
            mode,
        ));
    }

    pub fn open_settings(&mut self) {
        self.settings_width = self.default_width.to_string();
        self.settings_height = self.default_height.to_string();
        self.settings_lang = self.lang;
        self.settings_theme = self.theme;
        self.settings_status = None;
        self.show_settings = true;
    }

    pub fn apply_and_save_settings(
        &mut self,
        path_override: Option<&std::path::Path>,
        lang_override: Option<i18n::Language>,
        theme_override: Option<types::AppTheme>,
    ) {
        let active_tr = self.settings_lang.tr();
        let target_theme = theme_override.unwrap_or(self.settings_theme);
        let res = match path_override {
            Some(path) => types::save_prefs_to(
                path,
                &self.settings_width,
                &self.settings_height,
                lang_override,
                Some(target_theme),
                active_tr,
            ),
            None => types::save_prefs(
                &self.settings_width,
                &self.settings_height,
                lang_override,
                Some(target_theme),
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
                let tr = resolved_lang.tr();
                self.settings_status = Some((
                    true,
                    format!(
                        "{}: {} × {} {}, {}, {}",
                        tr.msg_saved_defaults,
                        prefs.default_width,
                        prefs.default_height,
                        tr.unit_px,
                        resolved_lang.native_name(),
                        resolved_theme.label(resolved_lang),
                    ),
                ));
            }
            Err(err) => {
                self.settings_status = Some((false, err));
            }
        }
    }

    pub(super) fn refresh_native_menu(&mut self, #[allow(unused_variables)] ctx: &egui::Context) {
        #[cfg(target_os = "macos")]
        {
            self.native_menu = menu::setup_macos_menu(ctx, self.lang.tr());
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();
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
                .map(|f| f.path().to_path_buf())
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

        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(handle) = self.app_icon_texture.as_ref() {
                    let ink = ui.visuals().widgets.noninteractive.fg_stroke.color;
                    egui::Frame::NONE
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
                ui.add(egui::Label::new(
                    egui::RichText::new(app_title)
                        .family(egui::FontFamily::Name("BitterBold".into()))
                        .size(16.0),
                ));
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
            egui::Frame::NONE
                .fill(queue_bg)
                .stroke(egui::Stroke::new(queue_stroke, queue_ink))
                .inner_margin(egui::Margin::symmetric(12, 9))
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
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add(egui::Label::new(
                                egui::RichText::new(format!(
                                    "{} {}",
                                    self.files.len(),
                                    tr.queued_suffix
                                ))
                                .family(egui::FontFamily::Name("BitterBold".into()))
                                .size(12.0),
                            ));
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
                                                .corner_radius(egui::CornerRadius::ZERO)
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
                remove_unused_css: self.remove_unused_css,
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

                        ui.horizontal(|ui| {
                            draw_icon(ui, self.icons.as_ref().map(|i| &i.sliders), 15.0);
                            ui.add(egui::Label::new(
                                egui::RichText::new(self.lang.section_standard_optimizations())
                                    .family(egui::FontFamily::Name("BitterBold".into()))
                                    .size(13.0),
                            ));
                        });
                        ui.add_space(6.0);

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

                        let quality_enabled = match self.format {
                            OutputFormat::Webp => !self.lossless,
                            OutputFormat::Jpeg => true,
                            OutputFormat::Png => false,
                        };
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(self.lang.label_max_size())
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
                                egui::RichText::new(format!(
                                    "{} · {}",
                                    tr.unit_px,
                                    self.lang.label_quality_short()
                                ))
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
                            ui.colored_label(
                                log_line_color(LogKind::Error, self.theme.is_dark()),
                                err,
                            );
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

                        ui.horizontal(|ui| {
                            draw_icon(ui, self.icons.as_ref().map(|i| &i.sparkles), 15.0);
                            ui.add(egui::Label::new(
                                egui::RichText::new(self.lang.section_experimental_features())
                                    .family(egui::FontFamily::Name("BitterBold".into()))
                                    .size(13.0),
                            ));
                        });
                        ui.add_space(6.0);

                        ui.checkbox(&mut self.drop_layout, tr.chk_drop_layout)
                            .on_hover_text(tr.tooltip_drop_layout);
                        ui.checkbox(
                            &mut self.remove_unused_css,
                            self.lang.chk_remove_unused_css(),
                        )
                        .on_hover_text(self.lang.tooltip_remove_unused_css());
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
                            self.start_batch(settings, BatchMode::Convert(dir));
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
                        self.start_batch(settings, BatchMode::Preview);
                    }

                    if self.busy {
                        ui.spinner();
                        ui.label(tr.label_processing);
                    }
                });
            });

            let full_log = format_full_log(&self.log);

            ui.add_space(6.0);
            eink_card_frame(ui).show(ui, |ui| {
                ui.set_min_width(ui.available_width());

                let is_dark = self.theme.is_dark();
                let font_id = egui::FontId::new(12.0, egui::FontFamily::Proportional);
                let log_lines = &self.log;

                egui::ScrollArea::vertical()
                    .id_salt("console_log_scroll")
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        let mut log_slice: &str = &full_log;
                        let mut layouter =
                            |ui: &egui::Ui, _text: &dyn egui::TextBuffer, wrap_width: f32| {
                                let job = build_log_layout_job(
                                    log_lines,
                                    font_id.clone(),
                                    wrap_width,
                                    is_dark,
                                );
                                ui.fonts_mut(|f| f.layout_job(job))
                            };
                        ui.add(
                            egui::TextEdit::multiline(&mut log_slice)
                                .id(egui::Id::unique("console_log_text"))
                                .frame(egui::Frame::NONE)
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
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960., 800.])
            .with_icon(load_app_icon_data())
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Nuflow - EPUB Optimizer",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
