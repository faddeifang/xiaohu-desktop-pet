use crate::bubble_content::{
    BubbleActionBehavior, BubbleEntryConfig, BubbleSizePreset, BubbleTriggerMode,
};
use crate::bubble_ui::{self, CARD_HEIGHT, CARD_WIDTH};
use crate::settings::{BubbleStyle, SpeechConfig};
use eframe::egui::{self, Color32, FontId, RichText, Rounding, Sense, Stroke, Vec2};
use egui::text::{LayoutJob, TextFormat};
use std::time::{Duration, Instant};

const BUBBLE_EAR_GAP: f32 = 0.8;
const TAIL_CENTER_FROM_RIGHT: f32 = 42.0;
const RIGHT_EAR_FROM_PET_RIGHT: f32 = 42.0;
const ENTER_DURATION: f32 = 0.18;
const WARM_CARD_TEXT_VISUAL_OFFSET_Y: f32 = -1.0;
const SIMPLE_TEXT_VISUAL_OFFSET_Y: f32 = -1.0;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BubbleKind {
    #[default]
    NormalSpeech,
    HoverSpeech,
    HealthReminder,
    HungerReminder,
    FestivalReminder,
    SettingsEntry,
}

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub enum BubblePriority {
    #[default]
    Ordinary,
    Settings,
    Festival,
    Health,
    Hunger,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BubbleAction {
    #[default]
    None,
    OpenSettings,
    FeedPet {
        reset_timer: bool,
    },
    TriggerHealthAction {
        reset_timer: bool,
    },
    RestPet,
    AcknowledgeFestival,
}

pub struct SpeechBubble {
    entry: Option<BubbleEntryConfig>,
    kind: BubbleKind,
    priority: BubblePriority,
    shown_at: Instant,
}

#[derive(Clone, Copy)]
struct BubbleLayout {
    width: f32,
    height: f32,
}

#[derive(Clone, Copy, Debug)]
struct WarmCardRects {
    badge_rect: Option<egui::Rect>,
    content_rect: egui::Rect,
    close_visual_rect: Option<egui::Rect>,
    close_hit_rect: Option<egui::Rect>,
    action_button_rect: Option<egui::Rect>,
}

#[derive(Clone, Copy, Debug)]
struct SimpleBubbleRects {
    content_rect: egui::Rect,
    close_visual_rect: Option<egui::Rect>,
    close_hit_rect: Option<egui::Rect>,
}

#[derive(Clone, Copy, Debug)]
struct BubbleTypography {
    title_size: f32,
    subtitle_size: f32,
    title_subtitle_gap: f32,
    badge_size: f32,
    action_size: f32,
}

#[derive(Clone, Copy, Debug)]
struct WarmCardMetrics {
    body_padding_x: f32,
    body_padding_top: f32,
    body_padding_bottom: f32,
    close_size: f32,
    close_margin_top: f32,
    close_margin_right: f32,
    close_gap: f32,
    badge_height: f32,
    badge_bottom_gap: f32,
    action_height: f32,
    action_top_gap: f32,
    action_min_width: f32,
    action_max_width: f32,
    typography: BubbleTypography,
}

impl SpeechBubble {
    pub fn new() -> Self {
        Self {
            entry: None,
            kind: BubbleKind::NormalSpeech,
            priority: BubblePriority::Ordinary,
            shown_at: Instant::now(),
        }
    }

    /// Replaces the visible bubble only when the new message has equal or
    /// greater priority. Hunger > health > festival > settings > ordinary.
    #[cfg(test)]
    pub fn show_with_priority(
        &mut self,
        text: impl Into<String>,
        priority: BubblePriority,
    ) -> bool {
        let kind = match priority {
            BubblePriority::Ordinary => BubbleKind::NormalSpeech,
            BubblePriority::Settings => BubbleKind::SettingsEntry,
            BubblePriority::Festival => BubbleKind::FestivalReminder,
            BubblePriority::Health => BubbleKind::HealthReminder,
            BubblePriority::Hunger => BubbleKind::HungerReminder,
        };
        self.show(text, kind, priority)
    }

    pub fn show(
        &mut self,
        text: impl Into<String>,
        kind: BubbleKind,
        priority: BubblePriority,
    ) -> bool {
        if self.entry.is_some() && priority < self.priority {
            eprintln!(
                "bubble: ignored {:?} message because {:?} is visible",
                priority, self.priority
            );
            return false;
        }
        self.entry = Some(BubbleEntryConfig {
            title_text: text.into(),
            show_close_button: true,
            show_paw_decoration: true,
            size_preset: BubbleSizePreset::Small,
            ..Default::default()
        });
        self.kind = kind;
        self.priority = priority;
        self.shown_at = Instant::now();
        eprintln!("bubble: showing {:?} message", priority);
        true
    }

    pub fn show_entry(&mut self, entry: BubbleEntryConfig, priority: BubblePriority) -> bool {
        let kind = match entry.trigger_mode {
            BubbleTriggerMode::HealthReminder => BubbleKind::HealthReminder,
            BubbleTriggerMode::HungerReminder => BubbleKind::HungerReminder,
            BubbleTriggerMode::SettingsEntry => BubbleKind::SettingsEntry,
            BubbleTriggerMode::HoverRandom => BubbleKind::HoverSpeech,
            _ => BubbleKind::NormalSpeech,
        };
        if self.entry.is_some() && priority < self.priority {
            return false;
        }
        self.entry = Some(entry.sanitized());
        self.kind = kind;
        self.priority = priority;
        self.shown_at = Instant::now();
        true
    }

    pub fn show_festival_entry(&mut self, entry: BubbleEntryConfig) -> bool {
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
    pub fn show_settings_entry(&mut self) -> bool {
        self.show(
            "十一，需要小十一帮你调整点什么吗？",
            BubbleKind::SettingsEntry,
            BubblePriority::Settings,
        )
    }

    pub fn hide(&mut self) {
        self.entry = None;
        self.kind = BubbleKind::NormalSpeech;
        self.priority = BubblePriority::Ordinary;
    }

    pub fn hide_priority(&mut self, priority: BubblePriority) {
        if self.entry.is_some() && self.priority == priority {
            eprintln!("bubble: clearing completed {:?} message", priority);
            self.hide();
        }
    }

    #[cfg(test)]
    pub fn text(&self) -> Option<&str> {
        self.entry.as_ref().map(|entry| entry.title_text.as_str())
    }

    pub fn is_visible(&self) -> bool {
        self.entry.is_some()
    }

    pub fn required_height(&self, config: &SpeechConfig) -> f32 {
        let Some(entry) = self.entry.as_ref() else {
            return 0.0;
        };
        bubble_layout(entry, config).height + 20.0
    }

    pub fn required_width(&self, config: &SpeechConfig) -> f32 {
        let Some(entry) = self.entry.as_ref() else {
            return 0.0;
        };
        bubble_layout(entry, config).width + 24.0
    }

    /// Height callers should reserve above the pet content inside the viewport.
    pub fn required_top_space(&self, config: &SpeechConfig) -> f32 {
        if self.is_visible() {
            self.required_height(config) + BUBBLE_EAR_GAP
        } else {
            0.0
        }
    }

    pub fn update_timeout(&mut self, config: &SpeechConfig) {
        if self.entry.is_some()
            && self.kind != BubbleKind::SettingsEntry
            && self.kind != BubbleKind::FestivalReminder
            && self.shown_at.elapsed() >= Duration::from_secs(config.bubble_duration_seconds)
        {
            self.hide();
        }
    }

    pub fn ui(
        &mut self,
        ctx: &egui::Context,
        config: &SpeechConfig,
        pet_rect: egui::Rect,
        low_resource_mode: bool,
    ) -> BubbleAction {
        self.update_timeout(config);
        let Some(entry) = self.entry.clone() else {
            return BubbleAction::None;
        };
        if config.bubble_style == BubbleStyle::Simple && self.kind != BubbleKind::FestivalReminder {
            return self.simple_ui(ctx, config, pet_rect, entry, low_resource_mode);
        }

        let mut action = BubbleAction::None;
        let viewport = ctx.screen_rect();
        let layout = bubble_layout(&entry, config);
        let bubble_size = egui::vec2(layout.width, layout.height);
        let right_ear_x = pet_rect.right() - RIGHT_EAR_FROM_PET_RIGHT;
        let preferred = egui::pos2(
            right_ear_x - (bubble_size.x - TAIL_CENTER_FROM_RIGHT),
            pet_rect.top() - bubble_size.y - BUBBLE_EAR_GAP,
        );
        let max_x = (viewport.right() - bubble_size.x - 12.0).max(viewport.left() + 12.0);
        let max_y = (viewport.bottom() - bubble_size.y - 24.0).max(viewport.top() + 12.0);
        let base_pos = egui::pos2(
            preferred.x.clamp(viewport.left() + 12.0, max_x),
            preferred.y.clamp(viewport.top() + 12.0, max_y),
        );

        let animate = config.bubble_animation_enabled && !low_resource_mode;
        let progress = if animate {
            (self.shown_at.elapsed().as_secs_f32() / ENTER_DURATION).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if progress < 1.0 {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        let eased = 1.0 - (1.0 - progress).powi(3);
        let pos = base_pos + egui::vec2(0.0, 7.0 * (1.0 - eased));
        let alpha = ((config.bubble_opacity.clamp(0.35, 1.0) * eased) * 255.0) as u8;

        egui::Area::new("speech_bubble".into())
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                let (card_rect, _) = ui.allocate_exact_size(bubble_size, Sense::hover());
                if self.kind == BubbleKind::FestivalReminder {
                    bubble_ui::paint_festival_bubble_chrome(
                        ui,
                        card_rect,
                        alpha,
                        entry.show_paw_decoration,
                    );
                } else {
                    bubble_ui::paint_bubble_chrome(ui, card_rect, alpha, entry.show_paw_decoration);
                }
                let metrics = warm_card_metrics(card_rect);
                let rects = warm_card_rects(
                    card_rect,
                    config.show_close_button && entry.show_close_button,
                    entry.show_badge && entry.badge_text.is_some(),
                    entry.show_action_button && entry.action_text.is_some(),
                );

                if let (true, Some(close_visual), Some(close_hit)) = (
                    config.show_close_button && entry.show_close_button,
                    rects.close_visual_rect,
                    rects.close_hit_rect,
                ) {
                    ui.allocate_ui_at_rect(close_hit, |ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let close = egui::Button::new(
                                RichText::new("×")
                                    .size((metrics.close_size * 0.62).max(13.0))
                                    .strong()
                                    .color(with_alpha(Color32::from_rgb(196, 106, 36), alpha)),
                            )
                            .fill(with_alpha(Color32::from_rgb(255, 248, 237), alpha))
                            .stroke(Stroke::new(
                                0.75,
                                with_alpha(Color32::from_rgb(242, 154, 46), alpha / 2),
                            ))
                            .rounding(Rounding::same(12.0));
                            if ui
                                .add_sized(close_visual.size(), close)
                                .on_hover_text("关闭气泡")
                                .clicked()
                            {
                                self.hide();
                            }
                        });
                    });
                }

                if let (true, Some(badge), Some(badge_rect)) = (
                    entry.show_badge,
                    entry.badge_text.as_deref(),
                    rects.badge_rect,
                ) {
                    if badge_rect.is_positive() {
                        paint_badge(ui, badge_rect, badge, metrics.typography.badge_size, alpha);
                    }
                }
                paint_centered_text_group(
                    ui,
                    rects.content_rect,
                    entry.title_text.as_str(),
                    entry.subtitle_text.as_deref(),
                    alpha,
                    metrics.typography,
                    egui::vec2(0.0, WARM_CARD_TEXT_VISUAL_OFFSET_Y),
                );
                if let (true, Some(action_text), Some(button_rect)) = (
                    entry.show_action_button,
                    entry.action_text.as_deref(),
                    rects.action_button_rect,
                ) {
                    if button_rect.is_positive() {
                        ui.allocate_ui_at_rect(button_rect, |ui| {
                            let response = ui.add_sized(
                                button_rect.size(),
                                egui::Button::new(
                                    RichText::new(action_text)
                                        .size(metrics.typography.action_size)
                                        .strong()
                                        .color(with_alpha(Color32::from_rgb(90, 47, 18), alpha)),
                                )
                                .fill(with_alpha(Color32::from_rgb(255, 231, 199), alpha))
                                .stroke(Stroke::new(
                                    1.0,
                                    with_alpha(Color32::from_rgb(242, 154, 46), alpha),
                                ))
                                .rounding(12.0),
                            );
                            if response.clicked() {
                                if self.kind == BubbleKind::FestivalReminder {
                                    action = BubbleAction::AcknowledgeFestival;
                                    self.hide();
                                } else {
                                    action = action_from_behavior(&entry);
                                    if entry.action_behavior != BubbleActionBehavior::None {
                                        self.hide();
                                    }
                                }
                            }
                        });
                    }
                } else if self.kind == BubbleKind::SettingsEntry {
                    let response = ui.interact(
                        rects.content_rect,
                        ui.id().with("settings-entry-body"),
                        Sense::click(),
                    );
                    if response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.hide();
                        action = BubbleAction::OpenSettings;
                    }
                }
            });
        action
    }

    fn simple_ui(
        &mut self,
        ctx: &egui::Context,
        config: &SpeechConfig,
        pet_rect: egui::Rect,
        entry: BubbleEntryConfig,
        low_resource_mode: bool,
    ) -> BubbleAction {
        let size = simple_bubble_size(&entry, config);
        let viewport = ctx.screen_rect();
        let right_ear_x = pet_rect.right() - RIGHT_EAR_FROM_PET_RIGHT;
        let tail_center_from_outer_right =
            bubble_ui::SIMPLE_PAINT_GUARD_X + bubble_ui::SIMPLE_TAIL_CENTER_FROM_RIGHT;
        let preferred = egui::pos2(
            right_ear_x - (size.x - tail_center_from_outer_right),
            pet_rect.top() - size.y - BUBBLE_EAR_GAP,
        );
        let max_x = (viewport.right() - size.x - 12.0).max(viewport.left() + 12.0);
        let max_y = (viewport.bottom() - size.y - 24.0).max(viewport.top() + 12.0);
        let base_pos = egui::pos2(
            preferred.x.clamp(viewport.left() + 12.0, max_x),
            preferred.y.clamp(viewport.top() + 12.0, max_y),
        );

        let animate = config.bubble_animation_enabled && !low_resource_mode;
        let progress = if animate {
            (self.shown_at.elapsed().as_secs_f32() / ENTER_DURATION).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if progress < 1.0 {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        let eased = 1.0 - (1.0 - progress).powi(3);
        let pos = base_pos + egui::vec2(0.0, 6.0 * (1.0 - eased));
        let alpha = ((config.bubble_opacity.clamp(0.35, 1.0) * eased) * 255.0) as u8;
        let typography = simple_typography(config);

        let mut action = BubbleAction::None;
        egui::Area::new("speech_bubble".into())
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                let (outer_rect, _) = ui.allocate_exact_size(size, Sense::hover());
                bubble_ui::paint_simple_bubble_chrome(ui, outer_rect, alpha);
                let rects = simple_bubble_rects(
                    outer_rect,
                    config.show_close_button && entry.show_close_button,
                );
                let body_clip_rect = bubble_ui::simple_bubble_body_rect(outer_rect).shrink(6.0);

                paint_fitted_centered_text_group(
                    ui,
                    rects.content_rect,
                    body_clip_rect,
                    &entry.title_text,
                    entry.subtitle_text.as_deref(),
                    alpha,
                    typography,
                    egui::vec2(0.0, SIMPLE_TEXT_VISUAL_OFFSET_Y),
                );

                if self.kind == BubbleKind::SettingsEntry {
                    let response = ui.interact(
                        rects.content_rect,
                        ui.id().with("simple-settings-entry-body"),
                        Sense::click(),
                    );
                    if response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.hide();
                        action = BubbleAction::OpenSettings;
                    }
                }

                // Keep the close button as the final shape in this foreground area so it
                // cannot be visually covered by text or the pet image layer.
                if let (Some(close_visual), Some(close_hit)) =
                    (rects.close_visual_rect, rects.close_hit_rect)
                {
                    ui.allocate_ui_at_rect(close_hit, |ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let close = egui::Button::new(
                                RichText::new("×")
                                    .size(13.0)
                                    .strong()
                                    .color(with_alpha(Color32::from_rgb(196, 106, 36), alpha)),
                            )
                            .fill(with_alpha(Color32::from_rgb(255, 251, 244), alpha))
                            .stroke(Stroke::new(
                                0.75,
                                with_alpha(Color32::from_rgb(245, 162, 74), alpha),
                            ))
                            .rounding(Rounding::same(11.0));
                            if ui
                                .add_sized(close_visual.size(), close)
                                .on_hover_text("关闭气泡")
                                .clicked()
                            {
                                self.hide();
                            }
                        });
                    });
                }
            });
        action
    }
}

