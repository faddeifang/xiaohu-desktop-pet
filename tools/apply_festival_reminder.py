from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8")


def write(path: str, content: str) -> None:
    target = ROOT / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(content, encoding="utf-8")


def replace_once(path: str, old: str, new: str) -> None:
    content = read(path)
    count = content.count(old)
    if count != 1:
        raise RuntimeError(f"expected exactly one match in {path}, got {count}: {old[:120]!r}")
    write(path, content.replace(old, new, 1))


festival_module = r'''use crate::bubble_content::{
    BubbleActionBehavior, BubbleEntryConfig, BubbleSizePreset, BubbleTriggerMode, BubbleType,
};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub const BIRTHDAY_REMINDER_ID: &str = "birthday";
pub const DEFAULT_REPEAT_AFTER_MINUTES: u32 = 120;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FestivalRepeatMode {
    #[default]
    Yearly,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FestivalReminderConfig {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub title_text: String,
    pub subtitle_text: String,
    pub action_text: String,
    pub repeat_mode: FestivalRepeatMode,
    pub built_in: bool,
    pub same_day_repeat_enabled: bool,
    pub repeat_after_minutes: u32,
}

impl FestivalReminderConfig {
    pub fn birthday() -> Self {
        Self {
            id: BIRTHDAY_REMINDER_ID.to_owned(),
            name: "生日提醒".to_owned(),
            enabled: true,
            month: 10,
            day: 1,
            hour: 9,
            minute: 0,
            title_text: "{owner_name}，生日快乐呀！".to_owned(),
            subtitle_text:
                "今天的{pet_name}会一直陪着你，愿你新的一岁每天都有好心情～".to_owned(),
            action_text: "谢谢小狐".to_owned(),
            repeat_mode: FestivalRepeatMode::Yearly,
            built_in: true,
            same_day_repeat_enabled: true,
            repeat_after_minutes: DEFAULT_REPEAT_AFTER_MINUTES,
        }
    }

    pub fn sanitized(mut self) -> Self {
        let fallback = Self::birthday();
        self.id = self.id.trim().to_owned();
        self.name = self.name.trim().to_owned();
        self.title_text = self.title_text.trim().to_owned();
        self.subtitle_text = self.subtitle_text.trim().to_owned();
        self.action_text = self.action_text.trim().to_owned();
        if self.id.is_empty() {
            self.id = fallback.id;
        }
        if self.name.is_empty() {
            self.name = fallback.name;
        }
        if self.title_text.is_empty() {
            self.title_text = fallback.title_text;
        }
        self.month = self.month.clamp(1, 12);
        self.day = self.day.clamp(1, max_day_for_month(self.month));
        self.hour = self.hour.min(23);
        self.minute = self.minute.min(59);
        self.repeat_after_minutes = self.repeat_after_minutes.clamp(15, 720);
        self
    }

    pub fn to_bubble_entry(&self) -> BubbleEntryConfig {
        BubbleEntryConfig {
            id: format!("festival_{}", self.id),
            enabled: true,
            built_in: self.built_in,
            name: self.name.clone(),
            bubble_type: BubbleType::Reminder,
            trigger_mode: BubbleTriggerMode::ManualOnly,
            badge_text: Some(self.name.clone()),
            title_text: self.title_text.clone(),
            subtitle_text: (!self.subtitle_text.is_empty()).then(|| self.subtitle_text.clone()),
            action_text: (!self.action_text.is_empty()).then(|| self.action_text.clone()),
            random_pool_enabled: false,
            cooldown_seconds: 0,
            weight: 1,
            max_per_day: None,
            show_close_button: true,
            show_badge: true,
            show_action_button: !self.action_text.is_empty(),
            show_paw_decoration: true,
            size_preset: BubbleSizePreset::Large,
            action_behavior: BubbleActionBehavior::CloseBubble,
            animation_hint: None,
            reset_timer_on_action: false,
            allow_during_settings: false,
        }
    }
}

impl Default for FestivalReminderConfig {
    fn default() -> Self {
        Self::birthday()
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FestivalReminderRuntimeRecord {
    pub reminder_id: String,
    pub last_triggered_year: Option<i32>,
    pub last_triggered_month: Option<u8>,
    pub last_triggered_day: Option<u8>,
    pub last_triggered_minute_of_day: Option<u16>,
    pub same_day_repeat_sent: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FestivalReminderSettings {
    pub reminders: Vec<FestivalReminderConfig>,
    pub records: Vec<FestivalReminderRuntimeRecord>,
}

impl Default for FestivalReminderSettings {
    fn default() -> Self {
        Self {
            reminders: vec![FestivalReminderConfig::birthday()],
            records: Vec::new(),
        }
    }
}

impl FestivalReminderSettings {
    pub fn sanitized(mut self) -> Self {
        self.reminders = self
            .reminders
            .into_iter()
            .map(FestivalReminderConfig::sanitized)
            .collect();
        if !self
            .reminders
            .iter()
            .any(|reminder| reminder.id == BIRTHDAY_REMINDER_ID)
        {
            self.reminders.insert(0, FestivalReminderConfig::birthday());
        }
        let mut seen = std::collections::HashSet::new();
        self.reminders.retain(|reminder| seen.insert(reminder.id.clone()));
        self.records
            .retain(|record| self.reminders.iter().any(|item| item.id == record.reminder_id));
        self
    }

    pub fn next_due(&self, now: LocalDateTime) -> Option<FestivalDue> {
        self.reminders.iter().find_map(|reminder| {
            if !reminder.enabled || reminder.repeat_mode != FestivalRepeatMode::Yearly {
                return None;
            }
            if !is_valid_date(now.year, reminder.month, reminder.day)
                || now.month != reminder.month
                || now.day != reminder.day
            {
                return None;
            }
            let record = self
                .records
                .iter()
                .find(|record| record.reminder_id == reminder.id);
            let primary_sent = record
                .and_then(|record| record.last_triggered_year)
                .is_some_and(|year| year == now.year);
            if !primary_sent && now.minute_of_day() >= reminder.minute_of_day() {
                return Some(FestivalDue {
                    reminder: reminder.clone(),
                    kind: FestivalDueKind::Primary,
                    occurred_at: now,
                });
            }
            let record = record?;
            if primary_sent
                && reminder.same_day_repeat_enabled
                && !record.same_day_repeat_sent
                && record.last_triggered_month == Some(now.month)
                && record.last_triggered_day == Some(now.day)
            {
                let first_minute = record.last_triggered_minute_of_day? as u32;
                let repeat_minute = first_minute.saturating_add(reminder.repeat_after_minutes);
                if repeat_minute < 24 * 60 && now.minute_of_day() as u32 >= repeat_minute {
                    return Some(FestivalDue {
                        reminder: reminder.clone(),
                        kind: FestivalDueKind::SameDayRepeat,
                        occurred_at: now,
                    });
                }
            }
            None
        })
    }

    pub fn mark_triggered(&mut self, due: &FestivalDue) {
        let record = if let Some(index) = self
            .records
            .iter()
            .position(|record| record.reminder_id == due.reminder.id)
        {
            &mut self.records[index]
        } else {
            self.records.push(FestivalReminderRuntimeRecord {
                reminder_id: due.reminder.id.clone(),
                ..Default::default()
            });
            self.records.last_mut().expect("record was just inserted")
        };
        match due.kind {
            FestivalDueKind::Primary => {
                record.last_triggered_year = Some(due.occurred_at.year);
                record.last_triggered_month = Some(due.occurred_at.month);
                record.last_triggered_day = Some(due.occurred_at.day);
                record.last_triggered_minute_of_day = Some(due.occurred_at.minute_of_day());
                record.same_day_repeat_sent = false;
            }
            FestivalDueKind::SameDayRepeat => {
                record.same_day_repeat_sent = true;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FestivalDueKind {
    Primary,
    SameDayRepeat,
}

#[derive(Clone, Debug)]
pub struct FestivalDue {
    pub reminder: FestivalReminderConfig,
    pub kind: FestivalDueKind,
    pub occurred_at: LocalDateTime,
}

#[derive(Debug, Default)]
pub struct FestivalReminderScheduler {
    last_checked_minute: Option<(i32, u8, u8, u8, u8)>,
}

impl FestivalReminderScheduler {
    pub fn take_due(
        &mut self,
        settings: &FestivalReminderSettings,
        now: LocalDateTime,
    ) -> Option<FestivalDue> {
        let key = (now.year, now.month, now.day, now.hour, now.minute);
        if self.last_checked_minute == Some(key) {
            return None;
        }
        self.last_checked_minute = Some(key);
        settings.next_due(now)
    }

    pub fn reset(&mut self) {
        self.last_checked_minute = None;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalDateTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

impl LocalDateTime {
    pub fn now() -> Self {
        local_now()
    }

    pub fn minute_of_day(self) -> u16 {
        self.hour as u16 * 60 + self.minute as u16
    }
}

pub fn max_day_for_month(month: u8) -> u8 {
    match month {
        2 => 29,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub fn is_valid_month_day(month: u8, day: u8) -> bool {
    (1..=12).contains(&month) && (1..=max_day_for_month(month)).contains(&day)
}

pub fn is_valid_date(year: i32, month: u8, day: u8) -> bool {
    if !is_valid_month_day(month, day) {
        return false;
    }
    day <= days_in_month(year, month)
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

#[cfg(windows)]
fn local_now() -> LocalDateTime {
    #[repr(C)]
    struct WindowsSystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        #[link_name = "GetLocalTime"]
        fn get_local_time(value: *mut WindowsSystemTime);
    }
    let mut value = WindowsSystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe { get_local_time(&mut value) };
    LocalDateTime {
        year: value.year as i32,
        month: value.month as u8,
        day: value.day as u8,
        hour: value.hour as u8,
        minute: value.minute as u8,
    }
}

#[cfg(not(windows))]
fn local_now() -> LocalDateTime {
    let total_minutes = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 60;
    let days = (total_minutes / 1440) as i64;
    let minute_of_day = (total_minutes % 1440) as u16;
    let (year, month, day) = civil_from_days(days);
    LocalDateTime {
        year,
        month,
        day,
        hour: (minute_of_day / 60) as u8,
        minute: (minute_of_day % 60) as u8,
    }
}

#[cfg(not(windows))]
fn civil_from_days(days_since_epoch: i64) -> (i32, u8, u8) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524
        - day_of_era / 146_096)
        / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += if month <= 2 { 1 } else { 0 };
    (year as i32, month as u8, day as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> LocalDateTime {
        LocalDateTime {
            year,
            month,
            day,
            hour,
            minute,
        }
    }

    #[test]
    fn birthday_defaults_match_contract() {
        let birthday = FestivalReminderConfig::birthday();
        assert!(birthday.enabled);
        assert_eq!((birthday.month, birthday.day), (10, 1));
        assert_eq!((birthday.hour, birthday.minute), (9, 0));
        assert_eq!(birthday.repeat_after_minutes, 120);
        assert!(birthday.same_day_repeat_enabled);
    }

    #[test]
    fn yearly_primary_triggers_once_and_late_start_is_allowed() {
        let mut settings = FestivalReminderSettings::default();
        assert!(settings.next_due(at(2026, 10, 1, 8, 59)).is_none());
        let due = settings
            .next_due(at(2026, 10, 1, 23, 0))
            .expect("late start on the same date should trigger");
        assert_eq!(due.kind, FestivalDueKind::Primary);
        settings.mark_triggered(&due);
        assert!(settings.next_due(at(2026, 10, 1, 23, 1)).is_none());
        assert!(settings.next_due(at(2026, 10, 2, 9, 0)).is_none());
        assert!(settings.next_due(at(2027, 10, 1, 9, 0)).is_some());
    }

    #[test]
    fn same_day_repeat_occurs_once_after_two_hours() {
        let mut settings = FestivalReminderSettings::default();
        let first = settings.next_due(at(2026, 10, 1, 9, 0)).unwrap();
        settings.mark_triggered(&first);
        assert!(settings.next_due(at(2026, 10, 1, 10, 59)).is_none());
        let repeat = settings.next_due(at(2026, 10, 1, 11, 0)).unwrap();
        assert_eq!(repeat.kind, FestivalDueKind::SameDayRepeat);
        settings.mark_triggered(&repeat);
        assert!(settings.next_due(at(2026, 10, 1, 13, 0)).is_none());
    }

    #[test]
    fn february_twenty_ninth_skips_non_leap_years() {
        let mut settings = FestivalReminderSettings::default();
        settings.reminders[0].month = 2;
        settings.reminders[0].day = 29;
        assert!(settings.next_due(at(2025, 2, 28, 12, 0)).is_none());
        assert!(settings.next_due(at(2025, 2, 29, 12, 0)).is_none());
        assert!(settings.next_due(at(2028, 2, 29, 9, 0)).is_some());
    }
}
'''
write("src/festival_reminder.rs", festival_module)

