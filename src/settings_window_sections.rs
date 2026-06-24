impl SettingsWindow {
    fn festival_reminder_editor(&mut self, ui: &mut egui::Ui, action: &mut SettingsAction) -> bool {
        ui.label(
            RichText::new("在特别的日子里，让小狐送上一份专属祝福。")
                .size(13.0)
                .color(MUTED),
        );
        ui.label(
            RichText::new(
                "可用变量：{pet_name} 表示当前小狐名字，{owner_name} 表示主人名字“十一”。",
            )
            .size(12.0)
            .color(MUTED),
        );
        ui.add_space(10.0);

        if self.draft.festival_reminders.reminders.is_empty() {
            self.draft.festival_reminders = FestivalReminderSettings::default();
        }
        self.selected_festival = self.selected_festival.min(
            self.draft
                .festival_reminders
                .reminders
                .len()
                .saturating_sub(1),
        );

        let mut changed = false;
        let mut request_preview = false;
        let mut request_save_notice = false;

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(220.0, 520.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.label(RichText::new("节日列表").size(17.0).strong().color(BROWN));
                    ui.add_space(6.0);
                    for (index, reminder) in
                        self.draft.festival_reminders.reminders.iter().enumerate()
                    {
                        let status = if reminder.enabled {
                            "已启用"
                        } else {
                            "已禁用"
                        };
                        let text = format!(
                            "{}\n{:02}-{:02}  {:02}:{:02} · {}",
                            reminder.name,
                            reminder.month,
                            reminder.day,
                            reminder.hour,
                            reminder.minute,
                            status
                        );
                        if ui
                            .add_sized(
                                [210.0, 52.0],
                                egui::SelectableLabel::new(self.selected_festival == index, text),
                            )
                            .clicked()
                        {
                            self.selected_festival = index;
                        }
                    }
                    ui.add_space(12.0);
                    info_box(
                        ui,
                        "首版内置生日提醒。数据结构已支持后续增加春节、纪念日等项目。",
                    );
                },
            );
            ui.separator();
            ui.add_space(10.0);
            ui.allocate_ui_with_layout(
                egui::vec2((ui.available_width() - 10.0).max(390.0), 520.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let reminder =
                        &mut self.draft.festival_reminders.reminders[self.selected_festival];
                    ui.label(RichText::new("提醒设置").size(17.0).strong().color(BROWN));
                    changed |= compact_toggle(ui, "启用状态", &mut reminder.enabled);
                    compact_text(ui, "唯一 ID", &reminder.id);
                    changed |= compact_text_edit(ui, "提醒名称", &mut reminder.name, false);

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("提醒日期").color(BROWN));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label("日");
                            let day_changed = ui
                                .add(egui::DragValue::new(&mut reminder.day).range(1..=31))
                                .changed();
                            ui.label("月");
                            let month_changed = ui
                                .add(egui::DragValue::new(&mut reminder.month).range(1..=12))
                                .changed();
                            if month_changed {
                                reminder.day = reminder.day.min(max_day_for_month(reminder.month));
                            }
                            changed |= month_changed || day_changed;
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("提醒时间").color(BROWN));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label("分");
                            changed |= ui
                                .add(egui::DragValue::new(&mut reminder.minute).range(0..=59))
                                .changed();
                            ui.label("时");
                            changed |= ui
                                .add(egui::DragValue::new(&mut reminder.hour).range(0..=23))
                                .changed();
                        });
                    });
                    changed |=
                        compact_toggle(ui, "当日再次提醒", &mut reminder.same_day_repeat_enabled);
                    if reminder.same_day_repeat_enabled {
                        changed |= compact_drag_u32(
                            ui,
                            "再次提醒间隔（分钟）",
                            &mut reminder.repeat_after_minutes,
                            15..=720,
                        );
                    }

                    ui.add_space(8.0);
                    ui.label(RichText::new("气泡内容").size(17.0).strong().color(BROWN));
                    changed |= compact_text_edit(ui, "主文案", &mut reminder.title_text, true);
                    changed |= compact_text_edit(ui, "副文案", &mut reminder.subtitle_text, true);
                    changed |=
                        compact_text_edit(ui, "操作按钮文字", &mut reminder.action_text, false);

                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        if pill_button(ui, "预览气泡", false).clicked() {
                            request_preview = true;
                        }
                        if pill_button(ui, "保存", false).clicked() {
                            request_save_notice = true;
                        }
                    });
                    ui.label(
                        RichText::new("生日提醒为内置项目：可以编辑和禁用，但不能删除。")
                            .size(12.0)
                            .color(MUTED),
                    );
                    if !is_valid_month_day(reminder.month, reminder.day) {
                        ui.colored_label(Color32::from_rgb(166, 55, 42), "日期无效");
                    }
                    if reminder.name.trim().is_empty() || reminder.title_text.trim().is_empty() {
                        ui.colored_label(
                            Color32::from_rgb(166, 55, 42),
                            "提醒名称和主文案不能为空",
                        );
                    }
                },
            );
        });

        if request_preview {
            let reminder = self.draft.festival_reminders.reminders[self.selected_festival]
                .clone()
                .sanitized();
            *action = SettingsAction::PreviewFestivalReminder {
                config: self.draft.clone().sanitized(),
                reminder,
            };
        }
        if request_save_notice {
            let reminder = &self.draft.festival_reminders.reminders[self.selected_festival];
            if reminder.name.trim().is_empty()
                || reminder.title_text.trim().is_empty()
                || !is_valid_month_day(reminder.month, reminder.day)
            {
                self.notify("提醒名称、主文案或日期无效，未保存。", true);
            } else {
                changed = true;
                self.notify("节日提醒已保存。", false);
            }
        }
        changed
    }

    fn bubble_content_editor(&mut self, ui: &mut egui::Ui, action: &mut SettingsAction) -> bool {
        ui.label(
            RichText::new("管理小狐说话内容、触发方式和预览效果。")
                .size(13.0)
                .color(MUTED),
        );
        ui.label(
            RichText::new(
                "可用变量：{pet_name} 表示当前小狐名字，{owner_name} 表示主人名字“十一”。",
            )
            .size(12.0)
            .color(MUTED),
        );
        ui.add_space(10.0);

        if self.draft.bubble_content.entries.is_empty() {
            self.draft.bubble_content = BubbleContentConfig::default();
        }
        self.selected_bubble = self
            .selected_bubble
            .min(self.draft.bubble_content.entries.len().saturating_sub(1));

        let mut changed = false;
        let mut request_add = false;
        let mut request_preview = false;
        let mut request_save_notice = false;
        let mut request_reset = false;
        let mut request_delete = false;

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(230.0, 540.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.add_sized(
                        [220.0, 28.0],
                        egui::TextEdit::singleline(&mut self.bubble_search).hint_text("搜索气泡"),
                    );
                    ui.add_space(6.0);
                    egui::ComboBox::from_id_source("bubble-trigger-filter")
                        .selected_text(
                            self.bubble_filter
                                .map(BubbleTriggerMode::label)
                                .unwrap_or("全部触发方式"),
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.bubble_filter, None, "全部触发方式");
                            for value in BubbleTriggerMode::ALL {
                                ui.selectable_value(
                                    &mut self.bubble_filter,
                                    Some(value),
                                    value.label(),
                                );
                            }
                        });
                    ui.add_space(8.0);
                    if pill_button(ui, "+ 新增气泡", false).clicked() {
                        request_add = true;
                    }
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .id_source("bubble-entry-list")
                        .max_height(430.0)
                        .show(ui, |ui| {
                            let query = self.bubble_search.trim().to_lowercase();
                            for (index, entry) in
                                self.draft.bubble_content.entries.iter().enumerate()
                            {
                                if self
                                    .bubble_filter
                                    .is_some_and(|filter| entry.trigger_mode != filter)
                                    || (!query.is_empty()
                                        && !entry.name.to_lowercase().contains(&query)
                                        && !entry.title_text.to_lowercase().contains(&query))
                                {
                                    continue;
                                }
                                let status = if !entry.enabled {
                                    "已禁用"
                                } else if entry.random_pool_enabled {
                                    "随机池"
                                } else {
                                    "已启用"
                                };
                                let text = format!(
                                    "{}\n{} · {}",
                                    entry.name,
                                    entry.trigger_mode.label(),
                                    status
                                );
                                if ui
                                    .add_sized(
                                        [220.0, 48.0],
                                        egui::SelectableLabel::new(
                                            self.selected_bubble == index,
                                            text,
                                        ),
                                    )
                                    .clicked()
                                {
                                    self.selected_bubble = index;
                                }
                            }
                        });
                },
            );
            ui.separator();
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(
                egui::vec2((ui.available_width() - 8.0).max(360.0), 540.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let entry = &mut self.draft.bubble_content.entries[self.selected_bubble];
                    ui.label(RichText::new("基础信息").size(17.0).strong().color(BROWN));
                    changed |= compact_toggle(ui, "启用状态", &mut entry.enabled);
                    compact_text(ui, "唯一 ID", &entry.id);
                    changed |= compact_text_edit(ui, "管理名称", &mut entry.name, false);
                    compact_combo(ui, "气泡类型", entry.bubble_type.label(), |ui| {
                        for value in BubbleType::ALL {
                            changed |= ui
                                .selectable_value(&mut entry.bubble_type, value, value.label())
                                .changed();
                        }
                    });
                    compact_combo(ui, "触发方式", entry.trigger_mode.label(), |ui| {
                        for value in BubbleTriggerMode::ALL {
                            changed |= ui
                                .selectable_value(&mut entry.trigger_mode, value, value.label())
                                .changed();
                        }
                    });

                    ui.add_space(8.0);
                    ui.label(RichText::new("文案内容").size(17.0).strong().color(BROWN));
                    changed |= optional_text_edit(ui, "标签文案", &mut entry.badge_text);
                    changed |= compact_text_edit(ui, "主文案", &mut entry.title_text, true);
                    changed |= optional_text_edit(ui, "副文案", &mut entry.subtitle_text);
                    changed |= optional_text_edit(ui, "按钮文案", &mut entry.action_text);

                    ui.add_space(8.0);
                    ui.label(RichText::new("触发控制").size(17.0).strong().color(BROWN));
                    changed |= compact_toggle(ui, "加入随机池", &mut entry.random_pool_enabled);
                    changed |= compact_drag_u32(
                        ui,
                        "冷却时间（秒）",
                        &mut entry.cooldown_seconds,
                        0..=86_400,
                    );
                    changed |= compact_drag_u32(ui, "权重", &mut entry.weight, 1..=1000);
                    changed |= optional_daily_limit(ui, &mut entry.max_per_day);

                    ui.add_space(8.0);
                    ui.label(RichText::new("显示与行为").size(17.0).strong().color(BROWN));
                    changed |= compact_toggle(ui, "显示关闭按钮", &mut entry.show_close_button);
                    changed |= compact_toggle(ui, "显示顶部标签", &mut entry.show_badge);
                    changed |= compact_toggle(ui, "显示底部按钮", &mut entry.show_action_button);
                    changed |= compact_toggle(ui, "显示爪印装饰", &mut entry.show_paw_decoration);
                    compact_combo(ui, "气泡尺寸", entry.size_preset.label(), |ui| {
                        for value in BubbleSizePreset::ALL {
                            changed |= ui
                                .selectable_value(&mut entry.size_preset, value, value.label())
                                .changed();
                        }
                    });
                    compact_combo(ui, "按钮行为", entry.action_behavior.label(), |ui| {
                        for value in BubbleActionBehavior::ALL {
                            changed |= ui
                                .selectable_value(&mut entry.action_behavior, value, value.label())
                                .changed();
                        }
                    });

                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        if pill_button(ui, "预览气泡", false).clicked() {
                            request_preview = true;
                        }
                        if pill_button(ui, "保存", false).clicked() {
                            request_save_notice = true;
                        }
                        if pill_button(ui, "恢复默认", false).clicked() {
                            request_reset = true;
                        }
                        if !entry.built_in && pill_button(ui, "删除", true).clicked() {
                            request_delete = true;
                        }
                    });
                    if entry.title_text.trim().is_empty() {
                        ui.colored_label(Color32::from_rgb(166, 55, 42), "主文案不能为空");
                    }
                },
            );
        });

        if request_add {
            self.selected_bubble = self.draft.bubble_content.add_custom();
            changed = true;
            self.notify("已新增自定义气泡。", false);
        }
        if request_preview {
            let entry = self.draft.bubble_content.entries[self.selected_bubble]
                .clone()
                .sanitized();
            *action = SettingsAction::PreviewBubble {
                config: self.draft.clone().sanitized(),
                entry,
            };
        }
        if request_save_notice {
            if self.draft.bubble_content.entries[self.selected_bubble]
                .title_text
                .trim()
                .is_empty()
            {
                self.notify("主文案不能为空，未保存。", true);
            } else {
                changed = true;
                self.notify("气泡内容已保存。", false);
            }
        }
        if request_reset {
            self.reset_bubble_confirmation = Some(self.selected_bubble);
        }
        if request_delete {
            self.delete_bubble_confirmation = Some(self.selected_bubble);
        }
        changed
    }

    fn bubble_confirmation_windows(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        if let Some(index) = self.reset_bubble_confirmation {
            egui::Window::new("恢复当前气泡")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ui.ctx(), |ui| {
                    ui.label("确定要恢复当前气泡的默认内容吗？");
                    ui.horizontal(|ui| {
                        if pill_button(ui, "取消", false).clicked() {
                            self.reset_bubble_confirmation = None;
                        }
                        if pill_button(ui, "确认恢复", true).clicked() {
                            if let Some(entry) =
                                self.draft.bubble_content.entries.get(index).cloned()
                            {
                                let replacement = BubbleContentConfig::default_for_id(&entry.id)
                                    .unwrap_or_else(|| BubbleEntryConfig {
                                        id: entry.id,
                                        ..Default::default()
                                    });
                                self.draft.bubble_content.entries[index] = replacement;
                                changed = true;
                                self.notify("已恢复当前气泡默认内容。", false);
                            }
                            self.reset_bubble_confirmation = None;
                        }
                    });
                });
        }
        if let Some(index) = self.delete_bubble_confirmation {
            egui::Window::new("删除气泡")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ui.ctx(), |ui| {
                    ui.label("确定要删除这个气泡吗？");
                    ui.horizontal(|ui| {
                        if pill_button(ui, "取消", false).clicked() {
                            self.delete_bubble_confirmation = None;
                        }
                        if pill_button(ui, "确认删除", true).clicked() {
                            if self
                                .draft
                                .bubble_content
                                .entries
                                .get(index)
                                .is_some_and(|entry| !entry.built_in)
                            {
                                self.draft.bubble_content.entries.remove(index);
                                self.selected_bubble = self.selected_bubble.saturating_sub(1);
                                changed = true;
                                self.notify("自定义气泡已删除。", false);
                            }
                            self.delete_bubble_confirmation = None;
                        }
                    });
                });
        }
        changed
    }
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = CREAM;
    style.visuals.window_fill = CREAM;
    style.visuals.extreme_bg_color = Color32::from_rgb(255, 247, 233);
    style.visuals.widgets.inactive.bg_fill = CREAM_DEEP;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, BROWN);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(255, 229, 194);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, BROWN);
    style.visuals.widgets.active.bg_fill = ORANGE_LIGHT;
    style.visuals.selection.bg_fill = ORANGE;
    style.visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    ctx.set_style(style);
}