impl Default for SpeechBubble {
    fn default() -> Self {
        Self::new()
    }
}

fn bubble_layout(entry: &BubbleEntryConfig, config: &SpeechConfig) -> BubbleLayout {
    if config.bubble_style == BubbleStyle::Simple {
        let size = simple_bubble_size(entry, config);
        return BubbleLayout {
            width: size.x,
            height: size.y,
        };
    }

    match entry.size_preset {
        BubbleSizePreset::Small => BubbleLayout {
            width: CARD_WIDTH,
            height: CARD_HEIGHT,
        },
        BubbleSizePreset::Standard => BubbleLayout {
            width: 220.0,
            height: 120.0,
        },
        BubbleSizePreset::Large => BubbleLayout {
            width: 270.0,
            height: 150.0,
        },
    }
}

fn action_from_behavior(entry: &BubbleEntryConfig) -> BubbleAction {
    match entry.action_behavior {
        BubbleActionBehavior::OpenSettings => BubbleAction::OpenSettings,
        BubbleActionBehavior::FeedPet => BubbleAction::FeedPet {
            reset_timer: entry.reset_timer_on_action,
        },
        BubbleActionBehavior::TriggerHealthAction => BubbleAction::TriggerHealthAction {
            reset_timer: entry.reset_timer_on_action,
        },
        BubbleActionBehavior::RestPet => BubbleAction::RestPet,
        BubbleActionBehavior::CloseBubble | BubbleActionBehavior::None => BubbleAction::None,
    }
}