replace_once(
    "src/main.rs",
    "mod dialogue;\nmod hide_mode;",
    "mod dialogue;\nmod festival_reminder;\nmod hide_mode;",
)

replace_once(
    "src/settings.rs",
    "use crate::bubble_content::{BubbleContentConfig, BubbleEntryConfig};\n",
    "use crate::bubble_content::{BubbleContentConfig, BubbleEntryConfig};\nuse crate::festival_reminder::FestivalReminderSettings;\n",
)
replace_once(
    "src/settings.rs",
    "    pub hunger_reminder: HungerReminderConfig,\n    pub hide_mode: HideModeConfig,",
    "    pub hunger_reminder: HungerReminderConfig,\n    pub festival_reminders: FestivalReminderSettings,\n    pub hide_mode: HideModeConfig,",
)
replace_once(
    "src/settings.rs",
    "        self.hide_mode.hole_scale = self.hide_mode.hole_scale.clamp(0.5, 2.0);",
    "        self.festival_reminders = self.festival_reminders.sanitized();\n        self.hide_mode.hole_scale = self.hide_mode.hole_scale.clamp(0.5, 2.0);",
)
replace_once(
    "src/settings.rs",
    "        assert_eq!(config.hunger_reminder.repeat_count, 4);\n",
    "        assert_eq!(config.hunger_reminder.repeat_count, 4);\n        let birthday = &config.festival_reminders.reminders[0];\n        assert_eq!(birthday.id, \"birthday\");\n        assert_eq!((birthday.month, birthday.day), (10, 1));\n        assert_eq!((birthday.hour, birthday.minute), (9, 0));\n",
)

