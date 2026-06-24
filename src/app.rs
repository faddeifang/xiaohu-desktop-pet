use crate::animation::{AnimationKind, AnimationSet};
use crate::autostart;
use crate::bubble_content::{BubbleRuntimeState, BubbleTriggerMode};
use crate::config::ConfigStore;
use crate::dialogue::{DialogueBook, DialogueKind};
use crate::easter_egg_progress::EasterEggProgressStore;
use crate::easter_egg_runtime::{EasterEggFeedback, EasterEggRuntime};
use crate::easter_egg_triggers::EasterEggTriggerState;
use crate::festival_reminder::{
    FestivalDue, FestivalReminderConfig, FestivalReminderScheduler, LocalDateTime,
};
use crate::hide_mode::{HideAnimation, HideMode};
use crate::pet_window::{PetInteraction, PetWindowState};
use crate::scheduler::{ReminderKind, ReminderScheduler};
use crate::settings::AppConfig;
use crate::settings_window::{SettingsAction, SettingsWindow};
use crate::speech_bubble::{BubbleAction, BubbleKind, BubblePriority, SpeechBubble};
use eframe::egui::{self, Color32, Sense};
#[cfg(windows)]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const PET_MARGIN: f32 = 8.0;
const RESIZE_HANDLE_SIZE: f32 = 8.5;
const RESIZE_HANDLE_HIT_SIZE: f32 = 26.0;
const RESIZE_HANDLE_GUTTER: f32 = 20.0;
const RESIZE_HANDLE_OFFSET: f32 = 5.0;
const RESIZE_SENSITIVITY: f32 = 220.0;
const TRANSPARENT_CLEAR_COLOR: [f32; 4] = [4.0 / 255.0, 0.0, 4.0 / 255.0, 0.0];

fn scale_from_resize_drag(start_scale: f32, delta: egui::Vec2, min: f32, max: f32) -> f32 {
    let dominant = if delta.x.abs() >= delta.y.abs() {
        delta.x
    } else {
        delta.y
    };
    (start_scale + dominant / RESIZE_SENSITIVITY).clamp(min, max)
}

fn resize_handle_rects(image_rect: egui::Rect) -> (egui::Rect, egui::Rect) {
    let center = image_rect.right_bottom() + egui::vec2(RESIZE_HANDLE_OFFSET, RESIZE_HANDLE_OFFSET);
    (
        egui::Rect::from_center_size(center, egui::vec2(RESIZE_HANDLE_SIZE, RESIZE_HANDLE_SIZE)),
        egui::Rect::from_center_size(
            center,
            egui::vec2(RESIZE_HANDLE_HIT_SIZE, RESIZE_HANDLE_HIT_SIZE),
        ),
    )
}

pub struct PetApp {
    store: ConfigStore,
    config: AppConfig,
    easter_egg_runtime: EasterEggRuntime,
    pending_easter_egg_feedbacks: VecDeque<EasterEggFeedback>,
    easter_egg_triggers: EasterEggTriggerState,
    assets_root: PathBuf,
    animations: AnimationSet,
    dialogues: DialogueBook,
    scheduler: ReminderScheduler,
    festival_scheduler: FestivalReminderScheduler,
    pending_festival: Option<FestivalDue>,
    pending_health: bool,
    pending_hunger: bool,
    hide_mode: HideMode,
    pet_window: PetWindowState,
    bubble: SpeechBubble,
    bubble_runtime: BubbleRuntimeState,
    settings: SettingsWindow,
    pet_visible: bool,
    dragging: bool,
    resizing: bool,
    resize_start_scale: f32,
    resize_start_pointer_screen: Option<egui::Pos2>,
    resize_anchor_bottom_center: Option<egui::Pos2>,
    last_hover_speech_at: Option<Instant>,
    last_known_pos: egui::Pos2,
    last_viewport_size: egui::Vec2,
    native_transparency_hwnd: Option<isize>,
}

