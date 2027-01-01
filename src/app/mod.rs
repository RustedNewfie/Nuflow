mod console;
mod dialogs;
mod flags;
mod options;
mod queue;
mod theme;
mod worker;

pub use console::{
    build_log_layout_job, display_file_name, format_byte_size, format_byte_size_pair,
    format_compact_log_lines_localized, format_full_log, format_summary_log_line_localized,
    log_line_color, LogKind, LogLine,
};
pub use dialogs::{
    made_with_layout_job, made_with_layout_job_themed, ABOUT_HEART_COLOR, ABOUT_HEART_COLOR_DARK,
};
pub use theme::{eink_visuals, load_app_icon_data, DEFAULT_APP_ICON_BYTES};
pub use worker::{
    format_error_localized, spawn_batch_worker, spawn_batch_worker_cancellable,
    spawn_batch_worker_with_repaint, BatchMode, RepaintCallback, WorkerEvent,
};

#[cfg(target_os = "macos")]
use crate::menu;
use crate::{
    i18n,
    types::{self, OutputFormat, Settings},
};
use eframe::egui;
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, TryRecvError},
        Arc,
    },
};
use theme::{
    apply_app_icon, eink_hairline_divider, eink_muted_text_color, eink_option_card_frame,
    eink_solid_divider, load_app_icon_texture, render_app_icon, secondary_icon_button,
    show_action_primary_button, show_action_secondary_button, show_console_button, AppIcons,
    MiniIcon,
};

const MAX_LOG_LINES: usize = 2000;
/// NF2-07: hard queue cap so a huge folder drop cannot grow state without
/// bound; excess files are reported as skipped.
pub const MAX_QUEUE_FILES: usize = 10_000;
/// NF2-07: folder scan cap per add call (entries examined).
const MAX_FOLDER_SCAN_ENTRIES: usize = 20_000;
/// NF2-07: worker events drained per frame, so a log burst cannot stall UI.
const MAX_EVENTS_PER_FRAME: usize = 256;
const MAX_DEFERRED_PATHS: usize = 500;

/// Cached duplicate-output collision groups keyed by queue revision, format and suffix flag.
type CollisionCache = Option<(u64, OutputFormat, bool, Vec<(String, Vec<PathBuf>)>)>;
type LogGalleyCache = Option<(u64, u32, bool, u32, Arc<egui::Galley>)>;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct AddReport {
    pub added: usize,
    pub skipped_unsupported: usize,
    pub skipped_duplicate: usize,
    /// NF2-07: files refused because the queue is at `MAX_QUEUE_FILES`.
    pub skipped_over_cap: usize,
}

pub struct App {
    pub files: Vec<PathBuf>,
    pub file_keys: HashSet<PathBuf>,
    pub file_sizes: HashMap<PathBuf, Option<u64>>,
    queue_rev: u64,
    collision_cache: CollisionCache,
    confirm_clear_queue: bool,
    show_collision_details: bool,
    deferred_paths: Vec<PathBuf>,
    output: Option<PathBuf>,
    log: VecDeque<LogLine>,
    log_text_cache: String,
    log_dirty: bool,
    log_rev: u64,
    log_galley_cache: LogGalleyCache,
    log_truncated_count: usize,
    log_copied_until: Option<std::time::Instant>,
    rx: Option<Receiver<WorkerEvent>>,
    worker_handle: Option<std::thread::JoinHandle<()>>,
    reaping_workers: Vec<std::thread::JoinHandle<()>>,
    worker_completed: Option<Arc<AtomicBool>>,
    busy: bool,
    cancelling: bool,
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
    current_file: Option<String>,
    duplicates: bool,
    unused: bool,
    grayscale: bool,
    show_about: bool,
    show_settings: bool,
    confirm_reset_defaults: bool,
    pub settings_width: String,
    pub settings_height: String,
    pub settings_user_defined: bool,
    pub settings_lang: i18n::Language,
    /// True when `lang` is an explicit user pick (persisted); false = OS auto-detection.
    pub lang_explicit: bool,
    pub settings_lang_explicit: bool,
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
        let (prefs, prefs_warning) = types::load_saved_prefs_with_warning();
        let lang = prefs.language.unwrap_or_else(i18n::detect_system_language);
        let mut app = Self::with_prefs(prefs, lang);
        if let Some(msg) = prefs_warning {
            app.push_log(LogLine {
                kind: LogKind::Warning,
                text: format!("⚠ {msg}"),
                bold_range: None,
            });
        }
        app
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
            file_keys: HashSet::new(),
            file_sizes: HashMap::new(),
            queue_rev: 0,
            collision_cache: None,
            confirm_clear_queue: false,
            show_collision_details: false,
            deferred_paths: Vec::new(),
            output: None,
            log: VecDeque::new(),
            log_text_cache: String::new(),
            log_dirty: false,
            log_rev: 0,
            log_galley_cache: None,
            log_truncated_count: 0,
            log_copied_until: None,
            rx: None,
            worker_handle: None,
            reaping_workers: Vec::new(),
            worker_completed: None,
            busy: false,
            cancelling: false,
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
            current_file: None,
            duplicates: false,
            unused: false,
            grayscale: false,
            show_about: false,
            show_settings: false,
            confirm_reset_defaults: false,
            settings_width: prefs.default_width.to_string(),
            settings_height: prefs.default_height.to_string(),
            settings_user_defined: is_user_defined,
            settings_lang: lang,
            lang_explicit: prefs.language.is_some(),
            settings_lang_explicit: prefs.language.is_some(),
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