replace_once(
    "src/settings_window.rs",
    "use crate::settings::{\n    AppConfig, BubbleStyle, PetName, APP_DISPLAY_VERSION, APP_NAME, FPS_OPTIONS,\n};",
    "use crate::festival_reminder::{\n    is_valid_month_day, max_day_for_month, FestivalReminderConfig, FestivalReminderSettings,\n};\nuse crate::settings::{\n    AppConfig, BubbleStyle, PetName, APP_DISPLAY_VERSION, APP_NAME, FPS_OPTIONS,\n};",
)
replace_once(
    "src/settings_window.rs",
    "    Reminders,\n    Shortcuts,",
    "    Reminders,\n    FestivalReminders,\n    Shortcuts,",
)
replace_once(
    "src/settings_window.rs",
    "    TriggerHungerReminder,\n    PreviewBubble {",
    "    TriggerHungerReminder,\n    PreviewFestivalReminder {\n        config: AppConfig,\n        reminder: FestivalReminderConfig,\n    },\n    PreviewBubble {",
)
replace_once(
    "src/settings_window.rs",
    "    selected_bubble: usize,\n",
    "    selected_bubble: usize,\n    selected_festival: usize,\n",
)
replace_once(
    "src/settings_window.rs",
    "            selected_bubble: 0,\n",
    "            selected_bubble: 0,\n            selected_festival: 0,\n",
)
replace_once(
    "src/settings_window.rs",
    "                    (AdminSettingsTab::Reminders, \"提醒设置\"),\n                    (AdminSettingsTab::Shortcuts, \"快捷键\"),",
    "                    (AdminSettingsTab::Reminders, \"提醒设置\"),\n                    (AdminSettingsTab::FestivalReminders, \"节日提醒\"),\n                    (AdminSettingsTab::Shortcuts, \"快捷键\"),",
)
replace_once(
    "src/settings_window.rs",
    "                AdminSettingsTab::Reminders => \"提醒设置\",\n                AdminSettingsTab::Shortcuts => \"快捷键\",",
    "                AdminSettingsTab::Reminders => \"提醒设置\",\n                AdminSettingsTab::FestivalReminders => \"节日提醒\",\n                AdminSettingsTab::Shortcuts => \"快捷键\",",
)
replace_once(
    "src/settings_window.rs",
    "                (SettingsMode::Normal, NormalSettingsTab::Interaction, _) => {",
    "                (SettingsMode::Admin, _, AdminSettingsTab::FestivalReminders) => {\n                    changed |= self.festival_reminder_editor(ui, action);\n                }\n                (SettingsMode::Normal, NormalSettingsTab::Interaction, _) => {",
)

