use super::{
    console::{log_line_color, LogKind},
    theme::{
        draw_icon, eink_checkbox, eink_disabled_color, eink_hairline_divider, eink_ink_color,
        eink_muted_text_color, eink_option_card_frame, eink_quality_slider,
        format_segmented_control, reader_preset_combo_full, show_small_button, PresetChange,
    },
    App,
};
use crate::types::{self, OutputFormat};
use eframe::egui;

impl App {
    pub(super) fn render_options_columns(
        &mut self,
        ui: &mut egui::Ui,
        dim_result: &Result<(u32, u32), String>,
    ) {
        let tr = self.lang.tr();
        let height_cache_id = egui::Id::unique("nuflow_options_card_content_heights");
        let (prev_left_h, prev_right_h): (f32, f32) = ui
            .ctx()
            .data(|d| d.get_temp(height_cache_id).unwrap_or((0.0, 0.0)));
        let target_min_h = prev_left_h.max(prev_right_h);
        let mut measured_left_h = 0.0_f32;
        let mut measured_right_h = 0.0_f32;

        let enabled = !self.busy;
        let ink = eink_ink_color(ui);
        let muted = eink_muted_text_color(ui);

        ui.add_enabled_ui(enabled, |ui| {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                ui.columns(2, |cols| {
                    let left_ui = &mut cols[0];
                    left_ui.spacing_mut().item_spacing.x = 8.0;
                    eink_option_card_frame(left_ui).show(left_ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        if target_min_h > 0.0 {
                            ui.set_min_height(target_min_h);
                        }
                        let start_y = ui.cursor().top();
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

                        ui.horizontal(|ui| {
                            draw_icon(ui, self.icons.as_ref().map(|i| &i.sliders), 15.0);
                            ui.add(egui::Label::new(
                                egui::RichText::new(self.lang.section_standard_optimizations())
                                    .family(egui::FontFamily::Name("BitterBold".into()))
                                    .size(12.5)
                                    .color(ink),
                            ));
                        });
                        ui.add_space(10.0);

                        // Output image format segmented control
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.label(
                                egui::RichText::new(tr.label_output_format)
                                    .family(egui::FontFamily::Name("BitterBold".into()))
                                    .size(12.0)
                                    .color(ink),
                            );
                            format_segmented_control(
                                ui,
                                &mut self.format,
                                [
                                    (OutputFormat::Jpeg, "JPEG", tr.tooltip_format_jpeg),
                                    (OutputFormat::Webp, "WEBP", tr.tooltip_format_webp),
                                    (OutputFormat::Png, "PNG", tr.tooltip_format_png),
                                ],
                                enabled,
                            );
                        });

                        if self.format == OutputFormat::Webp {
                            ui.add_space(8.0);
                            eink_checkbox(
                                ui,
                                &mut self.lossless,
                                tr.chk_lossless_webp,
                                tr.tooltip_lossless_webp,
                            );
                        }

                        // Quality slider
                        let quality_enabled = enabled
                            && match self.format {
                                OutputFormat::Webp => !self.lossless,
                                OutputFormat::Jpeg => true,
                                OutputFormat::Png => false,
                            };
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let q_label = self.lang.label_quality_short();
                            ui.label(egui::RichText::new(q_label).size(12.0).color(ink))
                                .on_hover_text(tr.tooltip_quality);
                            eink_quality_slider(
                                ui,
                                &mut self.quality,
                                quality_enabled,
                                q_label,
                                tr.tooltip_quality,
                            );
                        });

                        // Hardware E-Ink preset dropdown
                        ui.add_space(10.0);
                        let preset_change = ui
                            .horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                reader_preset_combo_full(
                                    ui,
                                    "main_reader_preset_combo",
                                    &mut self.width,
                                    &mut self.height,
                                    &mut self.main_user_defined,
                                    self.lang,
                                )
                            })
                            .inner;