impl PetApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        store: ConfigStore,
        mut config: AppConfig,
    ) -> Self {
        config.startup.auto_start = autostart::is_auto_start_enabled();
        configure_system_fonts(&cc.egui_ctx);
        let assets_root = asset_root();
        eprintln!("assets: using {}", assets_root.display());
        let animations = AnimationSet::load(&cc.egui_ctx, &assets_root);
        let dialogues = DialogueBook::load(assets_root.join("dialogues"));
        let easter_egg_runtime = EasterEggRuntime::new(EasterEggProgressStore::new());
        let mut app = Self {
            last_known_pos: egui::pos2(config.window.x, config.window.y),
            hide_mode: HideMode::new(config.hide_mode.hidden),
            animations,
            dialogues,
            scheduler: ReminderScheduler::new(),
            festival_scheduler: FestivalReminderScheduler::default(),
            pending_festival: None,
            pending_health: false,
            pending_hunger: false,
            pet_window: PetWindowState::new(),
            bubble: SpeechBubble::new(),
            bubble_runtime: BubbleRuntimeState::default(),
            settings: SettingsWindow::new(&config),
            pet_visible: config.startup.show_on_launch,
            dragging: false,
            resizing: false,
            resize_start_scale: config.window.scale,
            resize_start_pointer_screen: None,
            resize_anchor_bottom_center: None,
            last_hover_speech_at: None,
            last_viewport_size: egui::Vec2::ZERO,
            native_transparency_hwnd: None,
            assets_root,
            store,
            config,
            easter_egg_runtime,
            pending_easter_egg_feedbacks: VecDeque::new(),
            easter_egg_triggers: EasterEggTriggerState::new(),
        };
        app.show_configured_bubble(BubbleTriggerMode::StartupGreeting, BubblePriority::Ordinary);
        app.apply_bubble_preview_override();
        if std::env::var_os("XIAOHU_PET_OPEN_SETTINGS").is_some() {
            app.settings.open(&app.config);
        }
        app
    }

    fn apply_bubble_preview_override(&mut self) {
        let Ok(preview) = std::env::var("XIAOHU_PET_PREVIEW_BUBBLE") else {
            return;
        };
        match preview.as_str() {
            "health" => {
                self.show_configured_bubble(
                    BubbleTriggerMode::HealthReminder,
                    BubblePriority::Health,
                );
            }
            "hunger" => {
                self.show_configured_bubble(
                    BubbleTriggerMode::HungerReminder,
                    BubblePriority::Hunger,
                );
            }
            "festival" => {
                if let Some(reminder) = self.config.festival_reminders.reminders.first().cloned() {
                    self.show_festival_reminder(&reminder);
                }
            }
            "settings" => {
                self.show_configured_bubble(
                    BubbleTriggerMode::SettingsEntry,
                    BubblePriority::Settings,
                );
            }
            "hover" => {
                self.show_configured_bubble(
                    BubbleTriggerMode::HoverRandom,
                    BubblePriority::Ordinary,
                );
            }
            _ => {}
        }
    }

    fn save_config(&mut self) {
        if let Err(err) = self.store.save(&self.config) {
            eprintln!(
                "failed to save config to {}: {err}",
                self.store.path().display()
            );
            self.settings.notify(format!("设置保存失败：{err}"), true);
        }
    }

    fn discover_easter_egg(&mut self, ctx: &egui::Context, id: &str) {
        match self
            .easter_egg_runtime
            .discover_easter_egg(&self.config, id)
        {
            Ok(feedbacks) => {
                if feedbacks.is_empty() {
                    return;
                }
                self.pending_easter_egg_feedbacks.extend(feedbacks);
                self.process_pending_easter_egg_feedbacks(ctx);
            }
            Err(err) => {
                eprintln!("easter-egg discovery failed for {id}: {err}");
            }
        }
    }

    fn say(&mut self, kind: DialogueKind) -> bool {
        if !self.config.speech.bubble_enabled {
            return false;
        }
        if let Some(text) = self.dialogues.random_line(kind) {
            let text = self.config.render_dialogue(&text);
            let bubble_kind = if kind == DialogueKind::Hover {
                BubbleKind::HoverSpeech
            } else {
                BubbleKind::NormalSpeech
            };
            return self
                .bubble
                .show(text, bubble_kind, BubblePriority::Ordinary);
        }
        false
    }

    fn show_configured_bubble(
        &mut self,
        trigger: BubbleTriggerMode,
        priority: BubblePriority,
    ) -> bool {
        if !self.config.speech.bubble_enabled {
            return false;
        }
        if let Some(entry) = self.bubble_runtime.pick(
            &self.config.bubble_content,
            trigger,
            self.settings.is_open(),
        ) {
            return self
                .bubble
                .show_entry(self.config.render_bubble_entry(entry), priority);
        }

        match trigger {
            BubbleTriggerMode::HealthReminder => self.bubble.show(
                self.config
                    .render_dialogue(&self.config.health_reminder.message),
                BubbleKind::HealthReminder,
                priority,
            ),
            BubbleTriggerMode::HungerReminder => self.bubble.show(
                self.config
                    .render_dialogue(&self.config.hunger_reminder.message),
                BubbleKind::HungerReminder,
                priority,
            ),
            BubbleTriggerMode::SettingsEntry => self.bubble.show(
                self.config
                    .render_dialogue("{owner_name}，需要{pet_name}帮你调整点什么吗？"),
                BubbleKind::SettingsEntry,
                priority,
            ),
            BubbleTriggerMode::HoverRandom => self.say(DialogueKind::Hover),
            BubbleTriggerMode::ClickFeedback => self.say(DialogueKind::Click),
            BubbleTriggerMode::StartupGreeting => self.say(DialogueKind::Startup),
            BubbleTriggerMode::ManualOnly => false,
        }
    }

    fn show_settings_entry_bubble(&mut self, ctx: &egui::Context) {
        if !self.config.interaction.right_click_opens_settings_bubble {
            return;
        }
        self.pet_window.cancel_pointer_gesture();
        self.easter_egg_triggers.cancel_drag();
        self.easter_egg_triggers.reset_pointer_tracking();
        self.dragging = false;
        if self.show_configured_bubble(BubbleTriggerMode::SettingsEntry, BubblePriority::Settings) {
            self.resize_for_content(ctx);
            ctx.request_repaint();
        }
    }

    fn open_settings_page(&mut self, ctx: &egui::Context) {
        self.bubble.hide();
        self.settings.open(&self.config);
        self.pet_window.cancel_pointer_gesture();
        self.easter_egg_triggers.cancel_drag();
        self.easter_egg_triggers.reset_pointer_tracking();
        ctx.request_repaint();
    }

    fn trigger_hover_speech(&mut self) {
        if !self.config.speech.bubble_enabled
            || !self.config.speech.hover_random_speech_enabled
            || self.hide_mode.is_hidden()
            || self.hide_mode.is_transitioning()
            || self.animations.is_one_shot_playing()
            || self.dragging
            || self.resizing
        {
            return;
        }
        let cooldown = Duration::from_secs(self.config.speech.hover_speech_cooldown_seconds.max(1));
        if self
            .last_hover_speech_at
            .is_some_and(|last| last.elapsed() < cooldown)
        {
            return;
        }
        if self.show_configured_bubble(BubbleTriggerMode::HoverRandom, BubblePriority::Ordinary) {
            self.last_hover_speech_at = Some(Instant::now());
        }
    }

    fn show_festival_reminder(&mut self, reminder: &FestivalReminderConfig) -> bool {
        if !self.config.speech.bubble_enabled {
            return false;
        }
        let entry = self.config.render_bubble_entry(reminder.to_bubble_entry());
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

    fn process_pending_easter_egg_feedbacks(&mut self, ctx: &egui::Context) {
        if self.pending_easter_egg_feedbacks.is_empty()
            || self.reminder_blocked()
            || !self.pet_visible
            || self.bubble.is_visible()
        {
            return;
        }
        let Some(feedback) = self.pending_easter_egg_feedbacks.front() else {
            return;
        };
        let bubble_text = format!("{}\n{}", feedback.title, feedback.dialogue);
        if self.bubble.show(
            bubble_text,
            BubbleKind::NormalSpeech,
            BubblePriority::Ordinary,
        ) {
            self.pending_easter_egg_feedbacks.pop_front();
            self.resize_for_content(ctx);
            ctx.request_repaint();
        }
    }

    fn queue_reminder(&mut self, kind: ReminderKind) {
        match kind {
            ReminderKind::Health => self.pending_health = true,
            ReminderKind::Hunger => self.pending_hunger = true,
        }
    }

    fn reminder_blocked(&self) -> bool {
        self.dragging
            || self.resizing
            || self.settings.is_open()
            || self.hide_mode.is_transitioning()
            || self.animations.is_one_shot_playing()
    }

    fn process_pending_reminder(&mut self, ctx: &egui::Context) {
        if self.reminder_blocked() || !self.pet_visible {
            return;
        }
        let kind = if self.pending_hunger {
            self.pending_hunger = false;
            Some(ReminderKind::Hunger)
        } else if self.pending_health {
            self.pending_health = false;
            Some(ReminderKind::Health)
        } else {
            None
        };
        let Some(kind) = kind else {
            return;
        };
        self.trigger_reminder(ctx, kind);
    }

    fn trigger_reminder(&mut self, ctx: &egui::Context, kind: ReminderKind) {
        match kind {
            ReminderKind::Health => {
                if !self.config.health_reminder.enabled
                    || (self.hide_mode.is_hidden()
                        && !self.config.health_reminder.trigger_when_hidden)
                {
                    return;
                }
                if self.config.speech.bubble_enabled {
                    self.show_configured_bubble(
                        BubbleTriggerMode::HealthReminder,
                        BubblePriority::Health,
                    );
                }
                if self.config.health_reminder.play_head_exercise && self.config.animation.enabled {
                    self.animations.play_once(
                        AnimationKind::HeadExercise,
                        self.config.health_reminder.repeat_count,
                    );
                }
            }
            ReminderKind::Hunger => {
                if !self.config.hunger_reminder.enabled
                    || (self.hide_mode.is_hidden()
                        && !self.config.hunger_reminder.trigger_when_hidden)
                {
                    return;
                }
                if self.config.speech.bubble_enabled {
                    self.show_configured_bubble(
                        BubbleTriggerMode::HungerReminder,
                        BubblePriority::Hunger,
                    );
                }
                let may_animate = self.config.speech.bubble_enabled
                    || self.config.hunger_reminder.play_when_bubble_disabled;
                if may_animate
                    && self.config.hunger_reminder.play_eating
                    && self.config.animation.enabled
                {
                    self.animations.play_once(
                        AnimationKind::Eating,
                        self.config.hunger_reminder.repeat_count,
                    );
                }
            }
        }
        self.resize_for_content(ctx);
        ctx.request_repaint();
    }

    fn apply_settings_action(&mut self, ctx: &egui::Context, action: SettingsAction) {
        match action {
            SettingsAction::None => {}
            SettingsAction::Apply(config) => {
                let old_auto_start = self.config.startup.auto_start;
                let old_health_timer = (
                    self.config.health_reminder.enabled,
                    self.config.health_reminder.interval_minutes,
                );
                let old_hunger_timer = (
                    self.config.hunger_reminder.enabled,
                    self.config.hunger_reminder.interval_minutes,
                );
                let previous = self.config.clone();
                self.config = config;
                self.festival_scheduler.reset();
                if old_auto_start != self.config.startup.auto_start {
                    if let Err(err) = autostart::set_auto_start(self.config.startup.auto_start) {
                        eprintln!("failed to change autostart: {err}");
                        self.config.startup.auto_start = previous.startup.auto_start;
                        self.settings
                            .notify(format!("开机启动设置失败，已恢复原状态：{err}"), true);
                    }
                }
                if !self.config.speech.bubble_enabled {
                    self.bubble.hide();
                }
                if !self.config.health_reminder.enabled {
                    self.pending_health = false;
                }
                if !self.config.hunger_reminder.enabled {
                    self.pending_hunger = false;
                }
                if !self.config.hide_mode.enabled
                    && (self.hide_mode.is_hidden() || self.hide_mode.is_transitioning())
                {
                    self.animations.reset();
                    self.hide_mode.set_hidden_without_animation(false);
                    self.config.hide_mode.hidden = false;
                }
                if !self.config.window.free_resize_enabled {
                    self.cancel_resize();
                }
                let new_health_timer = (
                    self.config.health_reminder.enabled,
                    self.config.health_reminder.interval_minutes,
                );
                let new_hunger_timer = (
                    self.config.hunger_reminder.enabled,
                    self.config.hunger_reminder.interval_minutes,
                );
                if old_health_timer != new_health_timer {
                    self.scheduler.reset_kind(ReminderKind::Health);
                }
                if old_hunger_timer != new_hunger_timer {
                    self.scheduler.reset_kind(ReminderKind::Hunger);
                }
                apply_topmost(ctx, self.config.window.always_on_top);
                self.save_config();
                self.settings.sync_config(&self.config);
                self.resize_for_content(ctx);
            }
            SettingsAction::Reset => {
                let old_auto_start = self.config.startup.auto_start;
                self.config = self.store.reset();
                let mut reset_notice = "已恢复默认设置。".to_owned();
                let mut reset_error = false;
                if old_auto_start != self.config.startup.auto_start {
                    if let Err(err) = autostart::set_auto_start(self.config.startup.auto_start) {
                        self.config.startup.auto_start = old_auto_start;
                        reset_notice = format!("默认设置已恢复，但开机启动状态修改失败：{err}");
                        reset_error = true;
                        let _ = self.store.save(&self.config);
                    }
                }
                self.settings = SettingsWindow::new(&self.config);
                self.settings.open(&self.config);
                self.hide_mode
                    .set_hidden_without_animation(self.config.hide_mode.hidden);
                self.animations.reset();
                self.scheduler.reset();
                self.festival_scheduler.reset();
                self.pending_festival = None;
                apply_topmost(ctx, self.config.window.always_on_top);
                self.settings.sync_config(&self.config);
                self.settings.notify(reset_notice, reset_error);
                self.resize_for_content(ctx);
            }
            SettingsAction::EditHoverDialogues => {
                let path = self.assets_root.join("dialogues").join("hover.txt");
                if let Err(err) = open_text_file(&path) {
                    eprintln!("failed to open {}: {err}", path.display());
                    self.settings
                        .notify(format!("无法打开悬停台词文件：{err}"), true);
                } else {
                    self.settings.notify("已打开悬停台词文件。", false);
                }
            }
            SettingsAction::ToggleVisible => {
                self.pet_visible = !self.pet_visible;
                ctx.request_repaint();
            }
            SettingsAction::SpeakNow => {
                self.say(DialogueKind::Menu);
                self.resize_for_content(ctx);
            }
            SettingsAction::ToggleHideMode => self.toggle_hide_mode(ctx),
            SettingsAction::TriggerHealthReminder => {
                self.trigger_reminder(ctx, ReminderKind::Health);
            }
            SettingsAction::TriggerHungerReminder => {
                self.trigger_reminder(ctx, ReminderKind::Hunger);
            }
            SettingsAction::PreviewFestivalReminder { config, reminder } => {
                let entry = config.render_bubble_entry(reminder.to_bubble_entry());
                self.bubble.show_festival_entry(entry);
                self.resize_for_content(ctx);
                ctx.request_repaint();
            }
            SettingsAction::PreviewBubble { config, entry } => {
                self.bubble
                    .show_entry(config.render_bubble_entry(entry), BubblePriority::Ordinary);
                self.resize_for_content(ctx);
                ctx.request_repaint();
            }
            SettingsAction::OpenCreatorLink => {
                if let Err(err) = open_url("https://github.com/faddeifang") {
                    self.settings.notify(format!("无法打开链接：{err}"), true);
                } else {
                    self.settings.notify("已在浏览器中打开制作者主页。", false);
                }
            }
            SettingsAction::Exit => {
                self.capture_position(ctx);
                self.save_config();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn enter_hide_mode(&mut self, ctx: &egui::Context) {
        if !self.config.hide_mode.enabled || self.hide_mode.is_transitioning() {
            return;
        }
        self.cancel_resize();
        self.animations.reset();
        self.hide_mode.enter_hide_mode();
        self.bubble.hide();
        self.resize_for_content(ctx);
        ctx.request_repaint();
    }

    fn exit_hide_mode(&mut self, ctx: &egui::Context) {
        if !self.config.hide_mode.enabled || self.hide_mode.is_transitioning() {
            return;
        }
        self.cancel_resize();
        self.animations.reset();
        self.hide_mode.exit_hide_mode();
        self.resize_for_content(ctx);
        ctx.request_repaint();
    }

    fn toggle_hide_mode(&mut self, ctx: &egui::Context) {
        if self.hide_mode.is_hidden() {
            self.exit_hide_mode(ctx);
        } else {
            self.enter_hide_mode(ctx);
        }
    }

    fn base_animation(&self) -> AnimationKind {
        match self.hide_mode.animation() {
            HideAnimation::Entering => AnimationKind::Hide,
            HideAnimation::Exiting => AnimationKind::Show,
            HideAnimation::None if self.hide_mode.is_hidden() => AnimationKind::Hole,
            HideAnimation::None => AnimationKind::Idle,
        }
    }

    fn rendered_animation(&self) -> AnimationKind {
        self.animations
            .one_shot_kind()
            .unwrap_or_else(|| self.base_animation())
    }

    fn finish_hide_transition(&mut self, ctx: &egui::Context) {
        match self.hide_mode.animation() {
            HideAnimation::Entering => {
                self.hide_mode.finish_enter();
                self.config.hide_mode.hidden = true;
                self.animations.reset();
                self.save_config();
                self.resize_for_content(ctx);
            }
            HideAnimation::Exiting => {
                self.hide_mode.finish_exit();
                self.config.hide_mode.hidden = false;
                self.animations.reset();
                self.save_config();
                self.resize_for_content(ctx);
            }
            HideAnimation::None => {}
        }
        ctx.request_repaint();
    }

    fn update_animation(&mut self, ctx: &egui::Context) {
        let base = self.base_animation();
        if !self.config.animation.enabled {
            if self.hide_mode.is_transitioning() {
                self.finish_hide_transition(ctx);
            }
            return;
        }

        let looping = matches!(base, AnimationKind::Idle | AnimationKind::Hole);
        let animation_fps = self.active_animation_fps();
        self.animations.advance(base, animation_fps, looping);

        if let Some(completed) = self.animations.take_completed_one_shot() {
            match completed {
                AnimationKind::HeadExercise => {
                    self.bubble.hide_priority(BubblePriority::Health);
                }
                AnimationKind::Eating => {
                    self.bubble.hide_priority(BubblePriority::Hunger);
                }
                _ => {}
            }
            self.resize_for_content(ctx);
            ctx.request_repaint();
        }

        if self.hide_mode.is_transitioning()
            && self.animations.sequence_finished(base, animation_fps)
        {
            self.finish_hide_transition(ctx);
            return;
        }

        let rendered = self.rendered_animation();
        if self.animations.has_multiple_frames(rendered) {
            let fps = animation_fps.max(1) as f32;
            ctx.request_repaint_after(Duration::from_secs_f32(1.0 / fps));
        }
    }

    fn active_animation_fps(&self) -> u32 {
        match self.animations.one_shot_kind() {
            Some(AnimationKind::HeadExercise | AnimationKind::Eating) => 7,
            _ => self.config.animation.fps,
        }
    }

    fn animation_scale(&self, kind: AnimationKind) -> f32 {
        if kind == AnimationKind::Hole {
            self.config.hide_mode.hole_scale
        } else {
            self.config.window.scale
        }
    }

    fn desired_viewport_size(&self) -> egui::Vec2 {
        let bubble_width = self.bubble.required_width(&self.config.speech);
        let kind = self.rendered_animation();
        let canvas = self.animations.canvas_size(kind) * self.animation_scale(kind);
        let resize_gutter = if self.config.window.free_resize_enabled
            && !self.hide_mode.is_hidden()
            && !self.hide_mode.is_transitioning()
        {
            RESIZE_HANDLE_GUTTER
        } else {
            0.0
        };
        let top_space = self.bubble.required_top_space(&self.config.speech);
        egui::vec2(
            ((canvas.x + resize_gutter * 2.0).max(bubble_width) + PET_MARGIN * 2.0).max(80.0),
            (canvas.y + resize_gutter + top_space + PET_MARGIN * 2.0).max(48.0),
        )
    }

    fn resize_for_content(&mut self, ctx: &egui::Context) {
        let desired = self.desired_viewport_size();
        if (desired - self.last_viewport_size).length_sq() > 0.25 {
            if self.last_viewport_size != egui::Vec2::ZERO {
                let viewport = ctx.input(|input| input.viewport().clone());
                if let Some(outer) = viewport.outer_rect {
                    let mut next_pos = if self.resizing {
                        self.resize_anchor_bottom_center
                            .map(|anchor| anchor - egui::vec2(desired.x * 0.5, desired.y))
                            .unwrap_or(outer.min)
                    } else {
                        outer.min
                            + egui::vec2(
                                (self.last_viewport_size.x - desired.x) * 0.5,
                                self.last_viewport_size.y - desired.y,
                            )
                    };
                    if let Some(monitor_size) = viewport.monitor_size {
                        if outer.min.x >= 0.0 && outer.min.y >= 0.0 {
                            next_pos.x =
                                next_pos.x.clamp(0.0, (monitor_size.x - desired.x).max(0.0));
                            next_pos.y =
                                next_pos.y.clamp(0.0, (monitor_size.y - desired.y).max(0.0));
                        }
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(next_pos));
                    if self.resizing && self.config.window.remember_position {
                        self.last_known_pos = next_pos;
                        self.config.window.x = next_pos.x;
                        self.config.window.y = next_pos.y;
                    }
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(desired));
            self.last_viewport_size = desired;
            ctx.request_repaint();
        }
    }

    fn apply_pet_scale(&mut self, ctx: &egui::Context, scale: f32, save: bool) {
        let next = scale.clamp(self.config.window.min_scale, self.config.window.max_scale);
        if (next - self.config.window.scale).abs() > 0.0005 {
            self.config.window.scale = next;
            self.resize_for_content(ctx);
            ctx.request_repaint();
        }
        if save {
            self.save_config();
        }
    }

    fn pointer_screen_pos(ctx: &egui::Context) -> Option<egui::Pos2> {
        #[cfg(windows)]
        if let Some(pos) = windows_cursor_screen_pos() {
            return Some(pos);
        }

        ctx.input(|input| {
            let pointer = input.pointer.latest_pos()?;
            let outer = input.viewport().outer_rect?;
            Some(outer.min + pointer.to_vec2())
        })
    }

    fn cancel_resize(&mut self) {
        if self.resizing {
            release_windows_pointer();
        }
        self.resizing = false;
        self.resize_start_pointer_screen = None;
        self.resize_anchor_bottom_center = None;
        self.pet_window.cancel_pointer_gesture();
        self.easter_egg_triggers.cancel_drag();
        self.easter_egg_triggers.reset_pointer_tracking();
        self.dragging = false;
    }

    fn handle_resize(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        response: &egui::Response,
    ) -> bool {
        let was_resizing = self.resizing;
        if response.hovered() || self.resizing {
            ctx.set_cursor_icon(egui::CursorIcon::ResizeNwSe);
        }
        if !self.resizing && response.is_pointer_button_down_on() {
            self.resizing = true;
            self.resize_start_scale = self.config.window.scale;
            self.resize_start_pointer_screen = Self::pointer_screen_pos(ctx);
            self.resize_anchor_bottom_center = ctx.input(|input| {
                input
                    .viewport()
                    .outer_rect
                    .map(|rect| egui::pos2(rect.center().x, rect.bottom()))
            });
            self.dragging = false;
            self.pet_window.cancel_pointer_gesture();
            self.easter_egg_triggers.cancel_drag();
            self.easter_egg_triggers.reset_pointer_tracking();
            self.bubble.hide_priority(BubblePriority::Ordinary);
            capture_windows_pointer(frame);
        }
        if self.resizing {
            if let (Some(start), Some(current)) = (
                self.resize_start_pointer_screen,
                Self::pointer_screen_pos(ctx),
            ) {
                let delta = current - start;
                self.apply_pet_scale(
                    ctx,
                    scale_from_resize_drag(
                        self.resize_start_scale,
                        delta,
                        self.config.window.min_scale,
                        self.config.window.max_scale,
                    ),
                    false,
                );
            }
        }
        if self.resizing
            && (response.drag_stopped() || !ctx.input(|input| input.pointer.primary_down()))
        {
            self.cancel_resize();
            self.save_config();
        }
        was_resizing
            || self.resizing
            || response.is_pointer_button_down_on()
            || response.drag_started()
            || response.dragged()
    }

    fn paint_resize_handle(&self, ui: &egui::Ui, rect: egui::Rect, hovered: bool) {
        let background_alpha = if hovered { 250 } else { 225 };
        let corner_radius = rect.width() * 0.26;
        let shadow_offset = egui::vec2(rect.width() * 0.045, rect.height() * 0.06);
        let icon_inset = rect.width() * 0.265;
        let hook_length = rect.width() * 0.175;
        ui.painter().rect_filled(
            rect.translate(shadow_offset),
            corner_radius,
            Color32::from_rgba_unmultiplied(0, 0, 0, 55),
        );
        ui.painter().rect_filled(
            rect,
            corner_radius,
            Color32::from_rgba_unmultiplied(35, 34, 53, background_alpha),
        );

        let stroke = egui::Stroke::new(
            (rect.width() * 0.065).max(0.55),
            Color32::from_rgba_unmultiplied(226, 225, 242, 245),
        );
        let upper_left = rect.left_top() + egui::vec2(icon_inset, icon_inset);
        let lower_right = rect.right_bottom() - egui::vec2(icon_inset, icon_inset);
        ui.painter().line_segment([upper_left, lower_right], stroke);
        ui.painter().line_segment(
            [upper_left, upper_left + egui::vec2(0.0, hook_length)],
            stroke,
        );
        ui.painter().line_segment(
            [upper_left, upper_left + egui::vec2(hook_length, 0.0)],
            stroke,
        );
        ui.painter().line_segment(
            [lower_right, lower_right - egui::vec2(0.0, hook_length)],
            stroke,
        );
        ui.painter().line_segment(
            [lower_right, lower_right - egui::vec2(hook_length, 0.0)],
            stroke,
        );
    }

    fn capture_position(&mut self, ctx: &egui::Context) {
        if !self.config.window.remember_position {
            return;
        }
        if let Some(pos) = ctx.input(|i| i.viewport().outer_rect.map(|rect| rect.min)) {
            self.last_known_pos = pos;
            self.config.window.x = pos.x;
            self.config.window.y = pos.y;
        }
    }
}

impl eframe::App for PetApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let current_hwnd = windows_root_hwnd(frame);
        if current_hwnd.is_some() && current_hwnd != self.native_transparency_hwnd {
            self.native_transparency_hwnd = configure_windows_transparency(frame);
        }
        if !self.resizing {
            self.capture_position(ctx);
        }
        let local_now = LocalDateTime::now();
        if self.pending_festival.is_none() {
            self.pending_festival = self
                .festival_scheduler
                .take_due(&self.config.festival_reminders, local_now);
        }
        if !self
            .easter_egg_runtime
            .progress()
            .is_discovered("late_night")
        {
            if let Some(id) = self.easter_egg_triggers.check_late_night(local_now) {
                self.discover_easter_egg(ctx, id);
            }
            ctx.request_repaint_after(Duration::from_secs(30));
        }
        if self
            .config
            .festival_reminders
            .reminders
            .iter()
            .any(|reminder| reminder.enabled)
        {
            ctx.request_repaint_after(Duration::from_secs(30));
        }
        self.scheduler
            .sync(&self.config.health_reminder, &self.config.hunger_reminder);
        for due in self.scheduler.take_due() {
            if self.pet_visible
                && !(self.hide_mode.is_hidden()
                    && match due {
                        ReminderKind::Health => !self.config.health_reminder.trigger_when_hidden,
                        ReminderKind::Hunger => !self.config.hunger_reminder.trigger_when_hidden,
                    })
            {
                self.queue_reminder(due);
            }
        }
        if let Some(delay) = self.scheduler.next_delay() {
            ctx.request_repaint_after(delay.min(Duration::from_secs(60)));
        }

        self.update_animation(ctx);
        let settings_action = self.settings.ui(
            ctx,
            self.pet_visible,
            self.hide_mode.is_hidden(),
            self.easter_egg_runtime.progress(),
        );
        self.apply_settings_action(ctx, settings_action);
        self.process_pending_easter_egg_feedbacks(ctx);
        self.process_pending_reminder(ctx);
        self.process_pending_festival(ctx);
        self.bubble.update_timeout(&self.config.speech);
        self.resize_for_content(ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                if !self.pet_visible {
                    self.pet_window.reset_hover();
                    self.easter_egg_triggers.cancel_drag();
                    self.easter_egg_triggers.reset_pointer_tracking();
                    ui.allocate_response(ui.available_size(), Sense::hover());
                    return;
                }

                let kind = self.rendered_animation();
                let pet_frame = self.animations.current(self.base_animation());
                let frame_texture = pet_frame.texture.id();
                let frame_unscaled_size = pet_frame.size;
                let scale = self.animation_scale(kind);
                let canvas_size = self.animations.canvas_size(kind) * scale;
                let resize_available = self.config.window.free_resize_enabled
                    && !self.hide_mode.is_hidden()
                    && !self.hide_mode.is_transitioning();
                let resize_gutter = if resize_available || self.resizing {
                    RESIZE_HANDLE_GUTTER
                } else {
                    0.0
                };
                let stage_size = egui::vec2(
                    canvas_size.x + resize_gutter * 2.0,
                    canvas_size.y + resize_gutter,
                );
                let top_space = self.bubble.required_top_space(&self.config.speech);
                ui.add_space(top_space);
                let available_width = ui.available_width();
                let left_space = ((available_width - stage_size.x) * 0.5).max(0.0);
                ui.horizontal(|ui| {
                    ui.add_space(left_space);
                    let (stage_rect, _) = ui.allocate_exact_size(stage_size, Sense::hover());
                    let canvas_rect = egui::Rect::from_min_size(
                        stage_rect.min + egui::vec2(resize_gutter, 0.0),
                        canvas_size,
                    );
                    let pixels_per_point = ctx.pixels_per_point().max(1.0);
                    let snap = |value: f32| (value * pixels_per_point).round() / pixels_per_point;
                    let frame_size = egui::vec2(
                        snap(frame_unscaled_size.x * scale),
                        snap(frame_unscaled_size.y * scale),
                    );
                    let image_rect = egui::Rect::from_min_size(
                        egui::pos2(
                            snap(canvas_rect.center().x - frame_size.x * 0.5),
                            snap(canvas_rect.bottom() - frame_size.y),
                        ),
                        frame_size,
                    );
                    let response = ui.interact(
                        image_rect,
                        ui.id().with("pet_image"),
                        Sense::click_and_drag(),
                    );
                    let tint_alpha = if kind == AnimationKind::Hole {
                        self.config.hide_mode.hole_opacity
                    } else {
                        self.config.window.opacity
                    };
                    ui.painter().image(
                        frame_texture,
                        image_rect,
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                        Color32::from_white_alpha((tint_alpha.clamp(0.2, 1.0) * 255.0) as u8),
                    );

                    let (handle_rect, handle_hit_rect) = resize_handle_rects(image_rect);
                    let handle_response = if resize_available || self.resizing {
                        ui.interact(
                            handle_hit_rect,
                            ui.id().with("pet_resize_handle"),
                            Sense::drag(),
                        )
                    } else {
                        ui.interact(
                            egui::Rect::NOTHING,
                            ui.id().with("pet_resize_handle"),
                            Sense::hover(),
                        )
                    };
                    let resize_gesture = self.handle_resize(ctx, frame, &handle_response);
                    let show_resize_handle = resize_available
                        && (response.hovered() || handle_response.hovered() || self.resizing);
                    if show_resize_handle {
                        self.paint_resize_handle(
                            ui,
                            handle_rect,
                            handle_response.hovered() || self.resizing,
                        );
                    }

                    let settings_right_click = response.secondary_clicked()
                        && !resize_gesture
                        && !handle_response.hovered();
                    if settings_right_click {
                        self.show_settings_entry_bubble(ctx);
                    }

                    let interaction =
                        if resize_gesture || handle_response.hovered() || settings_right_click {
                            self.pet_window.cancel_pointer_gesture();
                            PetInteraction::None
                        } else {
                            self.pet_window.handle_response(
                                ctx,
                                &response,
                                self.config.window.allow_drag,
                            )
                        };
                    let interaction_now = Instant::now();
                    if self.pet_window.drag_started() {
                        self.dragging = true;
                        self.easter_egg_triggers
                            .begin_drag(Self::pointer_screen_pos(ctx), interaction_now);
                    }
                    if self.dragging {
                        self.easter_egg_triggers
                            .update_drag(Self::pointer_screen_pos(ctx));
                    }
                    let hover_entered = self.pet_window.hover_entered();
                    match interaction {
                        PetInteraction::None => {}
                        PetInteraction::Click => {
                            if !self.hide_mode.is_hidden()
                                && self.config.interaction.click_feedback_enabled
                            {
                                self.show_configured_bubble(
                                    BubbleTriggerMode::ClickFeedback,
                                    BubblePriority::Ordinary,
                                );
                            }
                        }
                        PetInteraction::DoubleClick => {
                            if self.config.hide_mode.enabled
                                && self.config.hide_mode.double_click_toggle_enabled
                            {
                                self.toggle_hide_mode(ctx);
                            }
                            self.discover_easter_egg(ctx, "double_click");
                        }
                        PetInteraction::DragEnd => {
                            let drag_egg_ids = self.easter_egg_triggers.finish_drag(
                                Self::pointer_screen_pos(ctx),
                                interaction_now,
                            );
                            self.dragging = false;
                            self.capture_position(ctx);
                            self.save_config();
                            if !self.hide_mode.is_hidden() {
                                self.say(DialogueKind::DragEnd);
                            }
                            for id in drag_egg_ids {
                                self.discover_easter_egg(ctx, id);
                            }
                        }
                    }

                    let pointer_tracking_enabled = !self.dragging
                        && !self.resizing
                        && !self.settings.is_open()
                        && !self.hide_mode.is_hidden()
                        && !self.hide_mode.is_transitioning()
                        && !self.animations.is_one_shot_playing();
                    if pointer_tracking_enabled {
                        let pointer_pos = ctx.input(|input| input.pointer.hover_pos());
                        let trigger_ids = self.easter_egg_triggers.update_pointer(
                            pointer_pos,
                            image_rect,
                            interaction_now,
                        );
                        if pointer_pos.is_some_and(|pos| image_rect.expand(24.0).contains(pos)) {
                            ctx.request_repaint_after(Duration::from_millis(50));
                        }
                        for id in trigger_ids {
                            self.discover_easter_egg(ctx, id);
                        }
                    } else {
                        self.easter_egg_triggers.reset_pointer_tracking();
                    }

                    if hover_entered && !settings_right_click {
                        self.trigger_hover_speech();
                    }
                    match self.bubble.ui(
                        ctx,
                        &self.config.speech,
                        canvas_rect,
                        self.config.animation.low_resource_mode,
                    ) {
                        BubbleAction::None => {}
                        BubbleAction::OpenSettings => self.open_settings_page(ctx),
                        BubbleAction::FeedPet { reset_timer } => {
                            if self.config.animation.enabled {
                                self.animations.play_once(AnimationKind::Eating, 1);
                            }
                            if reset_timer {
                                self.scheduler.reset_kind(ReminderKind::Hunger);
                            }
                        }
                        BubbleAction::TriggerHealthAction { reset_timer } => {
                            if self.config.animation.enabled {
                                self.animations.play_once(AnimationKind::HeadExercise, 1);
                            }
                            if reset_timer {
                                self.scheduler.reset_kind(ReminderKind::Health);
                            }
                        }
                        BubbleAction::RestPet => self.enter_hide_mode(ctx),
                        BubbleAction::AcknowledgeFestival => {}
                    }
                });
            });
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        TRANSPARENT_CLEAR_COLOR
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_config();
        if let Err(err) = self.easter_egg_runtime.save_progress() {
            eprintln!(
                "failed to save easter egg progress to {}: {err}",
                self.easter_egg_runtime.store_path().display()
            );
        }
    }
}

fn valid_asset_root(path: &Path) -> bool {
    let pet = path.join("pet");
    let dialogues = path.join("dialogues");
    pet.is_dir()
        && dialogues.is_dir()
        && std::fs::read_dir(&pet).is_ok_and(|entries| {
            entries.flatten().any(|entry| {
                entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| name.starts_with("idle_") && name.ends_with(".png"))
            })
        })
}

