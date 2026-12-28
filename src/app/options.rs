use super::{
    console::{log_line_color, LogKind},
    theme::{draw_icon, eink_card_frame, format_toggle_button, reader_preset_combo, PresetChange},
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
        ui.add_enabled_ui(!self.busy, |ui| {
            ui.columns(2, |cols| {
                let left_ui = &mut cols[0];
                eink_card_frame(left_ui).show(left_ui, |ui| {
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

                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(tr.label_output_format).size(12.0));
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
                            OutputFormat::Webp,
                            "WebP",
                            tr.tooltip_format_webp,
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
                    let preset_change = ui
                        .horizontal(|ui| {
                            reader_preset_combo(
                                ui,
                                "main_reader_preset_combo",
                                &mut self.width,
                                &mut self.height,
                                &mut self.main_user_defined,
                                self.lang,
                                270.0,
                            )
                        })
                        .inner;
                    let max_size_editable = self.main_user_defined
                        || types::match_reader_preset(&self.width, &self.height).is_none();
                    if !max_size_editable {
                        if let Some(preset) = types::match_reader_preset(&self.width, &self.height)
                        {
                            let hint = if preset.members.is_empty() {
                                self.lang.label_preset_locked().to_string()
                            } else {
                                format!(
                                    "{} · {}",
                                    preset.members.join(" · "),
                                    self.lang.label_preset_locked()
                                )
                            };
                            ui.small(hint);
                        }
                    }

                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(self.lang.label_max_size())
                                .family(egui::FontFamily::Monospace)
                                .size(12.0),
                        )
                        .on_hover_text(tr.tooltip_dimensions);
                        let w_resp = ui
                            .add_enabled(
                                max_size_editable,
                                egui::TextEdit::singleline(&mut self.width)
                                    .desired_width(48.0)
                                    .font(egui::TextStyle::Monospace),
                            )
                            .on_hover_text(tr.tooltip_dimensions)
                            .on_disabled_hover_text(self.lang.tooltip_reader_preset());
                        w_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::TextInput,
                                max_size_editable,
                                self.lang.label_max_width(),
                            )
                        });
                        ui.label(
                            egui::RichText::new("×")
                                .family(egui::FontFamily::Monospace)
                                .size(12.0),
                        );
                        let h_resp = ui
                            .add_enabled(
                                max_size_editable,
                                egui::TextEdit::singleline(&mut self.height)
                                    .desired_width(48.0)
                                    .font(egui::TextStyle::Monospace),
                            )
                            .on_hover_text(tr.tooltip_dimensions)
                            .on_disabled_hover_text(self.lang.tooltip_reader_preset());
                        h_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::TextInput,
                                max_size_editable,
                                self.lang.label_max_height(),
                            )
                        });
                        if preset_change == PresetChange::UserDefined {
                            w_resp.request_focus();
                        }
                        ui.label(
                            egui::RichText::new(tr.unit_px)
                                .family(egui::FontFamily::Monospace)
                                .size(12.0),
                        );
                    });

                    ui.horizontal(|ui| {
                        let quality_label = ui
                            .label(
                                egui::RichText::new(self.lang.label_quality_short())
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
                        .labelled_by(quality_label.id)
                        .on_hover_text(tr.tooltip_quality)
                        .on_disabled_hover_text(tr.tooltip_quality);
                    });

                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(tr.btn_use_default).size(11.5),
                                )
                                .min_size(egui::vec2(0.0, 24.0)),
                            )
                            .on_hover_text(tr.tooltip_use_default)
                            .clicked()
                        {
                            self.width = self.default_width.to_string();
                            self.height = self.default_height.to_string();
                            self.main_user_defined =
                                types::match_reader_preset(&self.width, &self.height).is_none();
                        }
                        if self.format == OutputFormat::Webp {
                            ui.add_space(6.0);
                            ui.checkbox(&mut self.lossless, tr.chk_lossless_webp)
                                .on_hover_text(tr.tooltip_lossless_webp);
                        }
                    });

                    if let Err(err) = dim_result {
                        ui.colored_label(log_line_color(LogKind::Error, self.theme.is_dark()), err);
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
                    ui.checkbox(&mut self.strip_alt, self.lang.chk_strip_alt())
                        .on_hover_text(self.lang.tooltip_strip_alt());
                    ui.small(tr.note_standard_cleanup);
                });

                let right_ui = &mut cols[1];
                eink_card_frame(right_ui).show(right_ui, |ui| {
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
                                let tip = format!("{label}\n{}", tr.tooltip_clean_text);
                                if let Some(flag) = self.categories.get_mut(i) {
                                    ui.checkbox(flag, *label)
                                } else {
                                    ui.label(*label)
                                }
                                .on_hover_text(&tip)
                                .on_disabled_hover_text(&tip);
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
    }
}
