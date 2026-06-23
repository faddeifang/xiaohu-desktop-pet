use crate::settings::{AppConfig, SCALE_OPTIONS};
use eframe::egui;

#[derive(Clone, Debug)]
pub enum MenuAction {
    None,
    ToggleVisible,
    ToggleTopmost,
    ToggleBubble,
    ToggleHoverSpeech,
    SpeakNow,
    ToggleHealthReminder,
    TriggerHealthReminder,
    ToggleHungerReminder,
    TriggerHungerReminder,
    EnterHideMode,
    ExitHideMode,
    OpenSettings,
    ToggleAutostart,
    ToggleFreeResize,
    SetScale(f32),
    ResetScale,
    ResetConfig,
    Exit,
}

pub fn context_menu(
    response: &egui::Response,
    config: &AppConfig,
    pet_visible: bool,
    hidden: bool,
) -> MenuAction {
    let mut action = MenuAction::None;
    response.context_menu(|ui| {
        if ui
            .button(if pet_visible {
                "隐藏桌宠"
            } else {
                "显示桌宠"
            })
            .clicked()
        {
            action = MenuAction::ToggleVisible;
            ui.close_menu();
        }
        let mut always_on_top = config.window.always_on_top;
        if ui.checkbox(&mut always_on_top, "置顶").clicked() {
            action = MenuAction::ToggleTopmost;
            ui.close_menu();
        }
        let mut bubble_enabled = config.speech.bubble_enabled;
        if ui
            .add_enabled(true, egui::Checkbox::new(&mut bubble_enabled, "说话气泡"))
            .clicked()
        {
            action = MenuAction::ToggleBubble;
            ui.close_menu();
        }
        let mut hover_enabled = config.speech.hover_random_speech_enabled;
        if ui
            .add_enabled(
                config.speech.bubble_enabled,
                egui::Checkbox::new(&mut hover_enabled, "鼠标悬停说话"),
            )
            .clicked()
        {
            action = MenuAction::ToggleHoverSpeech;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                config.speech.bubble_enabled,
                egui::Button::new("立即说一句"),
            )
            .clicked()
        {
            action = MenuAction::SpeakNow;
            ui.close_menu();
        }

        ui.separator();
        let mut health_enabled = config.health_reminder.enabled;
        if ui.checkbox(&mut health_enabled, "头部活动提醒").clicked() {
            action = MenuAction::ToggleHealthReminder;
            ui.close_menu();
        }
        if ui.button("立即播放头部活动提醒").clicked() {
            action = MenuAction::TriggerHealthReminder;
            ui.close_menu();
        }
        let mut hunger_enabled = config.hunger_reminder.enabled;
        if ui.checkbox(&mut hunger_enabled, "饥饿提醒").clicked() {
            action = MenuAction::ToggleHungerReminder;
            ui.close_menu();
        }
        if ui.button("立即播放饥饿提醒").clicked() {
            action = MenuAction::TriggerHungerReminder;
            ui.close_menu();
        }

        ui.separator();
        if ui
            .add_enabled(
                !hidden && config.hide_mode.enabled,
                egui::Button::new("藏进洞里"),
            )
            .clicked()
        {
            action = MenuAction::EnterHideMode;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                hidden && config.hide_mode.enabled,
                egui::Button::new("从洞里出来"),
            )
            .clicked()
        {
            action = MenuAction::ExitHideMode;
            ui.close_menu();
        }

        ui.separator();
        if ui.button("设置").clicked() {
            action = MenuAction::OpenSettings;
            ui.close_menu();
        }
        let mut auto_start = config.startup.auto_start;
        if ui.checkbox(&mut auto_start, "开机自启").clicked() {
            action = MenuAction::ToggleAutostart;
            ui.close_menu();
        }

        ui.separator();
        ui.label("缩放比例");
        for scale in SCALE_OPTIONS {
            if ui
                .selectable_label(
                    (config.window.scale - scale).abs() < 0.001,
                    format!("{}%", (scale * 100.0) as u32),
                )
                .clicked()
            {
                action = MenuAction::SetScale(scale);
                ui.close_menu();
            }
        }
        let mut free_resize_enabled = config.window.free_resize_enabled;
        if ui
            .checkbox(&mut free_resize_enabled, "启用自由缩放按钮")
            .clicked()
        {
            action = MenuAction::ToggleFreeResize;
            ui.close_menu();
        }
        if ui.button("恢复默认大小").clicked() {
            action = MenuAction::ResetScale;
            ui.close_menu();
        }

        ui.separator();
        if ui.button("恢复默认设置").clicked() {
            action = MenuAction::ResetConfig;
            ui.close_menu();
        }
        if ui.button("退出").clicked() {
            action = MenuAction::Exit;
            ui.close_menu();
        }
    });
    action
}