    fn ensure_collision_cache(&mut self, settings: &Settings) -> usize {
        let key_rev = self.queue_rev;
        let key_fmt = settings.format;
        let key_suffix = settings.append_format_suffix;
        let cache_hit = matches!(
            &self.collision_cache,
            Some((rev, fmt, suf, _)) if *rev == key_rev && *fmt == key_fmt && *suf == key_suffix
        );
        if !cache_hit {
            let computed = self.detect_output_collisions(settings);
            self.collision_cache = Some((key_rev, key_fmt, key_suffix, computed));
        }
        match &self.collision_cache {
            Some((_, _, _, list)) => list.len(),
            None => 0,
        }
    }

    pub fn cached_output_collisions(&mut self, settings: &Settings) -> Vec<(String, Vec<PathBuf>)> {
        let _ = self.ensure_collision_cache(settings);
        match &self.collision_cache {
            Some((_, _, _, list)) if !list.is_empty() => list.clone(),
            _ => Vec::new(),
        }
    }

    fn format_collision_tip(&self) -> String {
        let Some((_, _, _, list)) = &self.collision_cache else {
            return String::new();
        };
        list.iter()
            .map(|(out_name, paths)| {
                self.lang
                    .format_duplicate_output_warning(out_name, paths.len())
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn normalize_queue_key(path: &Path) -> PathBuf {
        std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    }

    fn reap_finished_workers(&mut self) {
        if self.reaping_workers.is_empty() {
            return;
        }
        let mut still_running = Vec::new();
        for handle in self.reaping_workers.drain(..) {
            if handle.is_finished() {
                let _ = handle.join();
            } else {
                still_running.push(handle);
            }
        }
        self.reaping_workers = still_running;
    }

    fn park_worker_handle(&mut self, handle: std::thread::JoinHandle<()>) {
        if handle.is_finished() {
            let _ = handle.join();
        } else {
            self.reaping_workers.push(handle);
        }
    }

    fn finish_worker_cleanup(&mut self) {
        self.busy = false;
        self.cancelling = false;
        self.progress = None;
        self.current_file = None;
        self.rx = None;
        self.worker_completed = None;
        if let Some(handle) = self.worker_handle.take() {
            self.park_worker_handle(handle);
        }
        self.reap_finished_workers();
    }

    fn retire_active_worker(&mut self) {
        self.cancel.cancel();
        self.rx = None;
        self.worker_completed = None;
        if let Some(handle) = self.worker_handle.take() {
            self.park_worker_handle(handle);
        }
        self.reap_finished_workers();
    }

    /// NF2-06: never join the worker on the UI thread. Cancellation is
    /// cooperative between stages, so a single decode/encode/deflate can
    /// still be running; park the handles on a detached reaper thread that
    /// joins them off-thread. The window closes promptly and no zombie
    /// thread is left unjoined.
    fn join_worker(&mut self) {
        self.cancel.cancel();
        self.rx = None;
        self.worker_completed = None;
        let mut handles: Vec<std::thread::JoinHandle<()>> =
            std::mem::take(&mut self.reaping_workers);
        if let Some(handle) = self.worker_handle.take() {
            handles.push(handle);
        }
        let pending: Vec<_> = handles.into_iter().filter(|h| !h.is_finished()).collect();
        if !pending.is_empty() {
            let _ = std::thread::Builder::new()
                .name("nuflow-worker-reaper".into())
                .spawn(move || {
                    for handle in pending {
                        let _ = handle.join();
                    }
                });
        }
    }

    pub fn attach_worker(&mut self, rx: Receiver<WorkerEvent>) {
        self.retire_active_worker();
        self.cancel = types::CancelToken::new();
        self.busy = true;
        self.cancelling = false;
        self.progress = None;
        self.current_file = None;
        self.rx = Some(rx);
    }

    pub fn is_busy(&self) -> bool {
        self.busy
    }

    pub fn is_cancelling(&self) -> bool {
        self.cancelling
    }

    pub fn progress(&self) -> Option<(usize, usize)> {
        self.progress
    }

    pub fn current_file(&self) -> Option<&str> {
        self.current_file.as_deref()
    }

    pub fn has_unsaved_settings(&self) -> bool {
        let width_diff = match self.settings_width.trim().parse::<u32>() {
            Ok(v) => v != self.default_width,
            Err(_) => self.settings_width != self.default_width.to_string(),
        };
        let height_diff = match self.settings_height.trim().parse::<u32>() {
            Ok(v) => v != self.default_height,
            Err(_) => self.settings_height != self.default_height.to_string(),
        };
        width_diff
            || height_diff
            || self.settings_lang != self.lang
            || self.settings_lang_explicit != self.lang_explicit
            || self.settings_theme != self.theme
            || self.settings_append_format_suffix != self.append_format_suffix
    }

    pub fn can_save_settings(&self) -> bool {
        types::validate_dimensions_localized(
            &self.settings_width,
            &self.settings_height,
            self.lang.tr(),
        )
        .is_ok()
    }

    pub fn request_cancel(&mut self) {
        if self.busy && !self.cancelling {
            self.cancelling = true;
            self.cancel.cancel();
        }
    }

    pub fn log_lines(&self) -> &VecDeque<LogLine> {
        &self.log
    }

    pub fn log_truncated_count(&self) -> usize {
        self.log_truncated_count
    }

    pub fn poll_worker_events(&mut self) {
        self.reap_finished_workers();
        let mut new_logs = Vec::new();
        let mut finished = false;
        let mut disconnected_early = false;
        if let Some(rx) = &self.rx {
            // NF2-07: bound per-frame drain; remainder is handled next frame
            // (the channel is bounded, so the worker backpressures safely).
            for _ in 0..MAX_EVENTS_PER_FRAME {
                match rx.try_recv() {
                    Ok(WorkerEvent::Log(line)) => new_logs.push(line),
                    Ok(WorkerEvent::Progress { done, total, file }) => {
                        self.progress = Some((done, total));
                        self.current_file = (!file.is_empty()).then_some(file);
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
            self.finish_worker_cleanup();
        } else if disconnected_early {
            let completed_cleanly = self
                .worker_completed
                .as_ref()
                .is_some_and(|c| c.load(Ordering::Acquire));
            if !completed_cleanly {
                let tr = self.lang.tr();
                self.push_log(LogLine {
                    kind: LogKind::Error,
                    text: format!("✗ {} ({})", tr.log_failed, self.lang.msg_worker_stopped()),
                    bold_range: None,
                });
            }
            self.finish_worker_cleanup();
        }
    }

    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        #[cfg(target_os = "macos")]
        {
            // Re-register after NSApp launch: AppKit installs its own
            // kAEOpenDocuments handler during launch, overwriting the one
            // registered in main() before run_native, which made Finder
            // show "cannot open files in the EPUB publication format".
            crate::macos_open::install();
            crate::macos_open::set_repaint_ctx(cc.egui_ctx.clone());
        }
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
        // Match Nufolio: DejaVu Sans leads the monospace family (not egui's
        // bundled Hack), so mono text renders identically across the apps.
        mono.insert(0, "unicode".into());

        cc.egui_ctx.set_fonts(fonts);
        // Disable font/UI scaling shortcuts (fixed 1:1 E-Ink layout).
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        cc.egui_ctx.all_styles_mut(|style| {
            // Shared companion-app typography (Nufolio is the reference): the
            // same BitterPro/DejaVu font files, with egui's default text-style
            // sizes in the regular Proportional family — headings are regular
            // BitterPro at 18pt, not bold. Kept explicit so an egui default
            // change cannot silently drift Nuflow away from Nufolio/Nuframe.
            style.text_styles.insert(
                egui::TextStyle::Heading,
                egui::FontId::new(18.0, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Body,
                egui::FontId::new(13.0, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Button,
                egui::FontId::new(13.0, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Small,
                egui::FontId::new(9.0, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Monospace,
                egui::FontId::new(13.0, egui::FontFamily::Monospace),
            );
            // NF-11: minimum interactive target height 24px (WCAG 2.5.8).
            style.spacing.interact_size.y = style.spacing.interact_size.y.max(24.0);
            style.spacing.scroll.floating = false;
            style.spacing.scroll.bar_width = 10.0;
        });

        let app_icon_texture = Some(load_app_icon_texture(&cc.egui_ctx));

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
        let _ = self.add_with_report(paths);
    }

    /// Filter and enqueue valid `.epub` file paths from CLI arguments (ignoring options).
    pub fn queue_cli_files<I, S>(&mut self, args: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<PathBuf>,
    {
        let paths: Vec<PathBuf> = args
            .into_iter()
            .map(Into::into)
            .filter(|path| {
                !path.to_string_lossy().starts_with('-')
                    && path.is_file()
                    && path
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("epub"))
            })
            .collect();
        if !paths.is_empty() {
            let report = self.add_with_report(paths);
            self.log_add_report(report);
        }
    }

    /// Queue EPUB paths passed on the command line (Windows "Open With"
    /// launches `nuflow-epub-optimizer.exe "%1"`). Called once at startup.
    pub fn queue_argv_files(&mut self) {
        self.queue_cli_files(std::env::args_os().skip(1));
    }

    pub fn add_with_report(&mut self, paths: Vec<PathBuf>) -> AddReport {
        let mut report = AddReport::default();
        let mut unreadable_dirs: Vec<String> = Vec::new();
        let mut enqueue_file = |f: PathBuf| {
            let key = Self::normalize_queue_key(&f);
            if self.file_keys.contains(&key) {
                report.skipped_duplicate += 1;
            } else if self.files.len() >= MAX_QUEUE_FILES {
                report.skipped_over_cap += 1;
            } else {
                let size = std::fs::metadata(&f).ok().map(|m| m.len());
                self.file_sizes.insert(f.clone(), size);
                self.file_keys.insert(key);
                self.files.push(f);
                report.added += 1;
            }
        };
        for p in paths {
            if p.is_dir() {
                // Non-recursive by design: a dropped folder adds its immediate EPUB files.
                match std::fs::read_dir(&p) {
                    Ok(items) => {
                        let mut entries: Vec<_> = items
                            .take(MAX_FOLDER_SCAN_ENTRIES)
                            .filter_map(|e| e.ok().map(|e| e.path()))
                            .collect();
                        entries.sort();
                        for f in entries {
                            if !f.is_file() {
                                continue;
                            }
                            if !f
                                .extension()
                                .is_some_and(|e| e.eq_ignore_ascii_case("epub"))
                            {
                                report.skipped_unsupported += 1;
                                continue;
                            }
                            enqueue_file(f);
                        }
                    }
                    Err(err) => {
                        report.skipped_unsupported += 1;
                        unreadable_dirs.push(format!("{}: {err}", p.display()));
                    }
                }
            } else if p.is_file()
                && p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("epub"))
            {
                enqueue_file(p);
            } else {
                report.skipped_unsupported += 1;
            }
        }
        for msg in unreadable_dirs {
            self.push_log(LogLine {
                kind: LogKind::Warning,
                text: format!("⚠ {msg}"),
                bold_range: None,
            });
        }
        if report.added > 0 {
            self.queue_rev = self.queue_rev.wrapping_add(1);
            self.confirm_clear_queue = false;
        }
        report
    }

    pub fn log_add_report(&mut self, report: AddReport) {
        if report.skipped_unsupported > 0
            || report.skipped_duplicate > 0
            || report.skipped_over_cap > 0
        {
            self.push_log(LogLine {
                kind: LogKind::Warning,
                text: format!(
                    "⚠ {}",
                    self.lang.format_add_skipped_warning(
                        report.skipped_unsupported + report.skipped_over_cap,
                        report.skipped_duplicate,
                    )
                ),
                bold_range: None,
            });
        }
    }

    pub fn clear_log(&mut self) {
        self.log.clear();
        self.log_text_cache.clear();
        self.log_dirty = false;
        self.log_rev = self.log_rev.wrapping_add(1);
        self.log_galley_cache = None;
        self.log_truncated_count = 0;
    }

    fn push_log(&mut self, line: LogLine) {
        // NF2-07: VecDeque pop_front is O(1); the old Vec drain shifted the
        // whole 2,000-line buffer on every line once at cap.
        while self.log.len() >= MAX_LOG_LINES {
            self.log.pop_front();
            self.log_truncated_count = self.log_truncated_count.saturating_add(1);
        }
        self.log.push_back(line);
        self.log_dirty = true;
        self.log_rev = self.log_rev.wrapping_add(1);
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

    fn start_batch_with_repaint(
        &mut self,
        settings: Settings,
        mode: BatchMode,
        on_event: Option<RepaintCallback>,
    ) {
        self.retire_active_worker();
        self.busy = true;
        self.cancelling = false;
        self.confirm_clear_queue = false;
        self.current_file = None;
        self.clear_log();
        if matches!(mode, BatchMode::Convert(_)) {
            for (out_name, paths) in self.detect_output_collisions(&settings) {
                self.push_log(LogLine {
                    kind: LogKind::Warning,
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
        let (rx, handle, completed) = worker::spawn_batch_worker_with_handle(
            self.files.clone(),
            settings,
            self.lang,
            mode,
            self.cancel.clone(),
            on_event,
        );
        self.rx = Some(rx);
        self.worker_handle = Some(handle);
        self.worker_completed = Some(completed);
    }

    pub fn open_settings(&mut self) {
        self.confirm_clear_queue = false;
        self.settings_width = self.default_width.to_string();
        self.settings_height = self.default_height.to_string();
        self.settings_user_defined =
            types::match_reader_preset(&self.settings_width, &self.settings_height).is_none();
        self.settings_lang = self.lang;
        self.settings_lang_explicit = self.lang_explicit;
        self.settings_theme = self.theme;
        self.settings_append_format_suffix = self.append_format_suffix;
        self.settings_status = None;
        self.confirm_reset_defaults = false;
        self.show_settings = true;
    }

    pub fn handle_menu_settings(&mut self) {
        if !self.show_settings {
            self.open_settings();
        }
    }

    pub fn handle_incoming_paths(&mut self, paths: Vec<PathBuf>, modal_open: bool) {
        if paths.is_empty() {
            return;
        }
        if self.busy {
            self.push_log(LogLine {
                kind: LogKind::Warning,
                text: format!("⚠ {}", self.lang.msg_drop_busy()),
                bold_range: None,
            });
        } else if modal_open {
            // Defer drops arriving while Settings/About is open instead of discarding them.
            let room = MAX_DEFERRED_PATHS.saturating_sub(self.deferred_paths.len());
            if room > 0 {
                self.deferred_paths.extend(paths.into_iter().take(room));
            }
        } else {
            let report = self.add_with_report(paths);
            self.log_add_report(report);
        }
    }

    pub fn flush_deferred_paths(&mut self, modal_open: bool) {
        if !modal_open && !self.busy && !self.deferred_paths.is_empty() {
            let pending = std::mem::take(&mut self.deferred_paths);
            let report = self.add_with_report(pending);
            self.log_add_report(report);
        }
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
                self.lang_explicit = prefs.language.is_some();
                self.settings_lang_explicit = self.lang_explicit;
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
        self.join_worker();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();
        #[cfg(target_os = "macos")]
        if let Some(menu) = &self.native_menu {
            for action in menu.poll_actions() {
                match action {
                    menu::MenuAction::About => {
                        self.confirm_clear_queue = false;
                        self.show_about = true;
                    }
                    menu::MenuAction::Settings => self.handle_menu_settings(),
                }
            }
        }

        let modal_open = self.show_about || self.show_settings;

        if !modal_open {
            if self.confirm_clear_queue && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.confirm_clear_queue = false;
            }
            #[cfg(not(target_os = "macos"))]
            let open_settings_shortcut =
                ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Comma));
            #[cfg(target_os = "macos")]
            let open_settings_shortcut = false;
            if open_settings_shortcut {
                self.handle_menu_settings();
            }

            if !self.busy && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::O)) {
                if let Some(v) = rfd::FileDialog::new()
                    .add_filter("EPUB", &["epub"])
                    .pick_files()
                {
                    let report = self.add_with_report(v);
                    self.log_add_report(report);
                }
            }
        }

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
            self.handle_incoming_paths(dropped, modal_open);
        }
        // EPUBs opened via Finder "Open With" arrive as an Apple Event
        // (macOS only); drain them even while busy/modal so pending paths
        // do not pile up silently and apply later.
        #[cfg(target_os = "macos")]
        {
            let opened = crate::macos_open::take_pending();
            if !opened.is_empty() {
                self.handle_incoming_paths(opened, modal_open);
            }
        }

        self.poll_worker_events();
        self.flush_deferred_paths(modal_open);

        let tr = self.lang.tr();

        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_enabled_ui(!modal_open, |ui| {
                ui.horizontal(|ui| {
                    render_app_icon(ui, self.app_icon_texture.as_ref(), 24.0, true);
                    let app_title =
                        format!("Nuflow - EPUB Optimizer v{}", env!("CARGO_PKG_VERSION"));
                    ui.add(egui::Label::new(egui::RichText::new(app_title).heading()).truncate());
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
                            self.confirm_clear_queue = false;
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
                            self.handle_menu_settings();
                        }
                    });
                });
                ui.add_space(10.0);

                self.render_queue_card(ui, ctx);

                ui.add_space(14.0);
                let dim_result =
                    types::validate_dimensions_localized(&self.width, &self.height, tr);
                let limits = dim_result.as_ref().ok().copied();
                let ready = !self.busy && !self.files.is_empty() && limits.is_some();
                let convert_ready = ready && self.output.is_some();
                let preview_settings = self.build_settings(limits);
                let collision_count = if !self.busy && !self.files.is_empty() {
                    self.ensure_collision_cache(&preview_settings)
                } else {
                    0
                };

                self.render_options_columns(ui, &dim_result);

                ui.add_space(14.0);
                eink_solid_divider(ui);
                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    let (out_label, out_tooltip) = match &self.output {
                        Some(p) => {
                            let full = p.display().to_string();
                            let max_chars = if ui.available_width() < 780.0 { 28 } else { 44 };
                            let display = truncate_output_label(&full, max_chars);
                            (display, format!("{}\n{full}", tr.tooltip_select_output))
                        }
                        None => (
                            tr.label_no_output_folder.to_string(),
                            tr.tooltip_select_output.to_string(),
                        ),
                    };
                    if show_action_secondary_button(
                        ui,
                        self.icons.as_ref().map(|i| &i.folder),
                        &out_label,
                        !self.busy,
                        &out_tooltip,
                    )
                    .clicked()
                    {
                        if let Some(p) = rfd::FileDialog::new().pick_folder() {
                            self.output = Some(p);
                        }
                    }

                    if collision_count > 0 {
                        let tip = self.format_collision_tip();
                        let warn_color = log_line_color(LogKind::Warning, self.theme.is_dark());
                        let badge_resp = ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(format!("⚠ {collision_count}"))
                                        .color(warn_color),
                                )
                                .min_size(egui::vec2(38.0, 28.0)),
                            )
                            .on_hover_text(format!(
                                "{}\n{tip}",
                                self.lang.label_collisions_convert_note()
                            ));
                        badge_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                format!(
                                    "{} ({collision_count})",
                                    self.lang.label_collisions_convert_note()
                                ),
                            )
                        });
                        if badge_resp.clicked() {
                            self.show_collision_details = !self.show_collision_details;
                        }
                    } else {
                        self.show_collision_details = false;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if show_action_primary_button(
                            ui,
                            self.icons.as_ref().map(|i| &i.compress),
                            tr.btn_convert,
                            convert_ready,
                            tr.tooltip_convert,
                        )
                        .clicked()
                        {
                            if let Some(dir) = self.output.clone() {
                                let repaint_ctx = ctx.clone();
                                let cb: RepaintCallback =
                                    Arc::new(move || repaint_ctx.request_repaint());
                                self.start_batch_with_repaint(
                                    preview_settings,
                                    BatchMode::Convert(dir),
                                    Some(cb),
                                );
                            }
                        }

                        if show_action_secondary_button(
                            ui,
                            self.icons.as_ref().map(|i| &i.preview),
                            tr.btn_preview,
                            ready,
                            tr.tooltip_preview,
                        )
                        .clicked()
                        {
                            let repaint_ctx = ctx.clone();
                            let cb: RepaintCallback =
                                Arc::new(move || repaint_ctx.request_repaint());
                            self.start_batch_with_repaint(
                                preview_settings,
                                BatchMode::Preview,
                                Some(cb),
                            );
                        }
                    });
                });

                if self.show_collision_details && collision_count > 0 {
                    if let Some((_, _, _, collisions)) = &self.collision_cache {
                        ui.add_space(4.0);
                        let warn_color = log_line_color(LogKind::Warning, self.theme.is_dark());
                        egui::Frame::NONE
                            .fill(ui.visuals().panel_fill)
                            .stroke(egui::Stroke::new(1.0_f32, warn_color))
                            .inner_margin(egui::Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                ui.colored_label(
                                    warn_color,
                                    self.lang.label_collisions_convert_note(),
                                );
                                for (out_name, paths) in collisions {
                                    ui.small(
                                        self.lang
                                            .format_duplicate_output_warning(out_name, paths.len()),
                                    );
                                }
                            });
                    }
                }

                if self.busy {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spinner();
                        let (label, fraction) = match self.progress {
                            Some((done, total)) => {
                                let frac = if total > 0 {
                                    (done as f32 / total as f32).clamp(0.0, 1.0)
                                } else {
                                    0.0
                                };
                                let text = match &self.current_file {
                                    Some(file) => {
                                        format!("{} {done}/{total} · {file}", tr.label_processing)
                                    }
                                    None => format!("{} {done}/{total}", tr.label_processing),
                                };
                                (text, frac)
                            }
                            None => (tr.label_processing.to_string(), 0.0),
                        };
                        ui.add(egui::Label::new(label).truncate());
                        ui.add(
                            egui::ProgressBar::new(fraction)
                                .desired_width(140.0)
                                .corner_radius(egui::CornerRadius::ZERO),
                        );
                        let cancel_label = if self.cancelling {
                            self.lang.label_cancelling()
                        } else {
                            self.lang.btn_cancel()
                        };
                        let cancel_resp = ui
                            .add_enabled(
                                !self.cancelling,
                                egui::Button::new(cancel_label).min_size(egui::vec2(72.0, 24.0)),
                            )
                            .on_hover_text(self.lang.tooltip_cancel())
                            .on_disabled_hover_text(self.lang.label_cancelling());
                        if cancel_resp.clicked() {
                            self.request_cancel();
                        }
                        if self.cancelling {
                            ui.small(self.lang.tooltip_cancel());
                        }
                    });
                }

                self.sync_log_cache();

                ui.add_space(12.0);
                eink_option_card_frame(ui).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    let avail_h = ui.available_height();
                    if avail_h > 96.0 {
                        ui.set_min_height(avail_h - 14.0);
                    }

                    let is_dark = self.theme.is_dark();
                    let muted = eink_muted_text_color(ui);
                    let has_logs = !self.log.is_empty();
                    let now = std::time::Instant::now();
                    let is_copied = match self.log_copied_until {
                        Some(until) if until > now => {
                            ctx.request_repaint_after(until.duration_since(now));
                            true
                        }
                        Some(_) => {
                            self.log_copied_until = None;
                            false
                        }
                        None => false,
                    };

                    let mut copy_clicked = false;
                    let mut clear_log_clicked = false;
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(self.lang.label_console_header(self.log.len()))
                                .family(egui::FontFamily::Monospace)
                                .size(11.0)
                                .color(muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if show_console_button(
                                ui,
                                self.icons.as_ref().map(|i| &i.clear),
                                MiniIcon::None,
                                self.lang.btn_clear_log(),
                                has_logs,
                                self.lang.tooltip_clear_log(),
                            )
                            .clicked()
                            {
                                clear_log_clicked = true;
                            }
                            let (copy_icon, copy_label) = if is_copied {
                                (MiniIcon::Check, self.lang.btn_copied_log())
                            } else {
                                (MiniIcon::Copy, self.lang.btn_copy_log())
                            };
                            if show_console_button(
                                ui,
                                None,
                                copy_icon,
                                copy_label,
                                has_logs,
                                self.lang.tooltip_copy_log(),
                            )
                            .clicked()
                            {
                                copy_clicked = true;
                            }
                        });
                    });

                    ui.add_space(6.0);
                    eink_hairline_divider(ui, true);
                    ui.add_space(8.0);

                    if copy_clicked {
                        ctx.copy_text(self.log_text_cache.clone());
                        self.log_copied_until = Some(now + std::time::Duration::from_millis(1500));
                        ctx.request_repaint_after(std::time::Duration::from_millis(1500));
                    }
                    if clear_log_clicked {
                        self.clear_log();
                        self.log_copied_until = None;
                    }

                    if self.log_truncated_count > 0 {
                        let notice = self.lang.log_truncated_notice(self.log_truncated_count);
                        ui.colored_label(
                            log_line_color(LogKind::Warning, is_dark),
                            format!("… +{}", self.log_truncated_count),
                        )
                        .on_hover_text(notice);
                        ui.add_space(4.0);
                    }

                    if self.log.is_empty() {
                        ui.label(
                            egui::RichText::new(
                                self.lang
                                    .label_console_empty(tr.btn_preview, tr.btn_convert),
                            )
                            .family(egui::FontFamily::Monospace)
                            .size(11.5)
                            .color(muted),
                        );
                    } else {
                        let font_id = egui::FontId::new(11.5, egui::FontFamily::Monospace);
                        let full_log = self.log_text_cache.as_str();
                        let log_lines = &self.log;
                        let log_rev = self.log_rev;
                        let log_galley_cache = &mut self.log_galley_cache;

                        egui::ScrollArea::vertical()
                            .id_salt("console_log_scroll")
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                let mut log_slice: &str = full_log;
                                let mut layouter =
                                    |ui: &egui::Ui,
                                     _text: &dyn egui::TextBuffer,
                                     wrap_width: f32| {
                                        let wrap_bits = wrap_width.to_bits();
                                        let size_bits = font_id.size.to_bits();
                                        if let Some((rev, wb, dark, sb, ref galley)) =
                                            *log_galley_cache
                                        {
                                            if rev == log_rev
                                                && wb == wrap_bits
                                                && dark == is_dark
                                                && sb == size_bits
                                            {
                                                return Arc::clone(galley);
                                            }
                                        }
                                        let job = build_log_layout_job(
                                            log_lines,
                                            font_id.clone(),
                                            wrap_width,
                                            is_dark,
                                        );
                                        let galley = ui.fonts_mut(|f| f.layout_job(job));
                                        *log_galley_cache = Some((
                                            log_rev,
                                            wrap_bits,
                                            is_dark,
                                            size_bits,
                                            Arc::clone(&galley),
                                        ));
                                        galley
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
                    }
                });
            });
        });

        self.render_about_window(ctx);
        self.render_settings_window(ctx);

        if self.busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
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
        Box::new(|cc| {
            let mut app = App::new(cc);
            app.queue_argv_files();
            Ok(Box::new(app))
        }),
    )
}