festival_editor = r'''
    fn festival_reminder_editor(
        &mut self,
        ui: &mut egui::Ui,
        action: &mut SettingsAction,
    ) -> bool {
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
        self.selected_festival = self
            .selected_festival
            .min(self.draft.festival_reminders.reminders.len().saturating_sub(1));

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
                        let status = if reminder.enabled { "已启用" } else { "已禁用" };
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
                                egui::SelectableLabel::new(
                                    self.selected_festival == index,
                                    text,
                                ),
                            )
                            .clicked()
                        {
                            self.selected_festival = index;
                        }
                    }
                    ui.add_space(12.0);
                    info_box(ui, "首版内置生日提醒。数据结构已支持后续增加春节、纪念日等项目。");
                },
            );
            ui.separator();
            ui.add_space(10.0);
            ui.allocate_ui_with_layout(
                egui::vec2((ui.available_width() - 10.0).max(390.0), 520.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let reminder = &mut self.draft.festival_reminders.reminders
                        [self.selected_festival];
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
                    changed |= compact_toggle(
                        ui,
                        "当日再次提醒",
                        &mut reminder.same_day_repeat_enabled,
                    );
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
                    changed |=
                        compact_text_edit(ui, "副文案", &mut reminder.subtitle_text, true);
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

'''
replace_once(
    "src/settings_window.rs",
    "    fn bubble_content_editor(&mut self, ui: &mut egui::Ui, action: &mut SettingsAction) -> bool {",
    festival_editor + "    fn bubble_content_editor(&mut self, ui: &mut egui::Ui, action: &mut SettingsAction) -> bool {",
)

