use super::{
    console::{log_line_color, LogKind},
    flags::paint_flag_icon,
    theme::{
        draw_icon, eink_card_frame, eink_visuals, primary_icon_button, reader_preset_combo,
        render_app_icon, PresetChange,
    },
    App,
};
use crate::{i18n, types};
use eframe::egui;

pub const ABOUT_HEART_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 38, 38);
pub const ABOUT_HEART_COLOR_DARK: egui::Color32 = egui::Color32::from_rgb(248, 113, 113);

pub fn made_with_layout_job(
    label: &str,
    font_id: egui::FontId,
    text_color: egui::Color32,
) -> egui::text::LayoutJob {
    made_with_layout_job_themed(label, font_id, text_color, false)
}

pub fn made_with_layout_job_themed(
    label: &str,
    font_id: egui::FontId,
    text_color: egui::Color32,
    is_dark: bool,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let normal_fmt = egui::TextFormat {
        font_id: font_id.clone(),
        color: text_color,
        ..Default::default()
    };
    let heart_fmt = egui::TextFormat {
        font_id,
        color: if is_dark {
            ABOUT_HEART_COLOR_DARK
        } else {
            ABOUT_HEART_COLOR
        },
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

impl App {
    pub(super) fn render_about_window(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        let tr = self.lang.tr();
        let mut open = self.show_about;
        let mut close_clicked = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::unique("about_modal_scrim"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
                ui.painter()
                    .rect_filled(rect, 0.0, egui::Color32::from_black_alpha(110));
            });
        egui::Window::new(tr.about_title)
            .id(egui::Id::unique("about_window"))
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                // Nufolio-style About layout, widened so the heading and the
                // companion-apps row fit on one line at the shared font sizes.
                ui.set_min_width(440.0);
                ui.set_max_width(440.0);
                ui.horizontal(|ui| {
                    render_app_icon(ui, self.app_icon_texture.as_ref(), 40.0, false);
                    ui.vertical(|ui| {
                        ui.heading("Nuflow - EPUB Optimizer");
                        ui.small(format!(
                            "{} {} (MIT License)",
                            tr.label_version,
                            env!("CARGO_PKG_VERSION")
                        ));
                    });
                });
                ui.add_space(4.0);
                ui.label(tr.about_desc);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(tr.label_website);
                    ui.hyperlink_to("RustedNewfie.github.io", "https://RustedNewfie.github.io");
                });
                ui.horizontal(|ui| {
                    ui.label(tr.label_email);
                    ui.hyperlink_to("RustedNewfie@iCloud.com", "mailto:RustedNewfie@iCloud.com");
                });
                ui.horizontal(|ui| {
                    ui.label(self.lang.label_icons_credit());
                    ui.hyperlink_to("Lucide Icons (ISC)", "https://lucide.dev");
                });
                ui.horizontal(|ui| {
                    ui.label(tr.label_companion_apps);
                    ui.hyperlink_to("Nufolio", "https://github.com/RustedNewfie/Nufolio");
                    ui.label("·");
                    ui.hyperlink_to("Nuframe", "https://github.com/RustedNewfie/Nuframe");
                });
                ui.add_space(8.0);
                // GitHub star request (modeled on Vorssaint's About), styled
                // as an E-Ink card to match the rest of the window.
                eink_card_frame(ui).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(tr.about_star_text);
                    ui.add_space(6.0);
                    let star_label = format!("\u{2605} {}", tr.btn_star_github);
                    if ui
                        .add(primary_icon_button(None, &star_label, ui, true))
                        .clicked()
                    {
                        ctx.open_url(egui::OpenUrl::new_tab(
                            "https://github.com/RustedNewfie/Nuflow",
                        ));
                    }
                });
                ui.add_space(6.0);
                let body_font = ui
                    .style()
                    .text_styles
                    .get(&egui::TextStyle::Body)
                    .cloned()
                    .unwrap_or_else(|| egui::FontId::new(13.0, egui::FontFamily::Proportional));
                ui.label(made_with_layout_job_themed(
                    tr.label_made_with,
                    body_font,
                    ui.visuals().text_color(),
                    self.theme.is_dark(),
                ));
                ui.add_space(8.0);
                if ui.button(tr.btn_close).clicked() {
                    close_clicked = true;
                }
            });
        self.show_about = open && !close_clicked;
    }

    pub(super) fn render_settings_window(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }
        let tr = self.lang.tr();
        let mut open = self.show_settings;
        let mut close_clicked = !self.show_about && ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let mut refresh_menu = false;

        let viewport = ctx.content_rect();
        let win_width = (viewport.width() - 32.0).clamp(300.0, 480.0);
        // Tall enough for every section (incl. Polish two-line descriptions)
        // at the default 800pt window height, so nothing scrolls; the
        // ScrollArea only engages on short viewports. Footer + title bar
        // need ~150pt outside the scroll area.
        let scroll_max_h = (viewport.height() - 150.0).clamp(160.0, 640.0);

        if !self.show_about {
            egui::Area::new(egui::Id::unique("settings_modal_scrim"))
                .order(egui::Order::Middle)
                .fixed_pos(viewport.min)
                .show(ctx, |ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(viewport.size(), egui::Sense::click_and_drag());
                    ui.painter()
                        .rect_filled(rect, 0.0, egui::Color32::from_black_alpha(110));
                });
        }
        egui::Window::new(tr.settings_title)
            .id(egui::Id::unique("settings_window"))
            .order(if self.show_about {
                egui::Order::Middle
            } else {
                egui::Order::Foreground
            })
            .collapsible(false)
            .resizable(true)
            .default_width(win_width)
            .default_height((viewport.height() - 32.0).clamp(300.0, 640.0))
            .min_height((viewport.height() - 32.0).clamp(300.0, 640.0))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("settings_window_scroll")
                    .max_height(scroll_max_h)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            draw_icon(ui, self.icons.as_ref().map(|i| &i.image_resizer), 17.0);
                            ui.heading(tr.settings_dims_heading);
                        });
                        ui.label(tr.settings_dims_desc);
                        ui.small(tr.dim_range_info);
                        ui.add_space(6.0);

                        let preset_change = ui
                            .horizontal(|ui| {
                                reader_preset_combo(
                                    ui,
                                    "settings_reader_preset_combo",
                                    &mut self.settings_width,
                                    &mut self.settings_height,
                                    &mut self.settings_user_defined,
                                    self.lang,
                                    360.0,
                                )
                            })
                            .inner;
                        if preset_change != PresetChange::None {
                            self.settings_status = None;
                            self.confirm_reset_defaults = false;
                        }
                        let dims_editable = self.settings_user_defined
                            || types::match_reader_preset(
                                &self.settings_width,
                                &self.settings_height,
                            )
                            .is_none();
                        if !dims_editable {
                            ui.small(self.lang.label_preset_locked());
                        }

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let w_label = ui
                                .label(tr.label_default_width)
                                .on_hover_text(tr.tooltip_dimensions);
                            let w_resp = ui
                                .add_enabled(
                                    dims_editable,
                                    egui::TextEdit::singleline(&mut self.settings_width)
                                        .desired_width(65.),
                                )
                                .on_hover_text(tr.tooltip_dimensions)
                                .on_disabled_hover_text(self.lang.tooltip_reader_preset())
                                .labelled_by(w_label.id);
                            let h_label = ui
                                .label(tr.label_default_height)
                                .on_hover_text(tr.tooltip_dimensions);
                            let h_resp = ui
                                .add_enabled(
                                    dims_editable,
                                    egui::TextEdit::singleline(&mut self.settings_height)
                                        .desired_width(65.),
                                )
                                .on_hover_text(tr.tooltip_dimensions)
                                .on_disabled_hover_text(self.lang.tooltip_reader_preset())
                                .labelled_by(h_label.id);
                            ui.label(tr.unit_px);
                            if w_resp.changed() || h_resp.changed() {
                                self.settings_status = None;
                                self.confirm_reset_defaults = false;
                            }
                            if preset_change == PresetChange::UserDefined {
                                w_resp.request_focus();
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
                            let lang_label = ui
                                .label(tr.label_app_language)
                                .on_hover_text(tr.tooltip_app_language);
                            paint_flag_icon(ui, self.settings_lang);
                            let lang_combo_w = (ui.available_width() - 8.0).clamp(140.0, 210.0);
                            egui::ComboBox::from_id_salt("app_language_combo")
                                .width(lang_combo_w)
                                .height(260.0)
                                .selected_text(self.settings_lang.native_name())
                                .show_ui(ui, |ui| {
                                    // Rows must fill the popup width; otherwise the
                                    // scroll area sizes to the widest label and its
                                    // scrollbar floats inside the wider popup.
                                    let row_width = ui.available_width();
                                    for candidate in i18n::Language::ALL {
                                        let selected = self.settings_lang == candidate;
                                        let clicked = ui
                                            .horizontal(|ui| {
                                                ui.set_min_width(row_width);
                                                paint_flag_icon(ui, candidate);
                                                let label_width = (row_width
                                                    - 18.0
                                                    - ui.spacing().item_spacing.x)
                                                    .max(0.0);
                                                ui.add_sized(
                                                    [label_width, ui.spacing().interact_size.y],
                                                    egui::Button::selectable(
                                                        selected,
                                                        candidate.native_name(),
                                                    ),
                                                )
                                                .clicked()
                                            })
                                            .inner;
                                        if clicked && self.settings_lang != candidate {
                                            self.settings_lang = candidate;
                                            self.settings_lang_explicit = true;
                                            self.lang = candidate;
                                            refresh_menu = true;
                                            self.settings_status = None;
                                            self.confirm_reset_defaults = false;
                                        }
                                    }
                                })
                                .response
                                .labelled_by(lang_label.id)
                                .on_hover_text(tr.tooltip_app_language);
                        });

                        ui.add_space(8.0);
                        ui.separator();
                        ui.horizontal(|ui| {
                            draw_icon(ui, self.icons.as_ref().map(|i| &i.layout), 17.0);
                            ui.heading(self.lang.appearance_heading());
                        });
                        ui.label(self.lang.appearance_desc());
                        ui.add_space(4.0);

                        ui.horizontal_wrapped(|ui| {
                            for candidate in types::AppTheme::ALL {
                                let selected = self.settings_theme == candidate;
                                let resp =
                                    ui.selectable_label(selected, candidate.label(self.lang));
                                resp.widget_info(|| {
                                    egui::WidgetInfo::selected(
                                        egui::Role::RadioButton,
                                        ui.is_enabled(),
                                        selected,
                                        candidate.label(self.lang),
                                    )
                                });
                                if resp.clicked() && self.settings_theme != candidate {
                                    self.settings_theme = candidate;
                                    ctx.set_visuals(eink_visuals(candidate));
                                    self.settings_status = None;
                                    self.confirm_reset_defaults = false;
                                }
                            }
                        });

                        ui.add_space(8.0);
                        ui.separator();
                        ui.horizontal(|ui| {
                            draw_icon(ui, self.icons.as_ref().map(|i| &i.folder), 17.0);
                            ui.heading(self.lang.settings_output_heading());
                        });
                        ui.add_space(4.0);
                        if ui
                            .checkbox(
                                &mut self.settings_append_format_suffix,
                                self.lang.chk_append_format_suffix(),
                            )
                            .on_hover_text(self.lang.tooltip_append_format_suffix())
                            .changed()
                        {
                            self.settings_status = None;
                            self.confirm_reset_defaults = false;
                        }
                    });

                ui.add_space(6.0);
                ui.separator();

                let live_check = types::validate_dimensions_localized(
                    &self.settings_width,
                    &self.settings_height,
                    self.lang.tr(),
                );
                let can_save = live_check.is_ok();
                let is_dark = self.theme.is_dark();
                let unsaved = self.has_unsaved_settings();
                if let Err(err) = &live_check {
                    ui.colored_label(log_line_color(LogKind::Error, is_dark), err);
                } else if let Some((ok, msg)) = &self.settings_status {
                    let kind = if *ok {
                        LogKind::Success
                    } else {
                        LogKind::Error
                    };
                    ui.colored_label(log_line_color(kind, is_dark), msg);
                } else if unsaved {
                    ui.colored_label(
                        log_line_color(LogKind::Warning, is_dark),
                        self.lang.label_unsaved_changes(),
                    );
                }

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let save_tip = self.lang.tr().tooltip_save_default;
                    let save_disabled_tip =
                        live_check.as_ref().err().map_or(save_tip, String::as_str);
                    if ui
                        .add_enabled(
                            can_save,
                            primary_icon_button(
                                None,
                                self.lang.tr().btn_save_default,
                                ui,
                                can_save,
                            ),
                        )
                        .on_hover_text(save_tip)
                        .on_disabled_hover_text(save_disabled_tip)
                        .clicked()
                    {
                        self.confirm_reset_defaults = false;
                        let prev_lang = self.lang;
                        let prev_theme = self.theme;
                        // Persist the language only when explicitly picked;
                        // otherwise keep OS auto-detection (None) so a wrong
                        // detection can never stick via Save.
                        self.apply_and_save_settings(
                            None,
                            self.settings_lang_explicit.then_some(self.settings_lang),
                            Some(self.settings_theme),
                        );
                        if self.theme != prev_theme {
                            ctx.set_visuals(eink_visuals(self.theme));
                        }
                        if self.lang != prev_lang {
                            refresh_menu = true;
                        }
                    }
                    let reset_label = if self.confirm_reset_defaults {
                        self.lang.btn_confirm_reset()
                    } else {
                        self.lang.tr().btn_reset_defaults
                    };
                    if ui
                        .button(reset_label)
                        .on_hover_text(self.lang.tr().tooltip_reset_defaults)
                        .clicked()
                    {
                        if !self.confirm_reset_defaults {
                            self.confirm_reset_defaults = true;
                        } else {
                            self.confirm_reset_defaults = false;
                            let prev_lang = self.lang;
                            let prev_theme = self.theme;
                            let prev_width = std::mem::replace(
                                &mut self.settings_width,
                                types::DEFAULT_MAX_WIDTH.to_string(),
                            );
                            let prev_height = std::mem::replace(
                                &mut self.settings_height,
                                types::DEFAULT_MAX_HEIGHT.to_string(),
                            );
                            let prev_settings_theme = self.settings_theme;
                            let prev_user_defined = self.settings_user_defined;
                            let prev_append_suffix =
                                std::mem::replace(&mut self.settings_append_format_suffix, true);
                            // Reset restores OS auto-detection (None), as the
                            // tooltip promises — it must not re-save the
                            // currently active language as an explicit pick.
                            self.apply_and_save_settings(None, None, Some(types::AppTheme::Light));
                            if matches!(&self.settings_status, Some((true, _))) {
                                if self.theme != prev_theme {
                                    ctx.set_visuals(eink_visuals(self.theme));
                                }
                                if self.lang != prev_lang {
                                    refresh_menu = true;
                                }
                            } else {
                                self.settings_width = prev_width;
                                self.settings_height = prev_height;
                                self.settings_theme = prev_settings_theme;
                                self.settings_user_defined = prev_user_defined;
                                self.settings_append_format_suffix = prev_append_suffix;
                            }
                        }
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

        if !(open && !close_clicked) {
            self.confirm_reset_defaults = false;
            if self.settings_theme != self.theme {
                ctx.set_visuals(eink_visuals(self.theme));
                self.settings_theme = self.theme;
            }
            if self.settings_lang != self.lang {
                self.settings_lang = self.lang;
                self.settings_lang_explicit = self.lang_explicit;
                self.refresh_native_menu(ctx);
            }
        }
        self.show_settings = open && !close_clicked;
    }
}
