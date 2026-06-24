use crate::bubble_content::{
    BubbleActionBehavior, BubbleContentConfig, BubbleEntryConfig, BubbleSizePreset,
    BubbleTriggerMode, BubbleType,
};
use crate::easter_egg_progress::EasterEggProgress;
use crate::easter_egg_ui::EasterEggGallery;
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
    EasterEggs,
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
    easter_egg_gallery: EasterEggGallery,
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
            easter_egg_gallery: EasterEggGallery::default(),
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

    pub fn ui(
        &mut self,
        ctx: &egui::Context,
        pet_visible: bool,
        hidden: bool,
        easter_egg_progress: &EasterEggProgress,
    ) -> SettingsAction {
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
                                            changed |= self.content(
                                                ui,
                                                pet_visible,
                                                hidden,
                                                easter_egg_progress,
                                                &mut action,
                                            );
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
        self.easter_egg_gallery.ensure_textures(ctx);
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
                    (NormalSettingsTab::EasterEggs, "彩蛋收藏"),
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
        easter_egg_progress: &EasterEggProgress,
        action: &mut SettingsAction,
    ) -> bool {
        let mut changed = false;
        let title = match self.mode {
            SettingsMode::Normal => match self.normal_tab {
                NormalSettingsTab::General => "通用设置",
                NormalSettingsTab::Appearance => "外观与动画",
                NormalSettingsTab::Interaction => "互动设置",
                NormalSettingsTab::EasterEggs => "彩蛋收藏",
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
                (SettingsMode::Normal, NormalSettingsTab::EasterEggs, _) => {
                    self.easter_egg_gallery
                        .ui(ui, &self.draft, easter_egg_progress);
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
}

include!("settings_window_sections.rs");