replace_once(
    "src/speech_bubble.rs",
    "    HungerReminder,\n    SettingsEntry,",
    "    HungerReminder,\n    FestivalReminder,\n    SettingsEntry,",
)
replace_once(
    "src/speech_bubble.rs",
    "    Settings,\n    Health,",
    "    Settings,\n    Festival,\n    Health,",
)
replace_once(
    "src/speech_bubble.rs",
    "    RestPet,\n}",
    "    RestPet,\n    AcknowledgeFestival,\n}",
)
replace_once(
    "src/speech_bubble.rs",
    "    /// greater priority. Hunger > health > settings > ordinary.",
    "    /// greater priority. Hunger > health > festival > settings > ordinary.",
)
replace_once(
    "src/speech_bubble.rs",
    "            BubblePriority::Settings => BubbleKind::SettingsEntry,\n            BubblePriority::Health => BubbleKind::HealthReminder,",
    "            BubblePriority::Settings => BubbleKind::SettingsEntry,\n            BubblePriority::Festival => BubbleKind::FestivalReminder,\n            BubblePriority::Health => BubbleKind::HealthReminder,",
)
replace_once(
    "src/speech_bubble.rs",
    "    #[cfg(test)]\n    pub fn show_settings_entry(&mut self) -> bool {",
    r'''    pub fn show_festival_entry(&mut self, entry: BubbleEntryConfig) -> bool {
        if self.entry.is_some() && BubblePriority::Festival < self.priority {
            return false;
        }
        self.entry = Some(entry.sanitized());
        self.kind = BubbleKind::FestivalReminder;
        self.priority = BubblePriority::Festival;
        self.shown_at = Instant::now();
        true
    }

    #[cfg(test)]
    pub fn show_settings_entry(&mut self) -> bool {''',
)
replace_once(
    "src/speech_bubble.rs",
    "            && self.kind != BubbleKind::SettingsEntry\n",
    "            && self.kind != BubbleKind::SettingsEntry\n            && self.kind != BubbleKind::FestivalReminder\n",
)
replace_once(
    "src/speech_bubble.rs",
    "        if config.bubble_style == BubbleStyle::Simple {",
    "        if config.bubble_style == BubbleStyle::Simple\n            && self.kind != BubbleKind::FestivalReminder\n        {",
)
replace_once(
    "src/speech_bubble.rs",
    "                bubble_ui::paint_bubble_chrome(ui, card_rect, alpha, entry.show_paw_decoration);",
    "                if self.kind == BubbleKind::FestivalReminder {\n                    bubble_ui::paint_festival_bubble_chrome(\n                        ui,\n                        card_rect,\n                        alpha,\n                        entry.show_paw_decoration,\n                    );\n                } else {\n                    bubble_ui::paint_bubble_chrome(\n                        ui,\n                        card_rect,\n                        alpha,\n                        entry.show_paw_decoration,\n                    );\n                }",
)
replace_once(
    "src/speech_bubble.rs",
    "                            if response.clicked() {\n                                action = action_from_behavior(&entry);\n                                if entry.action_behavior != BubbleActionBehavior::None {\n                                    self.hide();\n                                }\n                            }",
    "                            if response.clicked() {\n                                if self.kind == BubbleKind::FestivalReminder {\n                                    action = BubbleAction::AcknowledgeFestival;\n                                    self.hide();\n                                } else {\n                                    action = action_from_behavior(&entry);\n                                    if entry.action_behavior != BubbleActionBehavior::None {\n                                        self.hide();\n                                    }\n                                }\n                            }",
)

