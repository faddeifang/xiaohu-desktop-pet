use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BubbleType {
    #[default]
    Reminder,
    Hunger,
    SettingsEntry,
    HoverRandom,
    ClickFeedback,
    StartupGreeting,
    Custom,
}

impl BubbleType {
    pub const ALL: [Self; 7] = [
        Self::Reminder,
        Self::Hunger,
        Self::SettingsEntry,
        Self::HoverRandom,
        Self::ClickFeedback,
        Self::StartupGreeting,
        Self::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Reminder => "提醒",
            Self::Hunger => "饥饿",
            Self::SettingsEntry => "设置入口",
            Self::HoverRandom => "悬停随机",
            Self::ClickFeedback => "点击反馈",
            Self::StartupGreeting => "启动问候",
            Self::Custom => "自定义",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BubbleTriggerMode {
    #[default]
    HealthReminder,
    HungerReminder,
    SettingsEntry,
    HoverRandom,
    ClickFeedback,
    StartupGreeting,
    ManualOnly,
}

impl BubbleTriggerMode {
    pub const ALL: [Self; 7] = [
        Self::HealthReminder,
        Self::HungerReminder,
        Self::SettingsEntry,
        Self::HoverRandom,
        Self::ClickFeedback,
        Self::StartupGreeting,
        Self::ManualOnly,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::HealthReminder => "健康提醒",
            Self::HungerReminder => "饥饿提醒",
            Self::SettingsEntry => "设置入口",
            Self::HoverRandom => "悬停随机",
            Self::ClickFeedback => "点击反馈",
            Self::StartupGreeting => "启动问候",
            Self::ManualOnly => "仅手动触发",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BubbleActionBehavior {
    #[default]
    CloseBubble,
    OpenSettings,
    FeedPet,
    TriggerHealthAction,
    RestPet,
    None,
}

impl BubbleActionBehavior {
    pub const ALL: [Self; 6] = [
        Self::CloseBubble,
        Self::OpenSettings,
        Self::FeedPet,
        Self::TriggerHealthAction,
        Self::RestPet,
        Self::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::CloseBubble => "关闭气泡",
            Self::OpenSettings => "打开设置",
            Self::FeedPet => "喂食小狐",
            Self::TriggerHealthAction => "活动提醒动作",
            Self::RestPet => "小狐休息",
            Self::None => "无操作",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BubbleSizePreset {
    Small,
    #[default]
    Standard,
    Large,
}

impl BubbleSizePreset {
    pub const ALL: [Self; 3] = [Self::Small, Self::Standard, Self::Large];

    pub fn label(self) -> &'static str {
        match self {
            Self::Small => "小",
            Self::Standard => "标准",
            Self::Large => "大",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnimationHint {
    #[default]
    Idle,
    HeadMove,
    Eat,
    Happy,
    Sleep,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BubbleEntryConfig {
    pub id: String,
    pub enabled: bool,
    pub built_in: bool,
    pub name: String,
    pub bubble_type: BubbleType,
    pub trigger_mode: BubbleTriggerMode,
    pub badge_text: Option<String>,
    pub title_text: String,
    pub subtitle_text: Option<String>,
    pub action_text: Option<String>,
    pub random_pool_enabled: bool,
    pub cooldown_seconds: u32,
    pub weight: u32,
    pub max_per_day: Option<u32>,
    pub show_close_button: bool,
    pub show_badge: bool,
    pub show_action_button: bool,
    pub show_paw_decoration: bool,
    pub size_preset: BubbleSizePreset,
    pub action_behavior: BubbleActionBehavior,
    pub animation_hint: Option<AnimationHint>,
    pub reset_timer_on_action: bool,
    pub allow_during_settings: bool,
}

impl Default for BubbleEntryConfig {
    fn default() -> Self {
        Self {
            id: "custom_bubble".to_owned(),
            enabled: true,
            built_in: false,
            name: "新气泡".to_owned(),
            bubble_type: BubbleType::Custom,
            trigger_mode: BubbleTriggerMode::ManualOnly,
            badge_text: None,
            title_text: "{pet_name}想说点什么……".to_owned(),
            subtitle_text: None,
            action_text: None,
            random_pool_enabled: false,
            cooldown_seconds: 60,
            weight: 10,
            max_per_day: None,
            show_close_button: true,
            show_badge: false,
            show_action_button: false,
            show_paw_decoration: true,
            size_preset: BubbleSizePreset::Standard,
            action_behavior: BubbleActionBehavior::CloseBubble,
            animation_hint: Some(AnimationHint::Idle),
            reset_timer_on_action: false,
            allow_during_settings: false,
        }
    }
}

impl BubbleEntryConfig {
    pub fn sanitized(mut self) -> Self {
        self.id = self.id.trim().to_owned();
        self.name = self.name.trim().to_owned();
        self.title_text = self.title_text.trim().to_owned();
        self.badge_text = clean_optional(self.badge_text);
        self.subtitle_text = clean_optional(self.subtitle_text);
        self.action_text = clean_optional(self.action_text);
        self.weight = self.weight.max(1);
        if self.name.is_empty() {
            self.name = "未命名气泡".to_owned();
        }
        if self.title_text.is_empty() {
            self.title_text = "{pet_name}想说点什么……".to_owned();
        }
        self
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BubbleContentConfig {
    pub version: u32,
    pub entries: Vec<BubbleEntryConfig>,
}

impl Default for BubbleContentConfig {
    fn default() -> Self {
        Self {
            version: 1,
            entries: default_entries(),
        }
    }
}

impl BubbleContentConfig {
    pub fn sanitized(mut self) -> Self {
        if self.entries.is_empty() {
            self.entries = default_entries();
        }
        let mut seen = HashMap::<String, usize>::new();
        for (index, entry) in self.entries.iter_mut().enumerate() {
            *entry = entry.clone().sanitized();
            if entry.id.is_empty() {
                entry.id = format!("custom_bubble_{}", index + 1);
            }
            let count = seen.entry(entry.id.clone()).or_default();
            if *count > 0 {
                entry.id = format!("{}_{}", entry.id, *count + 1);
            }
            *count += 1;
        }
        self.version = 1;
        self
    }

    pub fn default_for_id(id: &str) -> Option<BubbleEntryConfig> {
        default_entries().into_iter().find(|entry| entry.id == id)
    }

    pub fn next_custom_id(&self) -> String {
        let mut suffix = self.entries.len() + 1;
        loop {
            let id = format!("custom_bubble_{suffix}");
            if self.entries.iter().all(|entry| entry.id != id) {
                return id;
            }
            suffix += 1;
        }
    }

    pub fn add_custom(&mut self) -> usize {
        let entry = BubbleEntryConfig {
            id: self.next_custom_id(),
            ..Default::default()
        };
        self.entries.push(entry);
        self.entries.len() - 1
    }
}

#[derive(Debug, Default)]
pub struct BubbleRuntimeState {
    last_triggered: HashMap<String, Instant>,
    daily_counts: HashMap<String, (u64, u32)>,
}

impl BubbleRuntimeState {
    pub fn pick(
        &mut self,
        config: &BubbleContentConfig,
        trigger: BubbleTriggerMode,
        settings_open: bool,
    ) -> Option<BubbleEntryConfig> {
        let candidates = config
            .entries
            .iter()
            .filter(|entry| entry.enabled && entry.trigger_mode == trigger)
            .filter(|entry| {
                trigger != BubbleTriggerMode::HoverRandom
                    && trigger != BubbleTriggerMode::ClickFeedback
                    || entry.random_pool_enabled
            })
            .filter(|entry| !settings_open || entry.allow_during_settings)
            .filter(|entry| self.available(entry))
            .collect::<Vec<_>>();
        let total_weight = candidates
            .iter()
            .map(|entry| entry.weight.max(1) as u64)
            .sum::<u64>();
        if total_weight == 0 {
            return None;
        }
        let mut choice = rand::thread_rng().gen_range(0..total_weight);
        let selected = candidates.into_iter().find(|entry| {
            let weight = entry.weight.max(1) as u64;
            if choice < weight {
                true
            } else {
                choice -= weight;
                false
            }
        })?;
        self.record(selected);
        Some(selected.clone())
    }

    fn available(&self, entry: &BubbleEntryConfig) -> bool {
        if entry.cooldown_seconds > 0
            && self.last_triggered.get(&entry.id).is_some_and(|last| {
                last.elapsed() < Duration::from_secs(entry.cooldown_seconds as u64)
            })
        {
            return false;
        }
        if let Some(max) = entry.max_per_day {
            let today = current_day();
            if self
                .daily_counts
                .get(&entry.id)
                .is_some_and(|(day, count)| *day == today && *count >= max)
            {
                return false;
            }
        }
        true
    }

    fn record(&mut self, entry: &BubbleEntryConfig) {
        self.last_triggered.insert(entry.id.clone(), Instant::now());
        let today = current_day();
        let daily = self
            .daily_counts
            .entry(entry.id.clone())
            .or_insert((today, 0));
        if daily.0 != today {
            *daily = (today, 0);
        }
        daily.1 = daily.1.saturating_add(1);
    }
}

fn current_day() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86_400
}

fn clean_optional(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let value = value.trim().to_owned();
        (!value.is_empty()).then_some(value)
    })
}

fn built_in(
    id: &str,
    name: &str,
    bubble_type: BubbleType,
    trigger_mode: BubbleTriggerMode,
    title: &str,
) -> BubbleEntryConfig {
    BubbleEntryConfig {
        id: id.to_owned(),
        name: name.to_owned(),
        bubble_type,
        trigger_mode,
        title_text: title.to_owned(),
        built_in: true,
        ..Default::default()
    }
}

fn default_entries() -> Vec<BubbleEntryConfig> {
    vec![
        BubbleEntryConfig {
            badge_text: Some("健康提醒".to_owned()),
            cooldown_seconds: 3600,
            random_pool_enabled: false,
            show_badge: false,
            show_action_button: false,
            action_text: Some("知道啦".to_owned()),
            animation_hint: Some(AnimationHint::HeadMove),
            reset_timer_on_action: true,
            ..built_in(
                "health_reminder_default",
                "健康提醒",
                BubbleType::Reminder,
                BubbleTriggerMode::HealthReminder,
                "{owner_name}，活动一下头部再继续工作呀",
            )
        },
        BubbleEntryConfig {
            badge_text: Some("{pet_name}饿了".to_owned()),
            subtitle_text: Some("肚子咕咕叫，{pet_name}想吃点东西了～".to_owned()),
            action_text: Some("知道啦".to_owned()),
            cooldown_seconds: 7200,
            random_pool_enabled: false,
            show_badge: true,
            show_action_button: true,
            action_behavior: BubbleActionBehavior::FeedPet,
            animation_hint: Some(AnimationHint::Eat),
            reset_timer_on_action: true,
            ..built_in(
                "hunger_reminder_default",
                "饥饿提醒",
                BubbleType::Hunger,
                BubbleTriggerMode::HungerReminder,
                "{pet_name}饿了",
            )
        },
        BubbleEntryConfig {
            badge_text: Some("小狐设置".to_owned()),
            action_text: Some("点击设置".to_owned()),
            cooldown_seconds: 10,
            random_pool_enabled: false,
            show_badge: true,
            show_action_button: true,
            action_behavior: BubbleActionBehavior::OpenSettings,
            ..built_in(
                "settings_entry_default",
                "设置入口",
                BubbleType::SettingsEntry,
                BubbleTriggerMode::SettingsEntry,
                "{owner_name}，需要{pet_name}帮你调整点什么吗？",
            )
        },
        BubbleEntryConfig {
            cooldown_seconds: 30,
            random_pool_enabled: true,
            size_preset: BubbleSizePreset::Small,
            animation_hint: Some(AnimationHint::Happy),
            ..built_in(
                "hover_random_1",
                "悬停随机 1",
                BubbleType::HoverRandom,
                BubbleTriggerMode::HoverRandom,
                "{owner_name}，今天也要一起加油呀",
            )
        },
        BubbleEntryConfig {
            cooldown_seconds: 30,
            random_pool_enabled: true,
            size_preset: BubbleSizePreset::Small,
            animation_hint: Some(AnimationHint::Happy),
            ..built_in(
                "hover_random_2",
                "悬停随机 2",
                BubbleType::HoverRandom,
                BubbleTriggerMode::HoverRandom,
                "工作辛苦啦，{owner_name}要不要休息一下？",
            )
        },
        BubbleEntryConfig {
            cooldown_seconds: 30,
            random_pool_enabled: true,
            size_preset: BubbleSizePreset::Small,
            animation_hint: Some(AnimationHint::Happy),
            ..built_in(
                "hover_random_3",
                "悬停随机 3",
                BubbleType::HoverRandom,
                BubbleTriggerMode::HoverRandom,
                "摸摸{pet_name}会开心一点吗？",
            )
        },
        BubbleEntryConfig {
            cooldown_seconds: 10,
            random_pool_enabled: true,
            size_preset: BubbleSizePreset::Small,
            animation_hint: Some(AnimationHint::Happy),
            ..built_in(
                "click_feedback_default",
                "点击反馈",
                BubbleType::ClickFeedback,
                BubbleTriggerMode::ClickFeedback,
                "嘿嘿，{pet_name}在这里",
            )
        },
        BubbleEntryConfig {
            cooldown_seconds: 0,
            random_pool_enabled: false,
            size_preset: BubbleSizePreset::Small,
            ..built_in(
                "startup_greeting_default",
                "启动问候",
                BubbleType::StartupGreeting,
                BubbleTriggerMode::StartupGreeting,
                "{owner_name}，{pet_name}来陪你啦",
            )
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_cover_runtime_trigger_modes() {
        let config = BubbleContentConfig::default();
        for trigger in [
            BubbleTriggerMode::HealthReminder,
            BubbleTriggerMode::HungerReminder,
            BubbleTriggerMode::SettingsEntry,
            BubbleTriggerMode::HoverRandom,
            BubbleTriggerMode::ClickFeedback,
            BubbleTriggerMode::StartupGreeting,
        ] {
            assert!(config
                .entries
                .iter()
                .any(|entry| entry.trigger_mode == trigger));
        }
    }

    #[test]
    fn disabled_entries_are_not_selected() {
        let mut config = BubbleContentConfig::default();
        for entry in &mut config.entries {
            if entry.trigger_mode == BubbleTriggerMode::HoverRandom {
                entry.enabled = false;
            }
        }
        assert!(BubbleRuntimeState::default()
            .pick(&config, BubbleTriggerMode::HoverRandom, false)
            .is_none());
    }

    #[test]
    fn custom_ids_do_not_collide() {
        let mut config = BubbleContentConfig::default();
        let first = config.add_custom();
        let second = config.add_custom();
        assert_ne!(config.entries[first].id, config.entries[second].id);
    }
}