                        let max_size_editable = self.main_user_defined
                            || types::match_reader_preset(&self.width, &self.height).is_none();
                        if !max_size_editable {
                            if let Some(preset) =
                                types::match_reader_preset(&self.width, &self.height)
                            {
                                if !preset.members.is_empty() {
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(preset.members.join(" · "))
                                            .size(11.0)
                                            .color(muted),
                                    );
                                }
                            }
                        }

                        // Max size inputs + Use default
                        ui.add_space(8.0);
                        let mut dim_w_resp = None;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(
                                egui::RichText::new(self.lang.label_max_size())
                                    .family(egui::FontFamily::Monospace)
                                    .size(12.0)
                                    .color(ink),
                            )
                            .on_hover_text(tr.tooltip_dimensions);
                            let input_text_col = if max_size_editable && enabled {
                                ink
                            } else {
                                eink_disabled_color(ui)
                            };
                            let input_stroke_col = if max_size_editable && enabled {
                                ink
                            } else {
                                eink_disabled_color(ui)
                            };
                            let w_resp = ui
                                .scope(|ui| {
                                    ui.visuals_mut().widgets.inactive.bg_stroke =
                                        egui::Stroke::new(1.0_f32, input_stroke_col);
                                    ui.visuals_mut().widgets.noninteractive.bg_stroke =
                                        egui::Stroke::new(1.0_f32, input_stroke_col);
                                    ui.add_enabled(
                                        max_size_editable,
                                        egui::TextEdit::singleline(&mut self.width)
                                            .desired_width(54.0)
                                            .margin(egui::Margin::symmetric(8, 4))
                                            .text_color(input_text_col)
                                            .font(egui::FontId::new(
                                                12.0,
                                                egui::FontFamily::Monospace,
                                            )),
                                    )
                                })
                                .inner
                                .on_hover_text(tr.tooltip_dimensions)
                                .on_disabled_hover_text(self.lang.label_preset_locked());
                            w_resp.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::TextInput,
                                    max_size_editable,
                                    self.lang.label_max_width(),
                                )
                            });
                            dim_w_resp = Some(w_resp);
                            ui.label(
                                egui::RichText::new("×")
                                    .family(egui::FontFamily::Monospace)
                                    .size(12.0)
                                    .color(ink),
                            );
                            let h_resp = ui
                                .scope(|ui| {
                                    ui.visuals_mut().widgets.inactive.bg_stroke =
                                        egui::Stroke::new(1.0_f32, input_stroke_col);
                                    ui.visuals_mut().widgets.noninteractive.bg_stroke =
                                        egui::Stroke::new(1.0_f32, input_stroke_col);
                                    ui.add_enabled(
                                        max_size_editable,
                                        egui::TextEdit::singleline(&mut self.height)
                                            .desired_width(54.0)
                                            .margin(egui::Margin::symmetric(8, 4))
                                            .text_color(input_text_col)
                                            .font(egui::FontId::new(
                                                12.0,
                                                egui::FontFamily::Monospace,
                                            )),
                                    )
                                })
                                .inner
                                .on_hover_text(tr.tooltip_dimensions)
                                .on_disabled_hover_text(self.lang.label_preset_locked());
                            h_resp.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::TextInput,
                                    max_size_editable,
                                    self.lang.label_max_height(),
                                )
                            });
                            ui.label(
                                egui::RichText::new(tr.unit_px)
                                    .family(egui::FontFamily::Monospace)
                                    .size(12.0)
                                    .color(ink),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if show_small_button(
                                        ui,
                                        tr.btn_use_default,
                                        enabled,
                                        tr.tooltip_use_default,
                                    )
                                    .clicked()
                                    {
                                        self.width = self.default_width.to_string();
                                        self.height = self.default_height.to_string();
                                        self.main_user_defined =
                                            types::match_reader_preset(&self.width, &self.height)
                                                .is_none();
                                    }
                                },
                            );
                        });
                        if preset_change == PresetChange::UserDefined {
                            if let Some(resp) = dim_w_resp {
                                resp.request_focus();
                            }
                        }

                        if let Err(err) = dim_result {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(err.as_str())
                                    .size(11.0)
                                    .color(log_line_color(LogKind::Error, self.theme.is_dark())),
                            );
                        }

                        ui.add_space(10.0);
                        eink_hairline_divider(ui, false);
                        ui.add_space(10.0);

                        eink_checkbox(
                            ui,
                            &mut self.duplicates,
                            tr.chk_duplicates,
                            tr.tooltip_duplicates,
                        );
                        ui.add_space(5.0);
                        eink_checkbox(ui, &mut self.unused, tr.chk_unused, tr.tooltip_unused);
                        ui.add_space(5.0);
                        eink_checkbox(
                            ui,
                            &mut self.grayscale,
                            tr.chk_grayscale,
                            tr.tooltip_grayscale,
                        );
                        ui.add_space(5.0);
                        eink_checkbox(
                            ui,
                            &mut self.remove_fonts,
                            tr.chk_remove_fonts,
                            tr.tooltip_remove_fonts,
                        );

                        measured_left_h = (ui.cursor().top() - start_y).max(0.0);
                    });

                    let right_ui = &mut cols[1];
                    right_ui.spacing_mut().item_spacing.x = 8.0;
                    eink_option_card_frame(right_ui).show(right_ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        if target_min_h > 0.0 {
                            ui.set_min_height(target_min_h);
                        }
                        let start_y = ui.cursor().top();
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

                        ui.horizontal(|ui| {
                            draw_icon(ui, self.icons.as_ref().map(|i| &i.sparkles), 15.0);
                            ui.add(egui::Label::new(
                                egui::RichText::new(self.lang.section_experimental_features())
                                    .family(egui::FontFamily::Name("BitterBold".into()))
                                    .size(12.5)
                                    .color(ink),
                            ));
                        });
                        ui.add_space(10.0);

                        eink_checkbox(
                            ui,
                            &mut self.drop_layout,
                            tr.chk_drop_layout,
                            tr.tooltip_drop_layout,
                        );
                        ui.add_space(6.0);
                        eink_checkbox(
                            ui,
                            &mut self.remove_unused_css,
                            self.lang.chk_remove_unused_css(),
                            self.lang.tooltip_remove_unused_css(),
                        );
                        ui.add_space(6.0);
                        eink_checkbox(
                            ui,
                            &mut self.repair,
                            tr.chk_repair_html,
                            tr.tooltip_repair_html,
                        );
                        ui.add_space(6.0);
                        eink_checkbox(
                            ui,
                            &mut self.clean,
                            tr.chk_clean_text,
                            tr.tooltip_clean_text,
                        );

                        if self.clean {
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.add_space(20.0);
                                ui.vertical(|ui| {
                                    ui.set_min_width(ui.available_width());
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
                                        if i > 0 {
                                            ui.add_space(4.0);
                                        }
                                        let tip = format!("{label}\n{}", tr.tooltip_clean_text);
                                        if let Some(flag) = self.categories.get_mut(i) {
                                            eink_checkbox(ui, flag, *label, &tip);
                                        } else {
                                            ui.label(egui::RichText::new(*label).size(12.0));
                                        }
                                    }
                                });
                            });
                        }

                        ui.add_space(10.0);
                        eink_hairline_divider(ui, false);
                        ui.add_space(10.0);

                        eink_checkbox(
                            ui,
                            &mut self.strip_alt,
                            self.lang.chk_strip_alt(),
                            self.lang.tooltip_strip_alt(),
                        );
                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            ui.add_space(23.0);
                            ui.label(
                                egui::RichText::new(tr.note_standard_cleanup)
                                    .size(11.0)
                                    .color(muted),
                            );
                        });

                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new(tr.note_experimental_warning)
                                .size(11.0)
                                .color(muted),
                        );

                        measured_right_h = (ui.cursor().top() - start_y).max(0.0);
                    });
                });
            });
        });

        let changed = (measured_left_h - prev_left_h).abs() > 0.5
            || (measured_right_h - prev_right_h).abs() > 0.5;
        ui.ctx()
            .data_mut(|d| d.insert_temp(height_cache_id, (measured_left_h, measured_right_h)));
        if changed {
            ui.ctx().request_repaint();
        }
    }
}