fn simple_bubble_size(entry: &BubbleEntryConfig, config: &SpeechConfig) -> Vec2 {
    const CONTENT_PADDING_X: f32 = 20.0;
    const BODY_PADDING_Y: f32 = 20.0;
    const TEXT_HEIGHT_SAFETY: f32 = 8.0;

    let typography = simple_typography(config);
    let text_width_limit = config.bubble_max_width.clamp(100.0, 180.0);
    let title_width = estimated_max_line_width(&entry.title_text, typography.title_size);
    let subtitle_width = entry
        .subtitle_text
        .as_deref()
        .filter(|text| !text.trim().is_empty())
        .map(|text| estimated_max_line_width(text, typography.subtitle_size))
        .unwrap_or(0.0);
    let desired_text_width = title_width
        .max(subtitle_width)
        .min(text_width_limit)
        .max(88.0);
    let visual_width = (desired_text_width + CONTENT_PADDING_X * 2.0).clamp(150.0, 248.0);
    let available_width = (visual_width - CONTENT_PADDING_X * 2.0).max(1.0);
    let title_lines =
        estimated_wrapped_line_count(&entry.title_text, available_width, typography.title_size);
    let subtitle_lines = entry
        .subtitle_text
        .as_deref()
        .filter(|text| !text.trim().is_empty())
        .map(|text| estimated_wrapped_line_count(text, available_width, typography.subtitle_size))
        .unwrap_or(0.0);
    let text_height = title_lines * typography.title_size * 1.45
        + if subtitle_lines > 0.0 {
            typography.title_subtitle_gap + subtitle_lines * typography.subtitle_size * 1.45
        } else {
            0.0
        };
    let body_height = (text_height + BODY_PADDING_Y * 2.0 + TEXT_HEIGHT_SAFETY).max(76.0);
    let visual_height = body_height + bubble_ui::SIMPLE_TAIL_INSET;

    egui::vec2(
        visual_width + bubble_ui::SIMPLE_PAINT_GUARD_X * 2.0,
        visual_height + bubble_ui::SIMPLE_PAINT_GUARD_TOP + bubble_ui::SIMPLE_PAINT_GUARD_BOTTOM,
    )
}