fn asset_root() -> PathBuf {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            candidates.push(exe_dir.join("assets"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("assets"));
    }
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"));

    for candidate in &candidates {
        if valid_asset_root(candidate) {
            return candidate.clone();
        }
        eprintln!("assets: rejected candidate {}", candidate.display());
    }
    eprintln!(
        "assets: no valid asset root found; tried {}",
        candidates
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    candidates
        .into_iter()
        .next()
        .unwrap_or_else(|| PathBuf::from("assets"))
}

fn open_text_file(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        Command::new("notepad").arg(path).spawn().map(|_| ())
    }
    #[cfg(not(windows))]
    {
        Command::new("xdg-open").arg(path).spawn().map(|_| ())
    }
}

fn open_url(url: &str) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        Command::new("rundll32")
            .arg("url.dll,FileProtocolHandler")
            .arg(url)
            .spawn()
            .map(|_| ())
    }
    #[cfg(not(windows))]
    {
        Command::new("xdg-open").arg(url).spawn().map(|_| ())
    }
}

fn apply_topmost(ctx: &egui::Context, always_on_top: bool) {
    let level = if always_on_top {
        egui::WindowLevel::AlwaysOnTop
    } else {
        egui::WindowLevel::Normal
    };
    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
}

fn configure_system_fonts(ctx: &egui::Context) {
    let windows_dir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let candidates = ["msyh.ttc", "msyh.ttf", "simsun.ttc"];
    let Some((path, bytes)) = candidates.iter().find_map(|name| {
        let path = windows_dir.join("Fonts").join(name);
        std::fs::read(&path).ok().map(|bytes| (path, bytes))
    }) else {
        eprintln!("fonts: no Windows CJK font found; Chinese text may use fallback glyphs");
        return;
    };

    let name = "windows-cjk".to_owned();
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert(name.clone(), egui::FontData::from_owned(bytes));
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, name.clone());
    }
    ctx.set_fonts(fonts);
    eprintln!("fonts: loaded {}", path.display());
}

