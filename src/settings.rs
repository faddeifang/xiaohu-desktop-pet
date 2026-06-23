use crate::bubble_content::{BubbleContentConfig, BubbleEntryConfig};
use crate::festival_reminder::FestivalReminderSettings;
use serde::{Deserialize, Serialize};

pub const APP_NAME: &str = "小狐桌宠";
pub const APP_DISPLAY_VERSION: &str = "0.10.01";
pub const OWNER_NAME: &str = "十一";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub general: GeneralSettings,
    pub window: WindowConfig,
    pub interaction: InteractionConfig,
    pub animation: AnimationConfig,
    pub speech: SpeechConfig,
    pub health_reminder: HealthReminderConfig,
    pub hunger_reminder: HungerReminderConfig,
    pub festival_reminders: FestivalReminderSettings,
    pub hide_mode: HideModeConfig,
    pub startup: StartupConfig,
    pub bubble_content: BubbleContentConfig,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PetName {
    Sensen,
    #[default]
    XiaoShiyi,
}

impl PetName {
    pub const ALL: [Self; 2] = [Self::Sensen, Self::XiaoShiyi];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Sensen => "森森",
            Self::XiaoShiyi => "小十一",
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralSettings {
    pub pet_name: PetName,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct InteractionConfig {
    pub right_click_opens_settings_bubble: bool,
    pub show_traditional_context_menu: bool,
    pub click_feedback_enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
    pub always_on_top: bool,
    pub show_taskbar_icon: bool,
    pub remember_position: bool,
    pub allow_drag: bool,
    pub scale: f32,
    pub free_resize_enabled: bool,
    pub min_scale: f32,
    pub max_scale: f32,
    pub opacity: f32,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationConfig {
    pub enabled: bool,
    pub fps: u32,
    pub low_resource_mode: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SpeechConfig {
    pub bubble_enabled: bool,
    #[serde(alias = "random_speech_enabled")]
    pub hover_random_speech_enabled: bool,
    pub hover_speech_cooldown_seconds: u64,
    pub bubble_duration_seconds: u64,
    pub bubble_max_width: f32,
    pub font_size: f32,
    pub bubble_opacity: f32,
    pub show_close_button: bool,
    pub bubble_style: BubbleStyle,
    pub bubble_show_label: bool,
    pub bubble_show_action_button: bool,
    pub bubble_show_paw_decoration: bool,
    pub bubble_animation_enabled: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BubbleStyle {
    #[default]
    WarmCard,
    Simple,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HealthReminderConfig {
    pub enabled: bool,
    pub interval_minutes: u64,
    pub message: String,
    pub play_head_exercise: bool,
    pub repeat_count: u32,
    pub trigger_when_hidden: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HungerReminderConfig {
    pub enabled: bool,
    pub interval_minutes: u64,
    pub message: String,
    pub play_eating: bool,
    pub repeat_count: u32,
    pub trigger_when_hidden: bool,
    pub play_when_bubble_disabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HideModeConfig {
    pub enabled: bool,
    pub hidden: bool,
    pub show_hole_only: bool,
    pub double_click_toggle_enabled: bool,
    pub hole_scale: f32,
    pub hole_opacity: f32,
    pub pause_animation_when_hidden: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct StartupConfig {
    pub auto_start: bool,
    pub show_on_launch: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            always_on_top: true,
            show_taskbar_icon: false,
            remember_position: true,
            allow_drag: true,
            scale: 1.0,
            free_resize_enabled: true,
            min_scale: 0.5,
            max_scale: 1.8,
            opacity: 1.0,
            x: 100.0,
            y: 100.0,
        }
    }
}

impl Default for InteractionConfig {
    fn default() -> Self {
        Self {
            right_click_opens_settings_bubble: true,
            show_traditional_context_menu: false,
            click_feedback_enabled: true,
        }
    }
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            fps: 12,
            low_resource_mode: true,
        }
    }
}

impl Default for SpeechConfig {
    fn default() -> Self {
        Self {
            bubble_enabled: true,
            hover_random_speech_enabled: true,
            hover_speech_cooldown_seconds: 30,
            bubble_duration_seconds: 4,
            bubble_max_width: 100.0,
            font_size: 10.0,
            bubble_opacity: 0.9,
            show_close_button: true,
            bubble_style: BubbleStyle::WarmCard,
            bubble_show_label: true,
            bubble_show_action_button: false,
            bubble_show_paw_decoration: true,
            bubble_animation_enabled: true,
        }
    }
}

impl Default for HealthReminderConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_minutes: 60,
            message: "{owner_name}，活动一下头部再继续工作呀".to_owned(),
            play_head_exercise: true,
            repeat_count: 4,
            trigger_when_hidden: false,
        }
    }
}

impl Default for HungerReminderConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_minutes: 330,
            message: "{pet_name}饿了".to_owned(),
            play_eating: true,
            repeat_count: 4,
            trigger_when_hidden: false,
            play_when_bubble_disabled: true,
        }
    }
}