fn load_embedded_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(ctx.load_texture(
        name,
        egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
        egui::TextureOptions::LINEAR,
    ))
}

fn round_icon_button(ui: &mut egui::Ui, text: &str, size: f32) -> egui::Response {
    ui.add_sized(
        [size, size],
        egui::Button::new(RichText::new(text).size(20.0).color(BROWN))
            .fill(CREAM_DEEP)
            .rounding(size / 2.0)
            .stroke(Stroke::new(1.0, ORANGE_LINE)),
    )
}

fn nav_button(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    ui.add_sized(
        [190.0, 48.0],
        egui::Button::new(RichText::new(label).size(17.0).strong().color(if selected {
            Color32::WHITE
        } else {
            BROWN
        }))
        .fill(if selected {
            ORANGE
        } else {
            Color32::TRANSPARENT
        })
        .rounding(15.0)
        .stroke(if selected {
            Stroke::new(1.0, ORANGE)
        } else {
            Stroke::NONE
        }),
    )
}

fn settings_card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(Color32::from_rgb(255, 252, 246))
        .rounding(18.0)
        .stroke(Stroke::new(1.0, Color32::from_rgb(244, 192, 132)))
        .inner_margin(egui::Margin::same(22.0))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let dash = 7.0;
            let mut x = rect.left() + 10.0;
            while x < rect.right() - 10.0 {
                ui.painter().line_segment(
                    [
                        egui::pos2(x, rect.top() + 10.0),
                        egui::pos2((x + 4.0).min(rect.right() - 10.0), rect.top() + 10.0),
                    ],
                    Stroke::new(1.0, Color32::from_rgb(246, 205, 154)),
                );
                x += dash;
            }
            add(ui);
        });
}