festival_chrome = r'''

pub fn paint_festival_bubble_chrome(
    ui: &egui::Ui,
    rect: egui::Rect,
    alpha: u8,
    show_paw_decoration: bool,
) {
    let body = bubble_body_rect(rect);
    let outline = build_bubble_outline(body, BODY_RADIUS, BubbleTail::bottom_right(body));
    for (offset, divisor) in [(egui::vec2(0.0, 7.0), 9), (egui::vec2(0.0, 3.5), 14)] {
        paint_outline_fill(
            ui,
            &outline
                .iter()
                .map(|point| *point + offset)
                .collect::<Vec<_>>(),
            Color32::from_rgba_unmultiplied(173, 91, 38, alpha / divisor),
        );
    }
    paint_outline_fill(
        ui,
        &outline,
        with_alpha(Color32::from_rgb(255, 244, 229), alpha),
    );
    ui.painter().add(Shape::Path(PathShape {
        points: outline,
        closed: true,
        fill: Color32::TRANSPARENT,
        stroke: Stroke::new(1.35, with_alpha(Color32::from_rgb(232, 153, 48), alpha)).into(),
    }));
    paint_inner_stitch(
        ui,
        body.shrink(7.0),
        with_alpha(Color32::from_rgb(238, 173, 92), alpha / 2),
    );
    paint_sparkle(
        ui,
        body.left_top() + egui::vec2(18.0, 16.0),
        5.5,
        with_alpha(Color32::from_rgb(242, 166, 47), alpha * 3 / 4),
    );
    paint_sparkle(
        ui,
        body.right_top() + egui::vec2(-35.0, 20.0),
        3.8,
        with_alpha(Color32::from_rgb(235, 127, 105), alpha * 2 / 3),
    );
    if show_paw_decoration {
        let paw_scale = (body.width() / CARD_WIDTH).clamp(1.0, 1.2);
        paint_paw(
            ui,
            egui::pos2(
                body.left() + 18.0 * paw_scale,
                body.bottom() - 14.0 * paw_scale,
            ),
            16.0 * paw_scale,
            with_alpha(Color32::from_rgb(235, 153, 76), alpha / 3),
            with_alpha(Color32::from_rgb(188, 91, 44), alpha / 2),
        );
    }
}

fn paint_sparkle(ui: &egui::Ui, center: egui::Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.15, color);
    ui.painter().line_segment(
        [center - egui::vec2(size, 0.0), center + egui::vec2(size, 0.0)],
        stroke,
    );
    ui.painter().line_segment(
        [center - egui::vec2(0.0, size), center + egui::vec2(0.0, size)],
        stroke,
    );
    let diagonal = size * 0.55;
    ui.painter().line_segment(
        [
            center - egui::vec2(diagonal, diagonal),
            center + egui::vec2(diagonal, diagonal),
        ],
        Stroke::new(0.8, color),
    );
    ui.painter().line_segment(
        [
            center + egui::vec2(diagonal, -diagonal),
            center + egui::vec2(-diagonal, diagonal),
        ],
        Stroke::new(0.8, color),
    );
}
'''
replace_once(
    "src/bubble_ui.rs",
    "pub fn paint_simple_bubble_chrome(ui: &egui::Ui, outer_rect: egui::Rect, alpha: u8) {",
    festival_chrome + "\npub fn paint_simple_bubble_chrome(ui: &egui::Ui, outer_rect: egui::Rect, alpha: u8) {",
)