impl Default for HideModeConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            hidden: false,
            show_hole_only: true,
            double_click_toggle_enabled: true,
            hole_scale: 1.0,
            hole_opacity: 1.0,
            pause_animation_when_hidden: true,
        }
    }
}

impl Default for StartupConfig {
    fn default() -> Self {
        Self {
            auto_start: false,
            show_on_launch: true,
        }
    }
}

impl AppConfig {
    pub fn pet_display_name(&self) -> &'static str {
        self.general.pet_name.display_name()
    }

    pub fn owner_display_name(&self) -> &'static str {
        OWNER_NAME
    }

    pub fn render_dialogue(&self, template: &str) -> String {
        render_dialogue_template(template, self.pet_display_name(), self.owner_display_name())
    }

    pub fn render_bubble_entry(&self, mut entry: BubbleEntryConfig) -> BubbleEntryConfig {
        entry.badge_text = entry
            .badge_text
            .as_deref()
            .map(|text| self.render_dialogue(text));
        entry.title_text = self.render_dialogue(&entry.title_text);
        entry.subtitle_text = entry
            .subtitle_text
            .as_deref()
            .map(|text| self.render_dialogue(text));
        entry.action_text = entry
            .action_text
            .as_deref()
            .map(|text| self.render_dialogue(text));
        entry
    }

    pub fn sanitized(mut self) -> Self {
        self.interaction.right_click_opens_settings_bubble = true;
        self.interaction.show_traditional_context_menu = false;
        self.window.min_scale = self.window.min_scale.clamp(0.25, 3.0);
        self.window.max_scale = self.window.max_scale.clamp(0.25, 3.0);
        if self.window.min_scale > self.window.max_scale {
            std::mem::swap(&mut self.window.min_scale, &mut self.window.max_scale);
        }
        self.window.scale = self
            .window
            .scale
            .clamp(self.window.min_scale, self.window.max_scale);
        self.window.opacity = self.window.opacity.clamp(0.2, 1.0);
        self.animation.fps = match self.animation.fps {
            1..=30 => self.animation.fps,
            _ => 12,
        };
        self.speech.hover_speech_cooldown_seconds =
            self.speech.hover_speech_cooldown_seconds.clamp(1, 3600);
        self.speech.bubble_duration_seconds = self.speech.bubble_duration_seconds.clamp(1, 60);
        self.speech.bubble_max_width = self.speech.bubble_max_width.clamp(100.0, 180.0);
        self.speech.font_size = self.speech.font_size.clamp(10.0, 32.0);
        self.speech.bubble_opacity = self.speech.bubble_opacity.clamp(0.2, 1.0);
        if self.speech.bubble_style == BubbleStyle::WarmCard {
            self.speech.bubble_show_label = true;
            self.speech.bubble_show_action_button = false;
            self.speech.bubble_show_paw_decoration = true;
        }
        self.health_reminder.interval_minutes =
            self.health_reminder.interval_minutes.clamp(1, 1440);
        self.health_reminder.repeat_count = self.health_reminder.repeat_count.clamp(1, 20);
        if self.health_reminder.message.trim().is_empty() {
            self.health_reminder.message = HealthReminderConfig::default().message;
        }
        self.hunger_reminder.interval_minutes =
            self.hunger_reminder.interval_minutes.clamp(1, 10080);
        self.hunger_reminder.repeat_count = self.hunger_reminder.repeat_count.clamp(1, 20);
        if self.hunger_reminder.message.trim().is_empty() {
            self.hunger_reminder.message = HungerReminderConfig::default().message;
        }
        self.festival_reminders = self.festival_reminders.sanitized();
        self.hide_mode.hole_scale = self.hide_mode.hole_scale.clamp(0.5, 2.0);
        self.hide_mode.hole_opacity = self.hide_mode.hole_opacity.clamp(0.2, 1.0);
        if !self.hide_mode.enabled {
            self.hide_mode.hidden = false;
        }
        self.bubble_content = self.bubble_content.sanitized();
        self
    }
}

