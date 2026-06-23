use crate::bubble_content::{
    BubbleActionBehavior, BubbleContentConfig, BubbleEntryConfig, BubbleSizePreset,
    BubbleTriggerMode, BubbleType,
};
use crate::festival_reminder::{
    is_valid_month_day, max_day_for_month, FestivalReminderConfig, FestivalReminderSettings,
};
use crate::settings::{
    AppConfig, BubbleStyle, PetName, APP_DISPLAY_VERSION, APP_NAME, FPS_OPTIONS,
};
use eframe::egui::{self, Color32, RichText, Stroke, TextureHandle};
use std::time::{Duration, Instant};

const SETTINGS_VIEWPORT_ID: &str = "xiaohu_settings";
const ADMIN_UNLOCK_CLICKS: u32 = 10;
const ADMIN_UNLOCK_TIMEOUT: Duration = Duration::from_secs(5);
const CREAM: Color32 = Color32::from_rgb(255, 250, 240);
const CREAM_DEEP: Color32 = Color32::from_rgb(255, 244, 225);
const ORANGE: Color32 = Color32::from_rgb(255, 145, 47);
const ORANGE_LIGHT: Color32 = Color32::from_rgb(255, 184, 93);
const ORANGE_LINE: Color32 = Color32::from_rgb(238, 174, 105);
const BROWN: Color32 = Color32::from_rgb(92, 48, 25);
const MUTED: Color32 = Color32::from_rgb(132, 101, 78);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum SettingsMode {
    #[default]
    Normal,
    Admin,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum NormalSettingsTab {
    #[default]
    General,
    Appearance,
    Interaction,
    About,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum AdminSettingsTab {
    #[default]
    Reminders,
    FestivalReminders,
    Shortcuts,
    BubbleContent,
}

#[derive(Debug, Default)]
struct AdminUnlockState {
    version_right_click_count: u32,
    last_right_click_time: Option<Instant>,
}

impl AdminUnlockState {
    fn register_right_click(&mut self, now: Instant) -> bool {
        if self
            .last_right_click_time
            .is_none_or(|last| now.duration_since(last) > ADMIN_UNLOCK_TIMEOUT)
        {
            self.version_right_click_count = 0;
        }
        self.last_right_click_time = Some(now);
        self.version_right_click_count += 1;
        if self.version_right_click_count >= ADMIN_UNLOCK_CLICKS {
            self.reset();
            true
        } else {
            false
        }
    }

    fn reset(&mut self) {
        self.version_right_click_count = 0;
        self.last_right_click_time = None;
    }
}

#[derive(Clone, Debug)]
pub enum SettingsAction {
    None,
    Apply(AppConfig),
    Reset,
    EditHoverDialogues,
    ToggleVisible,
    SpeakNow,
    ToggleHideMode,
    TriggerHealthReminder,
    TriggerHungerReminder,
    PreviewFestivalReminder {
        config: AppConfig,
        reminder: FestivalReminderConfig,
    },
    PreviewBubble {
        config: AppConfig,
        entry: BubbleEntryConfig,
    },
    OpenCreatorLink,
    Exit,
}

pub struct SettingsWindow {
    open: bool,
    draft: AppConfig,
    mode: SettingsMode,
    normal_tab: NormalSettingsTab,
    admin_tab: AdminSettingsTab,
    admin_unlock: AdminUnlockState,
    reset_confirmation: bool,
    notice: Option<(String, bool)>,
    paw_texture: Option<TextureHandle>,
    fox_texture: Option<TextureHandle>,
    bubble_search: String,
    bubble_filter: Option<BubbleTriggerMode>,
    selected_bubble: usize,
    selected_festival: usize,
    delete_bubble_confirmation: Option<usize>,
    reset_bubble_confirmation: Option<usize>,
}

impl SettingsWindow {
    pub fn new(config: &AppConfig) -> Self {
        Self {
            open: false,
            draft: config.clone(),
            mode: SettingsMode::Normal,
            normal_tab: NormalSettingsTab::General,
            admin_tab: AdminSettingsTab::Reminders,
            admin_unlock: AdminUnlockState::default(),
            reset_confirmation: false,
            notice: None,
            paw_texture: None,
            fox_texture: None,
            bubble_search: String::new(),
            bubble_filter: None,
            selected_bubble: 0,
            selected_festival: 0,
            delete_bubble_confirmation: None,
            reset_bubble_confirmation: None,
        }
    }

    pub fn open(&mut self, config: &AppConfig) {
        self.draft = config.clone();
        self.open = true;
        self.mode = SettingsMode::Normal;
        self.admin_unlock.reset();
        self.reset_confirmation = false;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn sync_config(&mut self, config: &AppConfig) {
        self.draft = config.clone();
    }

    pub fn notify(&mut self, message: impl Into<String>, error: bool) {
        self.notice = Some((message.into(), error));
    }

    pub fn ui(&mut self, ctx: &egui::Context, pet_visible: bool, hidden: bool) -> SettingsAction {
        if !self.open {
            return SettingsAction::None;
        }
        self.ensure_textures(ctx);
        let mut action = SettingsAction::None;
        let mut changed = false;
        let viewport_id = egui::ViewportId::from_hash_of(SETTINGS_VIEWPORT_ID);
        let builder = egui::ViewportBuilder::default()
            .with_title(match self.mode {
                SettingsMode::Normal => "小狐设置",
                SettingsMode::Admin => "小狐管理员设置",
            })
            .with_inner_size(egui::vec2(940.0, 680.0))
            .with_min_inner_size(egui::vec2(760.0, 560.0))
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_resizable(true);

        ctx.show_viewport_immediate(viewport_id, builder, |settings_ctx, _| {
            if settings_ctx.input(|input| input.viewport().close_requested()) {
                self.open = false;
                return;
            }
            configure_style(settings_ctx);
            egui::CentralPanel::default()
                .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
                .show(settings_ctx, |ui| {
                    let outer = ui.max_rect().shrink(7.0);
                    ui.painter().rect(
                        outer.translate(egui::vec2(0.0, 3.0)),
                        22.0,
                        Color32::from_black_alpha(18),
                        Stroke::NONE,
                    );
                    ui.painter()
                        .rect(outer, 22.0, CREAM, Stroke::new(1.2, ORANGE_LINE));
                    ui.set_clip_rect(outer);
                    ui.allocate_ui_at_rect(outer, |ui| {
                        self.title_bar(ui, settings_ctx);
                        ui.separator();
                        ui.horizontal(|ui| {
                            let body_height = (outer.height() - 66.0).max(0.0);
                            ui.allocate_ui_with_layout(
                                egui::vec2(210.0, body_height),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| self.sidebar(ui),
                            );
                            ui.separator();
                            ui.add_space(14.0);
                            ui.allocate_ui_with_layout(
                                egui::vec2((ui.available_width() - 14.0).max(0.0), body_height),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    if let Some((message, error)) = self.notice.clone() {
                                        let color = if error {
                                            Color32::from_rgb(166, 55, 42)
                                        } else {
                                            Color32::from_rgb(119, 79, 35)
                                        };
                                        egui::Frame::none()
                                            .fill(if error {
                                                Color32::from_rgb(255, 231, 222)
                                            } else {
                                                Color32::from_rgb(255, 241, 210)
                                            })
                                            .rounding(10.0)
                                            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.colored_label(color, message);
                                                    if ui.small_button("×").clicked() {
                                                        self.notice = None;
                                                    }
                                                });
                                            });
                                        ui.add_space(8.0);
                                    }
                                    egui::ScrollArea::vertical()
                                        .auto_shrink([false, false])
                                        .show(ui, |ui| {
                                            changed |=
                                                self.content(ui, pet_visible, hidden, &mut action);
                                        });
                                },
                            );
                        });
                    });
                });
        });

        if changed && matches!(action, SettingsAction::None) {
            SettingsAction::Apply(self.draft.clone().sanitized())
        } else {
            action
        }
    }

    fn ensure_textures(&mut self, ctx: &egui::Context) {
        if self.paw_texture.is_none() {
            self.paw_texture =
                load_embedded_texture(ctx, "settings-paw", include_bytes!("../assets/ui/paw.png"));
        }
        if self.fox_texture.is_none() {
            self.fox_texture = load_embedded_texture(
                ctx,
                "settings-fox",
                include_bytes!("../assets/frames_2x/idle_01.png"),
            );
        }
    }

    fn title_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 58.0), egui::Sense::drag());
        if response.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        ui.allocate_ui_at_rect(rect.shrink2(egui::vec2(18.0, 8.0)), |ui| {
            ui.horizontal(|ui| {
                if let Some(texture) = &self.paw_texture {
                    ui.image((texture.id(), egui::vec2(31.0, 31.0)));
                }
                ui.label(
                    RichText::new(match self.mode {
                        SettingsMode::Normal => "小狐设置",
                        SettingsMode::Admin => "小狐管理员设置",
                    })
                    .size(22.0)
                    .strong()
                    .color(BROWN),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if round_icon_button(ui, "×", 34.0).clicked() {
                        self.open = false;
                    }
                    if round_icon_button(ui, "—", 34.0).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                });
            });
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(14.0);
        match self.mode {
            SettingsMode::Normal => {
                for (tab, label) in [
                    (NormalSettingsTab::General, "通用设置"),
                    (NormalSettingsTab::Appearance, "外观与动画"),
                    (NormalSettingsTab::Interaction, "互动设置"),
                    (NormalSettingsTab::About, "关于小狐"),
                ] {
                    if nav_button(ui, label, self.normal_tab == tab).clicked() {
                        self.normal_tab = tab;
                    }
                    ui.add_space(6.0);
                }
            }
            SettingsMode::Admin => {
                for (tab, label) in [
                    (AdminSettingsTab::Reminders, "提醒设置"),
                    (AdminSettingsTab::FestivalReminders, "节日提醒"),
                    (AdminSettingsTab::Shortcuts, "快捷键"),
                    (AdminSettingsTab::BubbleContent, "气泡内容管理"),
                ] {
                    if nav_button(ui, label, self.admin_tab == tab).clicked() {
                        self.admin_tab = tab;
                    }
                    ui.add_space(6.0);
                }
                ui.add_space(10.0);
                if pill_button(ui, "返回普通设置", false).clicked() {
                    self.mode = SettingsMode::Normal;
                    self.normal_tab = NormalSettingsTab::About;
                }
            }
        }
        let decoration_height = 185.0;
        ui.add_space((ui.available_height() - decoration_height - 18.0).max(8.0));
        if let Some(texture) = &self.fox_texture {
            ui.image((texture.id(), egui::vec2(174.0, decoration_height)));
        }
    }

    fn content(
        &mut self,
        ui: &mut egui::Ui,
        pet_visible: bool,
        hidden: bool,
        action: &mut SettingsAction,
    ) -> bool {
        let mut changed = false;
        let title = match self.mode {
            SettingsMode::Normal => match self.normal_tab {
                NormalSettingsTab::General => "通用设置",
                NormalSettingsTab::Appearance => "外观与动画",
                NormalSettingsTab::Interaction => "互动设置",
                NormalSettingsTab::About => "关于小狐",
            },
            SettingsMode::Admin => match self.admin_tab {
                AdminSettingsTab::Reminders => "提醒设置",
                AdminSettingsTab::FestivalReminders => "节日提醒",
                AdminSettingsTab::Shortcuts => "快捷键",
                AdminSettingsTab::BubbleContent => "气泡内容管理",
            },
        };
        settings_card(ui, |ui| {
            ui.label(RichText::new(title).size(25.0).strong().color(BROWN));
            if self.mode == SettingsMode::Admin {
                ui.label(
                    RichText::new("这里放一些高级设置，请谨慎调整")
                        .size(13.0)
                        .color(MUTED),
                );
            }
            ui.add_space(12.0);
            match (self.mode, self.normal_tab, self.admin_tab) {
                (SettingsMode::Normal, NormalSettingsTab::General, _) => {
                    changed |= setting_toggle(
                        ui,
                        "开机启动",
                        "在系统启动时自动运行小狐",
                        &mut self.draft.startup.auto_start,
                    );
                    changed |= setting_toggle(
                        ui,
                        "窗口置顶",
                        "将小狐窗口始终显示在最前",
                        &mut self.draft.window.always_on_top,
                    );
                    changed |= setting_toggle(
                        ui,
                        "隐藏模式",
                        "允许双击小狐藏进洞里",
                        &mut self.draft.hide_mode.enabled,
                    );
                    changed |= setting_toggle(
                        ui,
                        "启动时显示",
                        "应用启动后立即显示小狐",
                        &mut self.draft.startup.show_on_launch,
                    );
                    setting_row(
                        ui,
                        "小狐名字",
                        "选择小狐在对话中使用的名字",
                        |ui| {
                            egui::ComboBox::from_id_source("general-pet-name")
                                .selected_text(self.draft.general.pet_name.display_name())
                                .show_ui(ui, |ui| {
                                    for value in PetName::ALL {
                                        changed |= ui
                                            .selectable_value(
                                                &mut self.draft.general.pet_name,
                                                value,
                                                value.display_name(),
                                            )
                                            .changed();
                                    }
                                });
                        },
                    );
                    setting_static(ui, "显示模式", "当前版本使用正常交互模式", "正常模式");
                    changed |= setting_slider(
                        ui,
                        "透明度",
                        "调整小狐整体透明度",
                        &mut self.draft.window.opacity,
                        0.4..=1.0,
                        |value| format!("{:.0}%", value * 100.0),
                    );
                    changed |= setting_slider(
                        ui,
                        "缩放大小",
                        "调整小狐整体大小",
                        &mut self.draft.window.scale,
                        0.6..=1.6,
                        |value| format!("{:.0}%", value * 100.0),
                    );
                    setting_static(ui, "语言", "当前版本仅支持中文界面", "简体中文");
                }
                (SettingsMode::Normal, NormalSettingsTab::Appearance, _) => {
                    setting_static(ui, "皮肤选择", "使用项目当前正式素材", "默认小狐");
                    changed |= setting_toggle(
                        ui,
                        "待机动画",
                        "空闲时播放小狐待机动作",
                        &mut self.draft.animation.enabled,
                    );
                    setting_row(ui, "动画帧率", "调整动画播放速度", |ui| {
                        for fps in FPS_OPTIONS {
                            changed |= ui
                                .selectable_value(
                                    &mut self.draft.animation.fps,
                                    fps,
                                    format!("{fps} FPS"),
                                )
                                .changed();
                        }
                    });
                    changed |= setting_toggle(
                        ui,
                        "低资源模式",
                        "减少非必要动画效果",
                        &mut self.draft.animation.low_resource_mode,
                    );
                    changed |= setting_toggle(
                        ui,
                        "自由缩放按钮",
                        "悬停小狐时显示缩放操作点",
                        &mut self.draft.window.free_resize_enabled,
                    );
                    changed |= setting_toggle(
                        ui,
                        "气泡出现动画",
                        "使用轻量气泡过渡效果",
                        &mut self.draft.speech.bubble_animation_enabled,
                    );
                    setting_row(ui, "气泡样式", "选择当前可用样式", |ui| {
                        egui::ComboBox::from_id_source("bubble-style")
                            .selected_text(match self.draft.speech.bubble_style {
                                BubbleStyle::WarmCard => "暖色卡片",
                                BubbleStyle::Simple => "简洁气泡",
                            })
                            .show_ui(ui, |ui| {
                                changed |= ui
                                    .selectable_value(
                                        &mut self.draft.speech.bubble_style,
                                        BubbleStyle::WarmCard,
                                        "暖色卡片",
                                    )
                                    .changed();
                                changed |= ui
                                    .selectable_value(
                                        &mut self.draft.speech.bubble_style,
                                        BubbleStyle::Simple,
                                        "简洁气泡",
                                    )
                                    .changed();
                            });
                    });
                }
                (SettingsMode::Admin, _, AdminSettingsTab::Reminders) => {
                    if let Some(entry) = self.draft.bubble_content.entries.iter().find(|entry| {
                        entry.trigger_mode == BubbleTriggerMode::HealthReminder && entry.built_in
                    }) {
                        self.draft.health_reminder.message = entry.title_text.clone();
                    }
                    let health_changed = reminder_section(
                        ui,
                        "健康提醒",
                        "定时提醒活动头部和身体",
                        &mut self.draft.health_reminder.enabled,
                        &mut self.draft.health_reminder.interval_minutes,
                        15..=180,
                        &mut self.draft.health_reminder.message,
                        &mut self.draft.health_reminder.play_head_exercise,
                        &mut self.draft.health_reminder.repeat_count,
                        "同步播放左右扭头动作",
                        || *action = SettingsAction::TriggerHealthReminder,
                    );
                    if health_changed {
                        if let Some(entry) =
                            self.draft.bubble_content.entries.iter_mut().find(|entry| {
                                entry.trigger_mode == BubbleTriggerMode::HealthReminder
                                    && entry.built_in
                            })
                        {
                            entry.title_text = self.draft.health_reminder.message.clone();
                        }
                    }
                    changed |= health_changed;
                    ui.add_space(12.0);
                    if let Some(entry) = self.draft.bubble_content.entries.iter().find(|entry| {
                        entry.trigger_mode == BubbleTriggerMode::HungerReminder && entry.built_in
                    }) {
                        self.draft.hunger_reminder.message = entry.title_text.clone();
                    }
                    let hunger_changed = reminder_section(
                        ui,
                        "饥饿提醒",
                        "定时提醒喂小狐吃东西",
                        &mut self.draft.hunger_reminder.enabled,
                        &mut self.draft.hunger_reminder.interval_minutes,
                        30..=480,
                        &mut self.draft.hunger_reminder.message,
                        &mut self.draft.hunger_reminder.play_eating,
                        &mut self.draft.hunger_reminder.repeat_count,
                        "同步播放吃饭动作",
                        || *action = SettingsAction::TriggerHungerReminder,
                    );
                    if hunger_changed {
                        if let Some(entry) =
                            self.draft.bubble_content.entries.iter_mut().find(|entry| {
                                entry.trigger_mode == BubbleTriggerMode::HungerReminder
                                    && entry.built_in
                            })
                        {
                            entry.title_text = self.draft.hunger_reminder.message.clone();
                        }
                    }
                    changed |= hunger_changed;
                }
                (SettingsMode::Admin, _, AdminSettingsTab::FestivalReminders) => {
                    changed |= self.festival_reminder_editor(ui, action);
                }
                (SettingsMode::Normal, NormalSettingsTab::Interaction, _) => {
                    changed |= setting_toggle(
                        ui,
                        "说话气泡",
                        "允许小狐显示本地文字气泡",
                        &mut self.draft.speech.bubble_enabled,
                    );
                    changed |= setting_toggle(
                        ui,
                        "悬停气泡",
                        "鼠标重新移入时随机说话",
                        &mut self.draft.speech.hover_random_speech_enabled,
                    );
                    changed |= setting_toggle(
                        ui,
                        "点击反馈",
                        "点击小狐时显示一句反馈",
                        &mut self.draft.interaction.click_feedback_enabled,
                    );
                    changed |= setting_slider(
                        ui,
                        "互动频率",
                        "悬停说话的冷却时间",
                        &mut self.draft.speech.hover_speech_cooldown_seconds,
                        5..=300,
                        |value| format!("{value} 秒"),
                    );
                    changed |= setting_slider(
                        ui,
                        "气泡时长",
                        "普通气泡自动关闭时间",
                        &mut self.draft.speech.bubble_duration_seconds,
                        1..=20,
                        |value| format!("{value} 秒"),
                    );
                    changed |= setting_toggle(
                        ui,
                        "关闭按钮",
                        "在气泡右上角显示关闭按钮",
                        &mut self.draft.speech.show_close_button,
                    );
                    setting_row(ui, "悬停台词", "编辑本地 hover.txt 文件", |ui| {
                        if pill_button(ui, "打开台词文件", false).clicked() {
                            *action = SettingsAction::EditHoverDialogues;
                        }
                    });
                    info_box(ui, "提醒设置和快捷键已迁移到管理员设置页。");
                }
                (SettingsMode::Admin, _, AdminSettingsTab::Shortcuts) => {
                    info_box(
                        ui,
                        "当前版本暂不支持全局快捷键。以下按钮调用现有功能，不会注册系统热键。",
                    );
                    shortcut_row(
                        ui,
                        "显示 / 隐藏小狐",
                        if pet_visible {
                            "隐藏小狐"
                        } else {
                            "显示小狐"
                        },
                        || *action = SettingsAction::ToggleVisible,
                    );
                    shortcut_row(
                        ui,
                        "藏进洞里 / 恢复",
                        if hidden {
                            "从洞里出来"
                        } else {
                            "藏进洞里"
                        },
                        || *action = SettingsAction::ToggleHideMode,
                    );
                    shortcut_row(ui, "立即说一句", "执行", || {
                        *action = SettingsAction::SpeakNow
                    });
                    shortcut_row(ui, "健康提醒", "立即触发", || {
                        *action = SettingsAction::TriggerHealthReminder
                    });
                    shortcut_row(ui, "饥饿提醒", "立即触发", || {
                        *action = SettingsAction::TriggerHungerReminder
                    });
                }
                (SettingsMode::Admin, _, AdminSettingsTab::BubbleContent) => {
                    changed |= self.bubble_content_editor(ui, action);
                }
                (SettingsMode::Normal, NormalSettingsTab::About, _) => {
                    let version_response = setting_static_interactive(
                        ui,
                        APP_NAME,
                        "离线 Windows 桌宠",
                        &format!("版本号：{APP_DISPLAY_VERSION}"),
                    );
                    if version_response.secondary_clicked()
                        && self.admin_unlock.register_right_click(Instant::now())
                    {
                        self.mode = SettingsMode::Admin;
                        self.admin_tab = AdminSettingsTab::Reminders;
                        self.notify("已打开管理员设置", false);
                    }
                    setting_row(
                        ui,
                        "检查更新",
                        "当前版本不配置联网或自动更新",
                        |ui| {
                            if pill_button(ui, "查看说明", false).clicked() {
                                self.notify(
                                    "小狐坚持离线运行，请通过项目发布包手动获取新版本。",
                                    false,
                                );
                            }
                        },
                    );
                    setting_row(
                        ui,
                        "制作者：FaddeiFang",
                        "https://github.com/faddeifang",
                        |ui| {
                            if pill_button(ui, "打开主页", false).clicked() {
                                *action = SettingsAction::OpenCreatorLink;
                            }
                        },
                    );
                    setting_row(
                        ui,
                        "重置设置",
                        "恢复全部默认设置并立即生效",
                        |ui| {
                            if pill_button(ui, "恢复默认设置", true).clicked() {
                                self.reset_confirmation = true;
                            }
                        },
                    );
                    setting_row(
                        ui,
                        "退出应用",
                        "保存当前位置和当前配置后退出",
                        |ui| {
                            if pill_button(ui, "退出小狐", true).clicked() {
                                *action = SettingsAction::Exit;
                            }
                        },
                    );
                }
            }
        });
        if self.reset_confirmation {
            egui::Window::new("确认恢复默认设置")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ui.ctx(), |ui| {
                    ui.label("这会覆盖当前设置，但不会删除小狐素材。");
                    ui.horizontal(|ui| {
                        if pill_button(ui, "取消", false).clicked() {
                            self.reset_confirmation = false;
                        }
                        if pill_button(ui, "确认重置", true).clicked() {
                            self.reset_confirmation = false;
                            *action = SettingsAction::Reset;
                        }
                    });
                });
        }
        changed |= self.bubble_confirmation_windows(ui);
        changed
    }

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