#[cfg(windows)]
fn windows_cursor_screen_pos() -> Option<egui::Pos2> {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(point: *mut Point) -> i32;
    }

    let mut point = Point { x: 0, y: 0 };
    unsafe { (GetCursorPos(&mut point) != 0).then_some(egui::pos2(point.x as f32, point.y as f32)) }
}

#[cfg(windows)]
fn capture_windows_pointer(target: &impl HasWindowHandle) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetCapture(hwnd: isize) -> isize;
    }

    let Ok(handle) = target.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(window) = handle.as_raw() else {
        return;
    };
    unsafe {
        SetCapture(window.hwnd.get());
    }
}

#[cfg(not(windows))]
fn capture_windows_pointer(_target: &eframe::Frame) {}

#[cfg(windows)]
fn release_windows_pointer() {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn ReleaseCapture() -> i32;
    }

    unsafe {
        ReleaseCapture();
    }
}

#[cfg(not(windows))]
fn release_windows_pointer() {}

#[cfg(windows)]
fn windows_root_hwnd(target: &impl HasWindowHandle) -> Option<isize> {
    const GA_ROOT: u32 = 2;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetAncestor(hwnd: isize, flags: u32) -> isize;
    }

    let handle = target.window_handle().ok()?;
    let RawWindowHandle::Win32(window) = handle.as_raw() else {
        return None;
    };
    let raw_hwnd = window.hwnd.get();
    unsafe {
        let root = GetAncestor(raw_hwnd, GA_ROOT);
        Some(if root == 0 { raw_hwnd } else { root })
    }
}