fn setting_row(ui: &mut egui::Ui, title: &str, description: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(17.0).strong().color(BROWN));
            ui.label(RichText::new(description).size(13.0).color(MUTED));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    });
    ui.add_space(7.0);
    ui.separator();
    ui.add_space(7.0);
}

fn setting_toggle(ui: &mut egui::Ui, title: &str, description: &str, value: &mut bool) -> bool {
    let mut changed = false;
    setting_row(ui, title, description, |ui| {
        changed = toggle(ui, value).changed()
    });
    changed
}

fn toggle(ui: &mut egui::Ui, value: &mut bool) -> egui::Response {
    let desired = egui::vec2(58.0, 30.0);
    let (rect, mut response) = ui.allocate_exact_size(desired, egui::Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool(response.id, *value);
    ui.painter().rect(
        rect,
        rect.height() / 2.0,
        if *value {
            ORANGE
        } else {
            Color32::from_rgb(235, 219, 199)
        },
        Stroke::new(1.0, ORANGE_LINE),
    );
    let radius = 12.0;
    let x = egui::lerp((rect.left() + 16.0)..=(rect.right() - 16.0), t);
    ui.painter().circle(
        egui::pos2(x, rect.center().y),
        radius,
        CREAM,
        Stroke::new(1.0, ORANGE),
    );
    response
}

fn setting_static(ui: &mut egui::Ui, title: &str, description: &str, value: &str) {
    setting_row(ui, title, description, |ui| {
        ui.label(RichText::new(value).size(15.0).color(BROWN));
    });
}

fn setting_static_interactive(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    value: &str,
) -> egui::Response {
    let mut response = None;
    setting_row(ui, title, description, |ui| {
        response = Some(
            ui.add(
                egui::Label::new(RichText::new(value).size(15.0).color(BROWN))
                    .sense(egui::Sense::click()),
            ),
        );
    });
    response.expect("interactive setting should render")
}

fn setting_slider<T: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    format: impl Fn(T) -> String,
) -> bool {
    let mut changed = false;
    setting_row(ui, title, description, |ui| {
        ui.label(RichText::new(format(*value)).color(BROWN));
        changed = ui
            .add_sized(
                [240.0, 22.0],
                egui::Slider::new(value, range).show_value(false),
            )
            .changed();
    });
    changed
}