replace_once(
    "src/app.rs",
    "use crate::dialogue::{DialogueBook, DialogueKind};\n",
    "use crate::dialogue::{DialogueBook, DialogueKind};\nuse crate::festival_reminder::{\n    FestivalDue, FestivalReminderConfig, FestivalReminderScheduler, LocalDateTime,\n};\n",
)
replace_once(
    "src/app.rs",
    "    scheduler: ReminderScheduler,\n    pending_health: bool,",
    "    scheduler: ReminderScheduler,\n    festival_scheduler: FestivalReminderScheduler,\n    pending_festival: Option<FestivalDue>,\n    pending_health: bool,",
)
replace_once(
    "src/app.rs",
    "            scheduler: ReminderScheduler::new(),\n            pending_health: false,",
    "            scheduler: ReminderScheduler::new(),\n            festival_scheduler: FestivalReminderScheduler::default(),\n            pending_festival: None,\n            pending_health: false,",
)
replace_once(
    "src/app.rs",
    "            \"settings\" => {",
    "            \"festival\" => {\n                if let Some(reminder) = self\n                    .config\n                    .festival_reminders\n                    .reminders\n                    .first()\n                    .cloned()\n                {\n                    self.show_festival_reminder(&reminder);\n                }\n            }\n            \"settings\" => {",
)