fn estimated_max_line_width(text: &str, font_size: f32) -> f32 {
    text.lines()
        .map(|line| estimated_text_width(line, font_size))
        .fold(0.0, f32::max)
}

fn estimated_wrapped_line_count(text: &str, max_width: f32, font_size: f32) -> f32 {
    text.split('\n')
        .map(|line| {
            if line.is_empty() {
                1.0
            } else {
                // Keep a small safety factor because real glyph metrics and line breaking
                // can be wider than the lightweight reservation estimate.
                ((estimated_text_width(line, font_size) * 1.08) / max_width.max(1.0))
                    .ceil()
                    .max(1.0)
            }
        })
        .sum::<f32>()
        .max(1.0)
}

fn estimated_text_width(text: &str, font_size: f32) -> f32 {
    text.chars()
        .map(|character| {
            if character.is_ascii_whitespace() {
                0.35
            } else if character.is_ascii() {
                0.58
            } else {
                1.0
            }
        })
        .sum::<f32>()
        * font_size
}

fn simple_typography(config: &SpeechConfig) -> BubbleTypography {
    let title_size = config.font_size.clamp(10.0, 32.0);
    BubbleTypography {
        title_size,
        subtitle_size: (title_size * 0.82).max(9.0),
        title_subtitle_gap: 7.0,
        badge_size: 9.0,
        action_size: 10.5,
    }
}

fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

fn centered_text_galley(
    ui: &egui::Ui,
    text: &str,
    font_id: FontId,
    color: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(font_id, color));
    job.wrap.max_width = max_width.max(1.0);
    // Center the galley as one text block when painting, while keeping every
    // wrapped row aligned to the same left edge inside that block.
    job.halign = egui::Align::LEFT;
    ui.painter().layout_job(job)
}

fn paint_badge(ui: &egui::Ui, slot_rect: egui::Rect, text: &str, font_size: f32, alpha: u8) {
    let text_color = with_alpha(Color32::from_rgb(177, 87, 31), alpha);
    let galley = centered_text_galley(
        ui,
        text,
        FontId::proportional(font_size),
        text_color,
        (slot_rect.width() - 16.0).max(1.0),
    );
    let pill_height = slot_rect.height().min((galley.size().y + 5.0).max(12.0));
    let pill_width = (galley.size().x + 16.0)
        .max(pill_height)
        .min(slot_rect.width());
    let pill_rect = egui::Rect::from_min_size(
        egui::pos2(slot_rect.left(), slot_rect.center().y - pill_height * 0.5),
        egui::vec2(pill_width, pill_height),
    );
    let rounding = Rounding::same(pill_height * 0.5);
    ui.painter().rect_filled(
        pill_rect,
        rounding,
        with_alpha(Color32::from_rgb(255, 232, 210), alpha),
    );
    ui.painter().rect_stroke(
        pill_rect,
        rounding,
        Stroke::new(0.8, with_alpha(Color32::from_rgb(245, 172, 105), alpha)),
    );
    let text_pos = centered_galley_pos(pill_rect, galley.rect, egui::Vec2::ZERO);
    ui.painter()
        .with_clip_rect(pill_rect)
        .galley(text_pos, galley, text_color);
}

fn layout_centered_text_group(
    ui: &egui::Ui,
    rect: egui::Rect,
    title: &str,
    subtitle: Option<&str>,
    typography: BubbleTypography,
    title_color: Color32,
    subtitle_color: Color32,
) -> (
    std::sync::Arc<egui::Galley>,
    Option<std::sync::Arc<egui::Galley>>,
    f32,
    f32,
) {
    let title_galley = centered_text_galley(
        ui,
        title,
        FontId::proportional(typography.title_size),
        title_color,
        rect.width(),
    );
    let subtitle_galley = subtitle.map(|text| {
        centered_text_galley(
            ui,
            text,
            FontId::proportional(typography.subtitle_size),
            subtitle_color,
            rect.width(),
        )
    });
    let gap = if subtitle_galley.is_some() {
        typography.title_subtitle_gap
    } else {
        0.0
    };
    let total_height = title_galley.size().y
        + gap
        + subtitle_galley
            .as_ref()
            .map(|galley| galley.size().y)
            .unwrap_or(0.0);
    (title_galley, subtitle_galley, gap, total_height)
}