#[cfg(not(windows))]
fn windows_root_hwnd(_target: &eframe::Frame) -> Option<isize> {
    None
}

#[cfg(windows)]
fn configure_windows_transparency(target: &impl HasWindowHandle) -> Option<isize> {
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_LAYERED: isize = 0x0008_0000;
    const LWA_COLORKEY: u32 = 0x0000_0001;
    // COLORREF stores bytes as 0x00BBGGRR. This matches TRANSPARENT_CLEAR_COLOR.
    const DARK_PURPLE: u32 = 0x0004_0004;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
        fn SetLayeredWindowAttributes(hwnd: isize, color_key: u32, alpha: u8, flags: u32) -> i32;
    }

    let Some(hwnd) = windows_root_hwnd(target) else {
        eprintln!("transparency: failed to obtain the native window handle");
        return None;
    };
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED);
        if SetLayeredWindowAttributes(hwnd, DARK_PURPLE, 255, LWA_COLORKEY) == 0 {
            eprintln!("transparency: SetLayeredWindowAttributes failed");
            None
        } else {
            eprintln!("transparency: enabled alpha clear with native color-key fallback on hwnd={hwnd:#x}");
            Some(hwnd)
        }
    }
}

#[cfg(not(windows))]
fn configure_windows_transparency(_target: &eframe::Frame) -> Option<isize> {
    None
}