fn compact_toggle(ui: &mut egui::Ui, label: &str, value: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(BROWN));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            changed = toggle(ui, value).changed();
        });
    });
    changed
}

fn compact_text(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(BROWN));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(value).size(12.0).color(MUTED));
        });
    });
}

fn compact_text_edit(ui: &mut egui::Ui, label: &str, value: &mut String, multiline: bool) -> bool {
    ui.label(RichText::new(label).size(12.0).color(MUTED));
    if multiline {
        ui.add_sized(
            [ui.available_width(), 48.0],
            egui::TextEdit::multiline(value),
        )
        .changed()
    } else {
        ui.add_sized(
            [ui.available_width(), 26.0],
            egui::TextEdit::singleline(value),
        )
        .changed()
    }
}

fn optional_text_edit(ui: &mut egui::Ui, label: &str, value: &mut Option<String>) -> bool {
    let mut text = value.clone().unwrap_or_default();
    let changed = compact_text_edit(ui, label, &mut text, false);
    if changed {
        *value = (!text.trim().is_empty()).then_some(text);
    }
    changed
}

fn compact_combo(ui: &mut egui::Ui, label: &str, selected: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(BROWN));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            egui::ComboBox::from_id_source(ui.next_auto_id())
                .selected_text(selected)
                .show_ui(ui, add);
        });
    });
}

