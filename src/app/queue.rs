use super::{
    console::{display_file_name, format_byte_size, log_line_color, LogKind},
    theme::{
        draw_icon, eink_bg_color, eink_disabled_color, eink_ink_color, eink_muted_text_color,
        eink_solid_divider, show_action_primary_button, show_action_secondary_button,
    },
    App,
};
use eframe::egui;

impl App {
    pub(super) fn render_queue_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let tr = self.lang.tr();
        let is_dragging_files = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let show_drop_active = is_dragging_files && !self.busy;
        let queue_ink = eink_ink_color(ui);
        let queue_bg = if show_drop_active {
            ui.visuals().widgets.hovered.bg_fill
        } else {
            eink_bg_color(ui)
        };
        let queue_stroke = if show_drop_active { 2.0_f32 } else { 1.0_f32 };
        let muted = eink_muted_text_color(ui);
        let mut remove_idx = None;
        let mut clear_clicked = false;
        egui::Frame::NONE
            .fill(queue_bg)
            .stroke(egui::Stroke::new(queue_stroke, queue_ink))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                ui.horizontal(|ui| {
                    draw_icon(ui, self.icons.as_ref().map(|i| &i.book), 15.0);
                    ui.label(egui::RichText::new(tr.subtitle).size(12.5).color(queue_ink));
                });
                if is_dragging_files && self.busy {
                    ui.add_space(4.0);
                    ui.colored_label(
                        log_line_color(LogKind::Warning, self.theme.is_dark()),
                        self.lang.msg_drop_busy(),
                    );
                }
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if show_action_primary_button(
                        ui,
                        self.icons.as_ref().map(|i| &i.add_files),
                        tr.btn_add_files,
                        !self.busy,
                        tr.tooltip_add_files,
                    )
                    .clicked()
                    {
                        if let Some(v) = rfd::FileDialog::new()
                            .add_filter("EPUB", &["epub"])
                            .pick_files()
                        {
                            let report = self.add_with_report(v);
                            self.log_add_report(report);
                        }
                    }
                    let clear_enabled = !self.busy && !self.files.is_empty();
                    let clear_label = if self.confirm_clear_queue {
                        self.lang.label_confirm_clear()
                    } else {
                        tr.btn_clear_all
                    };
                    let clear_resp = show_action_secondary_button(
                        ui,
                        self.icons.as_ref().map(|i| &i.clear),
                        clear_label,
                        clear_enabled,
                        tr.tooltip_clear_all,
                    );
                    if clear_resp.clicked() {
                        if self.confirm_clear_queue {
                            clear_clicked = true;
                        } else {
                            self.confirm_clear_queue = true;
                        }
                    } else if self.confirm_clear_queue && ctx.input(|i| i.pointer.any_click()) {
                        self.confirm_clear_queue = false;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(
                            egui::RichText::new(format!(
                                "{} {}",
                                self.files.len(),
                                tr.queued_suffix
                            ))
                            .family(egui::FontFamily::Name("BitterBold".into()))
                            .size(12.0)
                            .color(queue_ink),
                        ));
                    });
                });

                if !self.files.is_empty() {
                    ui.add_space(10.0);
                    eink_solid_divider(ui);
                    ui.add_space(6.0);
                    let bar_vis = if self.files.len() > 4 {
                        egui::scroll_area::ScrollBarVisibility::AlwaysVisible
                    } else {
                        egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded
                    };
                    let row_h = 24.0_f32;
                    egui::ScrollArea::vertical()
                        .id_salt("epub_queue_scroll")
                        .max_height(114.0)
                        .auto_shrink([false, true])
                        .scroll_bar_visibility(bar_vis)
                        .show_rows(ui, row_h, self.files.len(), |ui, row_range| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            for idx in row_range {
                                let p = &self.files[idx];
                                let name = display_file_name(p);
                                let size_str = self
                                    .file_sizes
                                    .get(p)
                                    .copied()
                                    .flatten()
                                    .map(|b| format!("({})", format_byte_size(b)));
                                let row_w = ui.available_width();
                                let btn_size = egui::vec2(24.0, 24.0);
                                let right_pad = 6.0;
                                let text_area_w = (row_w - btn_size.x - right_pad - 8.0).max(80.0);
                                ui.horizontal(|ui| {
                                    ui.set_width(row_w);
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(text_area_w, row_h),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.spacing_mut().item_spacing.x = 7.0;
                                            draw_icon(
                                                ui,
                                                self.icons.as_ref().map(|i| &i.book),
                                                14.0,
                                            );
                                            let size_w = size_str
                                                .as_ref()
                                                .map(|s| {
                                                    ui.fonts_mut(|f| {
                                                        f.layout_no_wrap(
                                                            s.clone(),
                                                            egui::FontId::new(
                                                                11.0,
                                                                egui::FontFamily::Monospace,
                                                            ),
                                                            muted,
                                                        )
                                                        .size()
                                                        .x
                                                    }) + 8.0
                                                })
                                                .unwrap_or(0.0);
                                            let max_name_w =
                                                (ui.available_width() - size_w).max(40.0);
                                            ui.add_sized(
                                                [
                                                    max_name_w.min(
                                                        ui.fonts_mut(|f| {
                                                            f.layout_no_wrap(
                                                                format!("{}. {}", idx + 1, name),
                                                                egui::FontId::new(
                                                                    12.0,
                                                                    egui::FontFamily::Monospace,
                                                                ),
                                                                queue_ink,
                                                            )
                                                            .size()
                                                            .x
                                                        }) + 2.0,
                                                    ),
                                                    row_h,
                                                ],
                                                egui::Label::new(
                                                    egui::RichText::new(format!(
                                                        "{}. {}",
                                                        idx + 1,
                                                        name
                                                    ))
                                                    .family(egui::FontFamily::Monospace)
                                                    .size(12.0)
                                                    .color(queue_ink),
                                                )
                                                .truncate(),
                                            )
                                            .on_hover_text(p.display().to_string());
                                            if let Some(sz) = size_str {
                                                ui.label(
                                                    egui::RichText::new(sz)
                                                        .family(egui::FontFamily::Monospace)
                                                        .size(11.0)
                                                        .color(muted),
                                                );
                                            }
                                        },
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.add_space(right_pad);
                                            let rm_fg = if self.busy {
                                                eink_disabled_color(ui)
                                            } else {
                                                queue_ink
                                            };
                                            let rm_border = if self.busy {
                                                eink_disabled_color(ui)
                                            } else {
                                                queue_ink
                                            };
                                            let btn = egui::Button::new(
                                                egui::RichText::new("×")
                                                    .family(egui::FontFamily::Monospace)
                                                    .size(12.0)
                                                    .strong()
                                                    .color(rm_fg),
                                            )
                                            .fill(queue_bg)
                                            .stroke(egui::Stroke::new(1.0_f32, rm_border))
                                            .corner_radius(egui::CornerRadius::ZERO)
                                            .min_size(btn_size);
                                            let remove_resp = ui
                                                .add_enabled(!self.busy, btn)
                                                .on_hover_text(tr.tooltip_remove_queue)
                                                .on_disabled_hover_text(tr.tooltip_remove_queue);
                                            let remove_resp = if !self.busy {
                                                remove_resp
                                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            } else {
                                                remove_resp
                                            };
                                            // NF-11: accesskit label for the icon-only button.
                                            remove_resp.widget_info(|| {
                                                egui::WidgetInfo::labeled(
                                                    egui::Role::Button,
                                                    !self.busy,
                                                    format!(
                                                        "{} — {}",
                                                        tr.tooltip_remove_queue, name
                                                    ),
                                                )
                                            });
                                            if remove_resp.clicked() {
                                                remove_idx = Some(idx);
                                            }
                                        },
                                    );
                                });
                            }
                        });
                }
            });
        if clear_clicked {
            self.files.clear();
            self.file_keys.clear();
            self.file_sizes.clear();
            self.clear_log();
            self.queue_rev = self.queue_rev.wrapping_add(1);
            self.confirm_clear_queue = false;
            self.show_collision_details = false;
        } else if let Some(idx) = remove_idx {
            let removed = self.files.remove(idx);
            self.file_keys.remove(&Self::normalize_queue_key(&removed));
            self.file_keys = self
                .files
                .iter()
                .map(|p| Self::normalize_queue_key(p))
                .collect();
            self.file_sizes.remove(&removed);
            self.queue_rev = self.queue_rev.wrapping_add(1);
            self.confirm_clear_queue = false;
            if self.files.is_empty() {
                self.show_collision_details = false;
            }
        }
    }
}
