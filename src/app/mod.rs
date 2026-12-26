mod console;
mod dialogs;
mod flags;
mod options;
mod queue;
mod theme;
mod worker;

pub use console::{
    build_log_layout_job, display_file_name, format_compact_log_lines_localized, format_full_log,
    format_summary_log_line_localized, log_line_color, LogKind, LogLine,
};
pub use dialogs::{made_with_layout_job, ABOUT_HEART_COLOR};
pub use theme::{eink_visuals, load_app_icon_data, DEFAULT_APP_ICON_BYTES};
pub use worker::{
    format_error_localized, spawn_batch_worker, spawn_batch_worker_cancellable, BatchMode,
    WorkerEvent,
};

#[cfg(target_os = "macos")]
use crate::menu;
use crate::{
    i18n,
    types::{self, OutputFormat, Settings},
};
use eframe::egui;
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::mpsc::{Receiver, TryRecvError},
};
use theme::{
    apply_app_icon, eink_card_frame, load_icon_texture, primary_icon_button, render_app_icon,
    secondary_icon_button, AppIcons,
};

const MAX_LOG_LINES: usize = 2000;

pub struct App {
    pub files: Vec<PathBuf>,
    output: Option<PathBuf>,
    log: Vec<LogLine>,
    log_text_cache: String,
    log_dirty: bool,
    rx: Option<Receiver<WorkerEvent>>,
    busy: bool,
    format: OutputFormat,
    quality: f32,
    lossless: bool,
    pub width: String,
    pub height: String,
    pub main_user_defined: bool,
    pub default_width: u32,
    pub default_height: u32,
    pub lang: i18n::Language,
    remove_fonts: bool,
    drop_layout: bool,
    remove_unused_css: bool,
    repair: bool,
    clean: bool,
    categories: types::CleanCategories,
    strip_alt: bool,
    cancel: types::CancelToken,
    progress: Option<(usize, usize)>,
    duplicates: bool,
    unused: bool,
    grayscale: bool,
    show_about: bool,
    show_settings: bool,
    pub settings_width: String,
    pub settings_height: String,
    pub settings_user_defined: bool,
    pub settings_lang: i18n::Language,
    pub settings_theme: types::AppTheme,
    pub settings_append_format_suffix: bool,
    pub settings_status: Option<(bool, String)>,
    pub theme: types::AppTheme,
    pub append_format_suffix: bool,
    icons: Option<AppIcons>,
    app_icon_texture: Option<egui::TextureHandle>,
    #[cfg(target_os = "macos")]
    native_menu: Option<menu::NativeMenu>,
}

impl Default for App {
    fn default() -> Self {
        let prefs = types::load_saved_prefs();
        let lang = prefs.language.unwrap_or_else(i18n::detect_system_language);
        Self::with_prefs(prefs, lang)
    }
}

impl App {
    pub fn with_prefs(prefs: types::AppPrefs, lang: i18n::Language) -> Self {
        let theme = prefs.theme.unwrap_or_default();
        let is_user_defined = types::match_reader_preset(
            &prefs.default_width.to_string(),
            &prefs.default_height.to_string(),
        )
        .is_none();
        Self {
            files: vec![],
            output: None,
            log: vec![],
            log_text_cache: String::new(),
            log_dirty: false,
            rx: None,
            busy: false,
            format: OutputFormat::Jpeg,
            quality: 80.,
            lossless: false,
            width: prefs.default_width.to_string(),
            height: prefs.default_height.to_string(),
            main_user_defined: is_user_defined,
            default_width: prefs.default_width,
            default_height: prefs.default_height,
            lang,
            remove_fonts: true,
            drop_layout: false,
            remove_unused_css: false,
            repair: false,
            clean: false,
            categories: types::CleanCategories::ALL,
            strip_alt: false,
            cancel: types::CancelToken::new(),
            progress: None,
            duplicates: false,
            unused: false,
            grayscale: false,
            show_about: false,
            show_settings: false,
            settings_width: prefs.default_width.to_string(),
            settings_height: prefs.default_height.to_string(),
            settings_user_defined: is_user_defined,
            settings_lang: lang,
            settings_theme: theme,
            settings_append_format_suffix: prefs.append_format_suffix,
            settings_status: None,
            theme,
            append_format_suffix: prefs.append_format_suffix,
            icons: None,
            app_icon_texture: None,
            #[cfg(target_os = "macos")]
            native_menu: None,
        }
    }