fn compact_drag_u32(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(BROWN));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            changed = ui
                .add(egui::DragValue::new(value).range(range).speed(1.0))
                .changed();
        });
    });
    changed
}

fn optional_daily_limit(ui: &mut egui::Ui, value: &mut Option<u32>) -> bool {
    let mut enabled = value.is_some();
    let mut changed = false;
    ui.horizontal(|ui| {
        changed |= ui.checkbox(&mut enabled, "限制每日次数").changed();
        if enabled {
            let count = value.get_or_insert(1);
            changed |= ui
                .add(egui::DragValue::new(count).range(1..=1000))
                .changed();
        }
    });
    if !enabled && value.take().is_some() {
        changed = true;
    }
    changed
}

#[allow(clippy::too_many_arguments)]
fn reminder_section(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    enabled: &mut bool,
    interval: &mut u64,
    range: std::ops::RangeInclusive<u64>,
    message: &mut String,
    play_animation: &mut bool,
    repeat_count: &mut u32,
    animation_label: &str,
    trigger: impl FnOnce(),
) -> bool {
    let mut changed = setting_toggle(ui, title, description, enabled);
    changed |= setting_slider(
        ui,
        "提醒间隔",
        "下一轮提醒使用新间隔",
        interval,
        range,
        |v| format!("{v} 分钟"),
    );
    setting_row(ui, "提醒文字", "气泡中显示的内容", |ui| {
        changed |= ui
            .add_sized([300.0, 28.0], egui::TextEdit::singleline(message))
            .changed();
    });
    changed |= setting_toggle(ui, "提醒动作", animation_label, play_animation);
    changed |= setting_slider(
        ui,
        "动作循环",
        "一次提醒的完整动作次数",
        repeat_count,
        1..=12,
        |v| format!("{v} 次"),
    );
    setting_row(ui, "立即测试", "不改变当前定时进度", |ui| {
        if pill_button(ui, "立即触发", false).clicked() {
            trigger();
        }
    });
    changed
}

fn pill_button(ui: &mut egui::Ui, text: &str, danger: bool) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).strong().color(if danger {
            Color32::from_rgb(137, 49, 36)
        } else {
            BROWN
        }))
        .fill(if danger {
            Color32::from_rgb(255, 224, 211)
        } else {
            Color32::from_rgb(255, 231, 199)
        })
        .rounding(14.0)
        .stroke(Stroke::new(1.0, ORANGE_LINE)),
    )
}

fn shortcut_row(ui: &mut egui::Ui, title: &str, button: &str, run: impl FnOnce()) {
    setting_row(ui, title, "调用小狐当前已有功能", |ui| {
        if pill_button(ui, button, false).clicked() {
            run();
        }
    });
}

fn info_box(ui: &mut egui::Ui, text: &str) {
    egui::Frame::none()
        .fill(Color32::from_rgb(255, 238, 210))
        .rounding(12.0)
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(BROWN));
        });
    ui.add_space(14.0);
}