fn paint_centered_text_group(
    ui: &egui::Ui,
    rect: egui::Rect,
    title: &str,
    subtitle: Option<&str>,
    alpha: u8,
    typography: BubbleTypography,
    visual_offset: Vec2,
) {
    paint_centered_text_group_impl(
        ui,
        rect,
        rect,
        title,
        subtitle,
        alpha,
        typography,
        visual_offset,
        false,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_fitted_centered_text_group(
    ui: &egui::Ui,
    rect: egui::Rect,
    clip_rect: egui::Rect,
    title: &str,
    subtitle: Option<&str>,
    alpha: u8,
    typography: BubbleTypography,
    visual_offset: Vec2,
) {
    paint_centered_text_group_impl(
        ui,
        rect,
        clip_rect,
        title,
        subtitle,
        alpha,
        typography,
        visual_offset,
        true,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_centered_text_group_impl(
    ui: &egui::Ui,
    rect: egui::Rect,
    clip_rect: egui::Rect,
    title: &str,
    subtitle: Option<&str>,
    alpha: u8,
    mut typography: BubbleTypography,
    visual_offset: Vec2,
    fit_to_height: bool,
) {
    if !rect.is_positive() || !clip_rect.is_positive() || title.trim().is_empty() {
        return;
    }

    let title_color = with_alpha(Color32::from_rgb(90, 47, 18), alpha);
    let subtitle = subtitle.filter(|text| !text.trim().is_empty());
    let subtitle_color = with_alpha(Color32::from_rgb(132, 88, 56), alpha);

    let (mut title_galley, mut subtitle_galley, mut gap, mut total_height) =
        layout_centered_text_group(
            ui,
            rect,
            title,
            subtitle,
            typography,
            title_color,
            subtitle_color,
        );

    while fit_to_height && total_height > rect.height() + 0.5 {
        let next_title = (typography.title_size * 0.9).max(8.5);
        let next_subtitle = (typography.subtitle_size * 0.9).max(8.0);
        let next_gap = (typography.title_subtitle_gap * 0.9).max(3.0);
        if (next_title - typography.title_size).abs() < 0.01
            && (next_subtitle - typography.subtitle_size).abs() < 0.01
            && (next_gap - typography.title_subtitle_gap).abs() < 0.01
        {
            break;
        }
        typography.title_size = next_title;
        typography.subtitle_size = next_subtitle;
        typography.title_subtitle_gap = next_gap;
        (title_galley, subtitle_galley, gap, total_height) = layout_centered_text_group(
            ui,
            rect,
            title,
            subtitle,
            typography,
            title_color,
            subtitle_color,
        );
    }

    let title_height = title_galley.size().y;
    let subtitle_height = subtitle_galley
        .as_ref()
        .map(|galley| galley.size().y)
        .unwrap_or(0.0);
    let block_top = rect.center().y + visual_offset.y - total_height * 0.5;
    let title_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left(), block_top),
        egui::vec2(rect.width(), title_height),
    );
    let title_pos = centered_galley_pos(
        title_rect,
        title_galley.rect,
        egui::vec2(visual_offset.x, 0.0),
    );
    let text_painter = ui.painter().with_clip_rect(clip_rect);
    text_painter.galley(title_pos, title_galley, title_color);

    if let Some(subtitle_galley) = subtitle_galley {
        let subtitle_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left(), block_top + title_height + gap),
            egui::vec2(rect.width(), subtitle_height),
        );
        let subtitle_pos = centered_galley_pos(
            subtitle_rect,
            subtitle_galley.rect,
            egui::vec2(visual_offset.x, 0.0),
        );
        text_painter.galley(subtitle_pos, subtitle_galley, subtitle_color);
    }
}

fn centered_galley_pos(
    rect: egui::Rect,
    galley_rect: egui::Rect,
    visual_offset: Vec2,
) -> egui::Pos2 {
    egui::pos2(
        rect.center().x + visual_offset.x - galley_rect.center().x,
        rect.center().y + visual_offset.y - galley_rect.center().y,
    )
}

fn warm_card_metrics(card_rect: egui::Rect) -> WarmCardMetrics {
    if card_rect.width() <= CARD_WIDTH + 1.0 {
        WarmCardMetrics {
            body_padding_x: 16.0,
            body_padding_top: 6.0,
            body_padding_bottom: 6.0,
            close_size: 19.0,
            close_margin_top: 7.0,
            close_margin_right: 7.0,
            close_gap: 6.0,
            badge_height: 12.0,
            badge_bottom_gap: 3.0,
            action_height: 18.0,
            action_top_gap: 3.0,
            action_min_width: 76.0,
            action_max_width: 104.0,
            typography: BubbleTypography {
                title_size: 12.0,
                subtitle_size: 9.0,
                title_subtitle_gap: 4.0,
                badge_size: 8.5,
                action_size: 10.0,
            },
        }
    } else if card_rect.width() <= 220.0 + 1.0 {
        WarmCardMetrics {
            body_padding_x: 18.0,
            body_padding_top: 7.0,
            body_padding_bottom: 7.0,
            close_size: 21.0,
            close_margin_top: 9.0,
            close_margin_right: 9.0,
            close_gap: 7.0,
            badge_height: 14.0,
            badge_bottom_gap: 4.0,
            action_height: 21.0,
            action_top_gap: 5.0,
            action_min_width: 84.0,
            action_max_width: 116.0,
            typography: BubbleTypography {
                title_size: 14.0,
                subtitle_size: 10.0,
                title_subtitle_gap: 6.0,
                badge_size: 9.5,
                action_size: 11.0,
            },
        }
    } else {
        WarmCardMetrics {
            body_padding_x: 22.0,
            body_padding_top: 11.0,
            body_padding_bottom: 11.0,
            close_size: 23.0,
            close_margin_top: 11.0,
            close_margin_right: 11.0,
            close_gap: 8.0,
            badge_height: 18.0,
            badge_bottom_gap: 7.0,
            action_height: 25.0,
            action_top_gap: 8.0,
            action_min_width: 92.0,
            action_max_width: 128.0,
            typography: BubbleTypography {
                title_size: 16.0,
                subtitle_size: 11.0,
                title_subtitle_gap: 8.0,
                badge_size: 10.5,
                action_size: 12.0,
            },
        }
    }
}