festival_app_methods = r'''
    fn show_festival_reminder(&mut self, reminder: &FestivalReminderConfig) -> bool {
        if !self.config.speech.bubble_enabled {
            return false;
        }
        let entry = self
            .config
            .render_bubble_entry(reminder.to_bubble_entry());
        self.bubble.show_festival_entry(entry)
    }

    fn process_pending_festival(&mut self, ctx: &egui::Context) {
        if self.reminder_blocked()
            || !self.pet_visible
            || self.hide_mode.is_hidden()
            || !self.config.speech.bubble_enabled
        {
            return;
        }
        let Some(due) = self.pending_festival.clone() else {
            return;
        };
        if self.show_festival_reminder(&due.reminder) {
            self.config.festival_reminders.mark_triggered(&due);
            self.pending_festival = None;
            self.save_config();
            self.resize_for_content(ctx);
            ctx.request_repaint();
        }
    }

'''
replace_once(
    "src/app.rs",
    "    fn queue_reminder(&mut self, kind: ReminderKind) {",
    festival_app_methods + "    fn queue_reminder(&mut self, kind: ReminderKind) {",
)
replace_once(
    "src/app.rs",
    "                self.config = config;\n",
    "                self.config = config;\n                self.festival_scheduler.reset();\n",
)
replace_once(
    "src/app.rs",
    "                self.scheduler.reset();\n",
    "                self.scheduler.reset();\n                self.festival_scheduler.reset();\n                self.pending_festival = None;\n",
)
replace_once(
    "src/app.rs",
    "            SettingsAction::PreviewBubble { config, entry } => {",
    "            SettingsAction::PreviewFestivalReminder { config, reminder } => {\n                let entry = config.render_bubble_entry(reminder.to_bubble_entry());\n                self.bubble.show_festival_entry(entry);\n                self.resize_for_content(ctx);\n                ctx.request_repaint();\n            }\n            SettingsAction::PreviewBubble { config, entry } => {",
)
replace_once(
    "src/app.rs",
    "        self.scheduler\n            .sync(&self.config.health_reminder, &self.config.hunger_reminder);",
    "        if self.pending_festival.is_none() {\n            self.pending_festival = self.festival_scheduler.take_due(\n                &self.config.festival_reminders,\n                LocalDateTime::now(),\n            );\n        }\n        if self\n            .config\n            .festival_reminders\n            .reminders\n            .iter()\n            .any(|reminder| reminder.enabled)\n        {\n            ctx.request_repaint_after(Duration::from_secs(30));\n        }\n        self.scheduler\n            .sync(&self.config.health_reminder, &self.config.hunger_reminder);",
)
replace_once(
    "src/app.rs",
    "        self.process_pending_reminder(ctx);\n        self.bubble.update_timeout",
    "        self.process_pending_reminder(ctx);\n        self.process_pending_festival(ctx);\n        self.bubble.update_timeout",
)
replace_once(
    "src/app.rs",
    "                        BubbleAction::RestPet => self.enter_hide_mode(ctx),\n",
    "                        BubbleAction::RestPet => self.enter_hide_mode(ctx),\n                        BubbleAction::AcknowledgeFestival => {}\n",
)

handoff = r'''# 小狐桌宠：节日提醒分支交接

更新时间：2026-06-24
分支：`feature/festival-reminder`

## 实现范围

- 管理员设置新增独立“节日提醒”页。
- 内置生日提醒，默认每年 10 月 1 日 09:00。
- 支持启用、名称、日期、时间、主文案、副文案、操作按钮文字编辑。
- 支持当日再次提醒，默认首次显示 120 分钟后再提醒一次。
- 主提醒按年度去重；同日补充提醒最多一次。
- 当天晚于设定时间启动会补发，第二天不补发。
- 2 月 29 日只在闰年触发。
- 预览不写入正式触发记录。
- 节日气泡强制使用暖色卡片结构，使用独立暖金/浅橙粉外观，不受全局简洁气泡选择影响。
- 节日气泡不会按普通气泡超时关闭。
- 节日优先级高于普通与设置气泡，低于健康和饥饿提醒；高优先级提醒存在时保持待显示状态。

## 配置兼容

`AppConfig` 新增 `festival_reminders`，使用 `#[serde(default)]` 兼容旧配置。缺失生日提醒时，清洗阶段自动补齐默认生日提醒。

## 运行记录

每条提醒记录：

- `last_triggered_year`
- 首次触发月、日和分钟
- 当日再次提醒是否已经发送

预览不会修改记录。

## 验证

合并前执行：

```powershell
cargo fmt --check
cargo check
cargo test
```

视觉验收仍需在 Windows 实际运行：

```powershell
$env:XIAOHU_PET_OPEN_SETTINGS="1"
cargo run
```

气泡预览：

```powershell
$env:XIAOHU_PET_PREVIEW_BUBBLE="festival"
cargo run
```
'''
write("docs/codex/handoff/HANDOFF-2026-06-24-festival-reminder.md", handoff)

print("festival reminder changes applied")