pub fn render_dialogue_template(template: &str, pet_name: &str, owner_name: &str) -> String {
    template
        .replace("{pet_name}", pet_name)
        .replace("{owner_name}", owner_name)
}

pub const FPS_OPTIONS: [u32; 3] = [8, 12, 15];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_reminder_contract() {
        let config = AppConfig::default();
        assert_eq!(config.pet_display_name(), "小十一");
        assert_eq!(config.owner_display_name(), "十一");
        assert!(config.window.free_resize_enabled);
        assert!(config.interaction.right_click_opens_settings_bubble);
        assert!(!config.interaction.show_traditional_context_menu);
        assert!(config.interaction.click_feedback_enabled);
        assert_eq!(config.window.min_scale, 0.5);
        assert_eq!(config.window.max_scale, 1.8);
        assert_eq!(config.health_reminder.interval_minutes, 60);
        assert_eq!(config.health_reminder.repeat_count, 4);
        assert_eq!(config.hunger_reminder.interval_minutes, 330);
        assert_eq!(config.hunger_reminder.repeat_count, 4);
        let birthday = &config.festival_reminders.reminders[0];
        assert_eq!(birthday.id, "birthday");
        assert_eq!((birthday.month, birthday.day), (10, 1));
        assert_eq!((birthday.hour, birthday.minute), (9, 0));
        assert_eq!(config.speech.hover_speech_cooldown_seconds, 30);
        assert_eq!(config.speech.bubble_style, BubbleStyle::WarmCard);
        assert!(config.speech.bubble_show_label);
        assert!(!config.speech.bubble_show_action_button);
        assert!(config.speech.bubble_show_paw_decoration);
        assert!(config.speech.bubble_animation_enabled);
        assert!(!config.bubble_content.entries.is_empty());
    }

    #[test]
    fn disabled_hide_mode_cannot_stay_hidden() {
        let mut config = AppConfig::default();
        config.hide_mode.enabled = false;
        config.hide_mode.hidden = true;
        assert!(!config.sanitized().hide_mode.hidden);
    }

    #[test]
    fn free_scale_is_preserved_and_clamped_to_configured_range() {
        let mut config = AppConfig::default();
        config.window.scale = 1.13;
        assert!((config.clone().sanitized().window.scale - 1.13).abs() < f32::EPSILON);

        config.window.scale = 2.4;
        assert!((config.sanitized().window.scale - 1.8).abs() < f32::EPSILON);
    }

    #[test]
    fn traditional_context_menu_cannot_be_reenabled() {
        let mut config = AppConfig::default();
        config.interaction.right_click_opens_settings_bubble = false;
        config.interaction.show_traditional_context_menu = true;
        let config = config.sanitized();
        assert!(config.interaction.right_click_opens_settings_bubble);
        assert!(!config.interaction.show_traditional_context_menu);
    }

    #[test]
    fn warm_card_keeps_one_consistent_visual_structure() {
        let mut config = AppConfig::default();
        config.speech.bubble_show_label = false;
        config.speech.bubble_show_action_button = false;
        config.speech.bubble_show_paw_decoration = false;
        let config = config.sanitized();
        assert!(config.speech.bubble_show_label);
        assert!(!config.speech.bubble_show_action_button);
        assert!(config.speech.bubble_show_paw_decoration);
    }

    #[test]
    fn older_config_without_click_feedback_remains_compatible() {
        let config: AppConfig = serde_json::from_str(
            r#"{
                "interaction": {
                    "right_click_opens_settings_bubble": true,
                    "show_traditional_context_menu": false
                }
            }"#,
        )
        .expect("older config should deserialize through serde defaults");
        assert!(config.interaction.click_feedback_enabled);
        assert_eq!(config.general.pet_name, PetName::XiaoShiyi);
    }

    #[test]
    fn dialogue_template_uses_pet_and_owner_names() {
        let mut config = AppConfig::default();
        config.general.pet_name = PetName::Sensen;
        assert_eq!(
            config.render_dialogue("{owner_name}，{pet_name}来陪你啦"),
            "十一，森森来陪你啦"
        );
    }
}