fn warm_card_rects(
    card_rect: egui::Rect,
    show_close_button: bool,
    show_badge: bool,
    show_action_button: bool,
) -> WarmCardRects {
    let metrics = warm_card_metrics(card_rect);
    let body_rect = bubble_ui::bubble_body_rect(card_rect);
    let close_visual_rect = show_close_button.then(|| {
        egui::Rect::from_min_size(
            egui::pos2(
                body_rect.right() - metrics.close_margin_right - metrics.close_size,
                body_rect.top() + metrics.close_margin_top,
            ),
            Vec2::splat(metrics.close_size),
        )
    });
    let close_hit_rect = close_visual_rect.map(|rect| rect.expand(3.0));

    let mut top = body_rect.top() + metrics.body_padding_top;
    let mut bottom = body_rect.bottom() - metrics.body_padding_bottom;
    let left = body_rect.left() + metrics.body_padding_x;
    let right = body_rect.right() - metrics.body_padding_x;

    let badge_rect = if show_badge {
        let badge_right = if let Some(close_rect) = close_visual_rect {
            right.min(close_rect.left() - metrics.close_gap)
        } else {
            right
        };
        let rect = egui::Rect::from_min_max(
            egui::pos2(left, top),
            egui::pos2(
                badge_right.max(left + 1.0),
                (top + metrics.badge_height).min(bottom),
            ),
        );
        top = (rect.bottom() + metrics.badge_bottom_gap).min(bottom);
        Some(rect)
    } else {
        None
    };

    let action_button_rect = if show_action_button {
        let available_width = (right - left - 8.0).max(1.0);
        let width = available_width
            .min(metrics.action_max_width)
            .max(metrics.action_min_width.min(available_width));
        let height = metrics.action_height.min((bottom - top).max(1.0));
        let rect = egui::Rect::from_center_size(
            egui::pos2(body_rect.center().x, bottom - height * 0.5),
            egui::vec2(width, height),
        );
        bottom = (rect.top() - metrics.action_top_gap).max(top);
        Some(rect)
    } else {
        None
    };

    let content_rect = egui::Rect::from_min_max(
        egui::pos2(left, top),
        egui::pos2(right.max(left + 1.0), bottom.max(top + 1.0)),
    );

    WarmCardRects {
        badge_rect,
        content_rect,
        close_visual_rect,
        close_hit_rect,
        action_button_rect,
    }
}