#[cfg(test)]
mod resize_tests {
    use super::*;

    #[test]
    fn window_clear_color_stays_fully_transparent() {
        assert_eq!(TRANSPARENT_CLEAR_COLOR[3], 0.0);
        assert_eq!(
            &TRANSPARENT_CLEAR_COLOR[..3],
            &[4.0 / 255.0, 0.0, 4.0 / 255.0]
        );
    }

    #[test]
    fn resize_drag_uses_dominant_axis_and_clamps() {
        assert!(
            (scale_from_resize_drag(1.0, egui::vec2(110.0, 20.0), 0.5, 1.8) - 1.5).abs() < 0.001
        );
        assert!(
            (scale_from_resize_drag(1.0, egui::vec2(-20.0, -110.0), 0.5, 1.8) - 0.5).abs() < 0.001
        );
        assert_eq!(
            scale_from_resize_drag(1.7, egui::vec2(220.0, 10.0), 0.5, 1.8),
            1.8
        );
    }

    #[test]
    fn resize_handle_keeps_small_visual_with_larger_hit_target() {
        let image_rect =
            egui::Rect::from_min_size(egui::pos2(20.0, 30.0), egui::vec2(248.0, 264.0));
        let (visual, hit_target) = resize_handle_rects(image_rect);

        assert_eq!(visual.size(), egui::vec2(8.5, 8.5));
        assert_eq!(hit_target.size(), egui::vec2(26.0, 26.0));
        assert_eq!(visual.center(), hit_target.center());
        assert!(hit_target.contains(visual.min));
        assert!(hit_target.contains(visual.max));
        assert!(visual.center().x > image_rect.right());
        assert!(visual.center().y > image_rect.bottom());
    }
}