    pub fn detect_output_collisions(&self, settings: &Settings) -> Vec<(String, Vec<PathBuf>)> {
        // Group by case/NFC-folded key so `Book.epub` and `book.epub` (or NFC/NFD
        // spellings) are reported as colliding on case-insensitive filesystems;
        // the first-seen spelling is kept for display.
        let mut by_name: BTreeMap<String, (String, Vec<PathBuf>)> = BTreeMap::new();
        for path in &self.files {
            let out_name = crate::pipeline::output_filename(path, *settings);
            by_name
                .entry(types::collision_key(&out_name))
                .or_insert_with(|| (out_name, Vec::new()))
                .1
                .push(path.clone());
        }
        by_name
            .into_values()
            .filter(|(_, paths)| paths.len() > 1)
            .collect()
    }

    pub fn attach_worker(&mut self, rx: Receiver<WorkerEvent>) {
        self.busy = true;
        self.progress = None;
        self.rx = Some(rx);
    }

    pub fn is_busy(&self) -> bool {
        self.busy
    }

    pub fn progress(&self) -> Option<(usize, usize)> {
        self.progress
    }

    pub fn log_lines(&self) -> &[LogLine] {
        &self.log
    }

    pub fn poll_worker_events(&mut self) {
        let mut new_logs = Vec::new();
        let mut finished = false;
        let mut disconnected_early = false;
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(WorkerEvent::Log(line)) => new_logs.push(line),
                    Ok(WorkerEvent::Progress { done, total, .. }) => {
                        self.progress = Some((done, total));
                    }
                    Ok(WorkerEvent::Done) => {
                        finished = true;
                        break;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected_early = true;
                        break;
                    }
                }
            }
        }
        for line in new_logs {
            self.push_log(line);
        }
        if finished {
            self.busy = false;
            self.progress = None;
            self.rx = None;
        } else if disconnected_early {
            let tr = self.lang.tr();
            self.push_log(LogLine {
                kind: LogKind::Error,
                text: format!("✗ {} ({})", tr.log_failed, self.lang.msg_worker_stopped()),
                bold_range: None,
            });
            self.busy = false;
            self.progress = None;
            self.rx = None;
        }
    }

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
        mono.push("unicode".into());

        cc.egui_ctx.set_fonts(fonts);
        // NF-11: keyboard zoom (Ctrl +/-/0) explicitly enabled.
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = true);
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
            // NF-11: minimum interactive target height 24px (WCAG 2.5.8).
            style.spacing.interact_size.y = style.spacing.interact_size.y.max(24.0);
            style.spacing.scroll.floating = false;
            style.spacing.scroll.bar_width = 10.0;
        });

        let app_icon_texture = Some(load_icon_texture(
            &cc.egui_ctx,
            "app_icon_default",
            DEFAULT_APP_ICON_BYTES,
        ));

        // App implements Drop, so struct-update syntax cannot move out of
        // Self::default(); assign the overridden fields instead.
        let mut app = Self::default();
        app.icons = Some(AppIcons::load(&cc.egui_ctx));
        app.app_icon_texture = app_icon_texture;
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

    pub(super) fn clear_log(&mut self) {
        self.log.clear();
        self.log_text_cache.clear();
        self.log_dirty = false;
    }

    fn push_log(&mut self, line: LogLine) {
        if self.log.len() >= MAX_LOG_LINES {
            let drop_count = self.log.len() + 1 - MAX_LOG_LINES;
            self.log.drain(..drop_count);
        }
        self.log.push(line);
        self.log_dirty = true;
    }

    fn sync_log_cache(&mut self) {
        if self.log_dirty {
            self.log_text_cache = format_full_log(&self.log);
            self.log_dirty = false;
        }
    }

    fn build_settings(&self, limits: Option<(u32, u32)>) -> Settings {
        Settings {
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
            strip_alt: self.strip_alt,
            duplicates: self.duplicates,
            unused: self.unused,
            grayscale: self.grayscale,
            append_format_suffix: self.append_format_suffix,
        }
    }

    fn start_batch(&mut self, settings: Settings, mode: BatchMode) {
        self.busy = true;
        self.clear_log();
        if matches!(mode, BatchMode::Convert(_)) {
            for (out_name, paths) in self.detect_output_collisions(&settings) {
                self.push_log(LogLine {
                    kind: LogKind::Info,
                    text: format!(
                        "⚠ {}",
                        self.lang
                            .format_duplicate_output_warning(&out_name, paths.len())
                    ),
                    bold_range: None,
                });
            }
        }
        self.cancel = types::CancelToken::new();
        self.progress = Some((0, self.files.len()));
        self.rx = Some(spawn_batch_worker_cancellable(
            self.files.clone(),
            settings,
            self.lang,
            mode,
            self.cancel.clone(),
        ));
    }

    pub fn open_settings(&mut self) {
        self.settings_width = self.default_width.to_string();
        self.settings_height = self.default_height.to_string();
        self.settings_user_defined =
            types::match_reader_preset(&self.settings_width, &self.settings_height).is_none();
        self.settings_lang = self.lang;
        self.settings_theme = self.theme;
        self.settings_append_format_suffix = self.append_format_suffix;
        self.settings_status = None;
        self.show_settings = true;
    }

    pub fn apply_and_save_settings(
        &mut self,
        path_override: Option<&std::path::Path>,
        lang_override: Option<i18n::Language>,
        theme_override: Option<types::AppTheme>,
    ) {
        let active_tr = lang_override.unwrap_or(self.lang).tr();
        let target_theme = theme_override.unwrap_or(self.settings_theme);
        let res = match path_override {
            Some(path) => types::save_prefs_to(
                path,
                &self.settings_width,
                &self.settings_height,
                lang_override,
                Some(target_theme),
                self.settings_append_format_suffix,
                active_tr,
            ),
            None => types::save_prefs(
                &self.settings_width,
                &self.settings_height,
                lang_override,
                Some(target_theme),
                self.settings_append_format_suffix,
                active_tr,
            ),
        };
        match res {
            Ok(prefs) => {
                self.default_width = prefs.default_width;
                self.default_height = prefs.default_height;
                self.width = prefs.default_width.to_string();
                self.height = prefs.default_height.to_string();
                let is_user_defined =
                    types::match_reader_preset(&self.width, &self.height).is_none();
                self.main_user_defined = is_user_defined;
                self.settings_user_defined = is_user_defined;
                let resolved_lang = prefs.language.unwrap_or_else(i18n::detect_system_language);
                self.lang = resolved_lang;
                self.settings_lang = resolved_lang;
                let resolved_theme = prefs.theme.unwrap_or_default();
                self.theme = resolved_theme;
                self.settings_theme = resolved_theme;
                self.append_format_suffix = prefs.append_format_suffix;
                self.settings_append_format_suffix = prefs.append_format_suffix;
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

impl Drop for App {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.cancel.cancel();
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

        if !self.busy {
            let dropped: Vec<PathBuf> = ctx.input(|i| {
                if i.raw.dropped_files.is_empty() {
                    Vec::new()
                } else {
                    i.raw
                        .dropped_files
                        .iter()
                        .map(|f| f.path().to_path_buf())
                        .collect()
                }
            });
            if !dropped.is_empty() {
                self.add(dropped);
            }
        }

        self.poll_worker_events();

        let tr = self.lang.tr();

        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                render_app_icon(ui, self.app_icon_texture.as_ref(), 24.0, true);
                let app_title = format!("Nuflow - EPUB Optimizer v{}", env!("CARGO_PKG_VERSION"));
                ui.add(egui::Label::new(
                    egui::RichText::new(app_title)
                        .family(egui::FontFamily::Name("BitterBold".into()))
                        .size(16.0),
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // NF-11: visible zoom controls (keyboard zoom also enabled).
                    if ui
                        .add(egui::Button::new("A+").min_size(egui::vec2(24.0, 24.0)))
                        .on_hover_text(self.lang.tooltip_zoom())
                        .clicked()
                    {
                        ctx.set_zoom_factor((ctx.zoom_factor() * 1.1).clamp(0.7, 2.0));
                    }
                    if ui
                        .add(egui::Button::new("A-").min_size(egui::vec2(24.0, 24.0)))
                        .on_hover_text(self.lang.tooltip_zoom())
                        .clicked()
                    {
                        ctx.set_zoom_factor((ctx.zoom_factor() / 1.1).clamp(0.7, 2.0));
                    }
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

            self.render_queue_card(ui, ctx);

            ui.add_space(6.0);
            let dim_result = types::validate_dimensions_localized(&self.width, &self.height, tr);
            let limits = dim_result.as_ref().ok().copied();
            let ready = !self.busy && !self.files.is_empty() && limits.is_some();
            let convert_ready = ready && self.output.is_some();

            self.render_options_columns(ui, &dim_result);

            ui.horizontal(|ui| {
                let (out_label, out_tooltip) = match &self.output {
                    Some(p) => {
                        let full = p.display().to_string();
                        let display = truncate_output_label(&full, 44);
                        (display, format!("{}\n{full}", tr.tooltip_select_output))
                    }
                    None => (
                        tr.label_no_output_folder.to_string(),
                        tr.tooltip_select_output.to_string(),
                    ),
                };
                let folder_btn = secondary_icon_button(
                    self.icons.as_ref().map(|i| &i.folder),
                    &out_label,
                    ui,
                    !self.busy,
                );
                if ui
                    .add_enabled(!self.busy, folder_btn)
                    .on_hover_text(&out_tooltip)
                    .on_disabled_hover_text(&out_tooltip)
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
                            let settings = self.build_settings(limits);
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
                        let settings = self.build_settings(limits);
                        self.start_batch(settings, BatchMode::Preview);
                    }

                    if self.busy {
                        ui.spinner();
                        match self.progress {
                            Some((done, total)) => {
                                ui.label(format!("{} {done}/{total}", tr.label_processing));
                            }
                            None => {
                                ui.label(tr.label_processing);
                            }
                        }
                        if ui
                            .add(
                                egui::Button::new(self.lang.btn_cancel())
                                    .min_size(egui::vec2(72.0, 24.0)),
                            )
                            .on_hover_text(self.lang.log_cancelled())
                            .clicked()
                        {
                            self.cancel.cancel();
                        }
                    }
                });
            });

            self.sync_log_cache();

            ui.add_space(6.0);
            eink_card_frame(ui).show(ui, |ui| {
                ui.set_min_width(ui.available_width());

                let is_dark = self.theme.is_dark();
                let font_id = egui::FontId::new(12.0, egui::FontFamily::Proportional);
                let full_log = self.log_text_cache.as_str();
                let log_lines = &self.log;

                egui::ScrollArea::vertical()
                    .id_salt("console_log_scroll")
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        let mut log_slice: &str = full_log;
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

fn truncate_output_label(full: &str, max_chars: usize) -> String {
    let char_count = full.chars().count();
    if char_count <= max_chars || max_chars <= 3 {
        return full.to_owned();
    }
    let keep = max_chars - 1;
    let skip = char_count - keep;
    let suffix: String = full.chars().skip(skip).collect();
    format!("…{suffix}")
}

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("io.github.rustednewfie.nuflow-epub-optimizer")
            .with_inner_size([960., 800.])
            .with_min_inner_size([720., 560.])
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