fn simple_bubble_rects(outer_rect: egui::Rect, show_close_button: bool) -> SimpleBubbleRects {
    const CONTENT_PADDING_Y: f32 = 14.0;
    const CONTENT_PADDING_X: f32 = 20.0;
    const CLOSE_SIZE: f32 = 20.0;
    const CLOSE_MARGIN_TOP: f32 = 8.0;
    const CLOSE_MARGIN_RIGHT: f32 = 8.0;

    let body_rect = bubble_ui::simple_bubble_body_rect(outer_rect);
    let close_visual_rect = show_close_button.then(|| {
        egui::Rect::from_min_size(
            egui::pos2(
                body_rect.right() - CLOSE_MARGIN_RIGHT - CLOSE_SIZE,
                body_rect.top() + CLOSE_MARGIN_TOP,
            ),
            Vec2::splat(CLOSE_SIZE),
        )
    });
    let close_hit_rect = close_visual_rect.map(|rect| rect.expand(3.0));
    let content_rect = egui::Rect::from_min_max(
        egui::pos2(
            body_rect.left() + CONTENT_PADDING_X,
            body_rect.top() + CONTENT_PADDING_Y,
        ),
        egui::pos2(
            (body_rect.right() - CONTENT_PADDING_X).max(body_rect.left() + CONTENT_PADDING_X + 1.0),
            (body_rect.bottom() - CONTENT_PADDING_Y).max(body_rect.top() + CONTENT_PADDING_Y + 1.0),
        ),
    );

    SimpleBubbleRects {
        content_rect,
        close_visual_rect,
        close_hit_rect,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn higher_priority_blocks_ordinary_but_same_priority_replaces() {
        let mut bubble = SpeechBubble::new();
        assert!(bubble.show_with_priority("健康", BubblePriority::Health));
        assert!(!bubble.show_with_priority("普通", BubblePriority::Ordinary));
        assert_eq!(bubble.text(), Some("健康"));
        assert!(bubble.show_with_priority("新健康", BubblePriority::Health));
        assert_eq!(bubble.text(), Some("新健康"));
    }

    #[test]
    fn completed_reminder_only_clears_its_own_bubble() {
        let mut bubble = SpeechBubble::new();
        bubble.show_with_priority("饥饿", BubblePriority::Hunger);
        bubble.hide_priority(BubblePriority::Health);
        assert_eq!(bubble.text(), Some("饥饿"));
        bubble.hide_priority(BubblePriority::Hunger);
        assert!(!bubble.is_visible());
    }

    #[test]
    fn settings_entry_replaces_ordinary_but_not_reminders() {
        let mut bubble = SpeechBubble::new();
        assert!(bubble.show_with_priority("普通", BubblePriority::Ordinary));
        assert!(bubble.show_settings_entry());
        assert_eq!(bubble.text(), Some("十一，需要小十一帮你调整点什么吗？"));

        assert!(bubble.show_with_priority("健康", BubblePriority::Health));
        assert!(!bubble.show_settings_entry());
        assert_eq!(bubble.text(), Some("健康"));
    }

    #[test]
    fn every_warm_card_uses_the_same_preview_matched_size() {
        let config = SpeechConfig::default();
        for _kind in [
            BubbleKind::NormalSpeech,
            BubbleKind::HoverSpeech,
            BubbleKind::HealthReminder,
            BubbleKind::HungerReminder,
            BubbleKind::SettingsEntry,
        ] {
            let entry = BubbleEntryConfig {
                size_preset: BubbleSizePreset::Small,
                ..Default::default()
            };
            let layout = bubble_layout(&entry, &config);
            assert_eq!(layout.width, CARD_WIDTH);
            assert_eq!(layout.height, CARD_HEIGHT);
        }
    }

    #[test]
    fn warm_card_content_rect_stays_inside_body_and_above_tail() {
        let card_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(220.0, 120.0));
        let body_rect = bubble_ui::bubble_body_rect(card_rect);
        let rects = warm_card_rects(card_rect, true, true, true);
        assert!(body_rect.contains_rect(rects.content_rect));
        assert!(rects.content_rect.bottom() <= body_rect.bottom());
        assert!((rects.content_rect.center().x - body_rect.center().x).abs() < 0.01);
    }

    #[test]
    fn warm_card_without_close_button_keeps_centered_text_area() {
        let card_rect =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(CARD_WIDTH, CARD_HEIGHT));
        let body_rect = bubble_ui::bubble_body_rect(card_rect);
        let rects = warm_card_rects(card_rect, false, false, false);
        assert_eq!(rects.content_rect.left(), body_rect.left() + 16.0);
        assert_eq!(rects.content_rect.right(), body_rect.right() - 16.0);
        assert!(rects.content_rect.center().distance(body_rect.center()) < 0.01);
    }

    #[test]
    fn simple_bubble_content_rect_keeps_symmetric_horizontal_padding() {
        let outer_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(186.0, 97.0));
        let body_rect = bubble_ui::simple_bubble_body_rect(outer_rect);
        let rects = simple_bubble_rects(outer_rect, true);
        assert_eq!(rects.content_rect.left(), body_rect.left() + 20.0);
        assert_eq!(rects.content_rect.right(), body_rect.right() - 20.0);
        assert!((rects.content_rect.center().x - body_rect.center().x).abs() < 0.01);
        assert!(body_rect.contains_rect(rects.content_rect));
        assert!(rects.content_rect.bottom() <= body_rect.bottom());
    }

    #[test]
    fn simple_close_button_never_shifts_the_text_center() {
        let outer_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(206.0, 101.0));
        let with_close = simple_bubble_rects(outer_rect, true);
        let without_close = simple_bubble_rects(outer_rect, false);
        assert_eq!(with_close.content_rect, without_close.content_rect);
        assert!(
            (with_close.content_rect.center().x - without_close.content_rect.center().x).abs()
                < 0.01
        );
    }

    #[test]
    fn centered_galley_position_accounts_for_center_aligned_origin() {
        let target = egui::Rect::from_min_size(egui::pos2(20.0, 30.0), egui::vec2(120.0, 60.0));
        let center_aligned_galley =
            egui::Rect::from_min_max(egui::pos2(-45.0, 0.0), egui::pos2(45.0, 20.0));
        let position = centered_galley_pos(target, center_aligned_galley, egui::vec2(0.0, -1.0));
        assert_eq!(position.x, target.center().x);
        assert_eq!(position.y, target.center().y - 11.0);
    }

    #[test]
    fn simple_size_counts_explicit_line_breaks_and_reserves_paint_guard() {
        let config = SpeechConfig {
            bubble_style: BubbleStyle::Simple,
            ..Default::default()
        };
        let entry = BubbleEntryConfig {
            title_text: "第一行\n第二行\n第三行".to_owned(),
            ..Default::default()
        };
        let size = simple_bubble_size(&entry, &config);
        let outer = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let visual = bubble_ui::simple_bubble_visual_rect(outer);
        let body = bubble_ui::simple_bubble_body_rect(outer);
        assert!(size.x > visual.width());
        assert!(size.y > visual.height());
        assert!(body.height() >= 76.0);
        assert_eq!(
            estimated_wrapped_line_count(&entry.title_text, 110.0, 10.0),
            3.0
        );
    }

    #[test]
    fn standard_warm_card_keeps_useful_space_with_badge_and_action() {
        let card_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(220.0, 120.0));
        let body_rect = bubble_ui::bubble_body_rect(card_rect);
        let rects = warm_card_rects(card_rect, true, true, true);
        assert!(rects.content_rect.height() >= 36.0);
        assert!((rects.content_rect.center().x - body_rect.center().x).abs() < 0.01);
        assert_eq!(
            rects.action_button_rect.expect("action button").center().x,
            body_rect.center().x
        );
        assert!(
            rects.badge_rect.expect("badge").right()
                < rects.close_visual_rect.expect("close button").left()
        );
    }

    #[test]
    fn simple_layout_reservation_matches_dynamic_draw_size() {
        let config = SpeechConfig {
            bubble_style: BubbleStyle::Simple,
            ..Default::default()
        };
        let entry = BubbleEntryConfig {
            title_text: "十一，今天也要一起加油呀".to_owned(),
            subtitle_text: Some("小十一会一直陪着你".to_owned()),
            ..Default::default()
        };
        let expected = simple_bubble_size(&entry, &config);
        let layout = bubble_layout(&entry, &config);
        assert_eq!(layout.width, expected.x);
        assert_eq!(layout.height, expected.y);
        assert!(layout.height > bubble_ui::SIMPLE_TAIL_INSET);
    }
}
