use crate::festival_reminder::LocalDateTime;
use eframe::egui;
use std::f32::consts::PI;
use std::time::{Duration, Instant};

pub const LONG_DRAG_DISTANCE_PX: f32 = 480.0;
pub const FAST_DRAG_MIN_DISTANCE_PX: f32 = 150.0;
pub const FAST_DRAG_SPEED_PX_PER_SECOND: f32 = 1_100.0;
pub const BODY_REGION_HOVER_DURATION: Duration = Duration::from_millis(1_600);
pub const LATE_NIGHT_START_MINUTE: u16 = 23 * 60;
pub const LATE_NIGHT_END_MINUTE: u16 = 5 * 60;

const GESTURE_TIMEOUT: Duration = Duration::from_millis(650);
const GESTURE_WINDOW: Duration = Duration::from_secs(5);

const CIRCLE_GAP_GRACE: Duration = Duration::from_millis(1_500);
const CIRCLE_WINDOW: Duration = Duration::from_secs(8);
const CIRCLE_MIN_RADIUS: f32 = 0.28;
const CIRCLE_MAX_RADIUS: f32 = 1.55;
const CIRCLE_MIN_MOVEMENT: f32 = 0.012;
const CIRCLE_MIN_TURN: f32 = PI * 1.45;
const CIRCLE_MIN_PATH_DISTANCE: f32 = 2.6;
const CIRCLE_MIN_DIRECTIONAL_RATIO: f32 = 0.58;
const CIRCLE_MIN_SECTORS: u32 = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BodyRegion {
    Ear,
    Belly,
    Tail,
    Paw,
}

impl BodyRegion {
    fn id(self) -> &'static str {
        match self {
            Self::Ear => "hover_ear",
            Self::Belly => "hover_belly",
            Self::Tail => "hover_tail",
            Self::Paw => "hover_paw",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Ear => 0,
            Self::Belly => 1,
            Self::Tail => 2,
            Self::Paw => 3,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct DragState {
    started_at: Instant,
    start: egui::Pos2,
    last: egui::Pos2,
    total_distance: f32,
}

#[derive(Clone, Copy, Debug)]
struct HoverState {
    region: BodyRegion,
    entered_at: Instant,
}

#[derive(Debug, Default)]
struct HorizontalMotion {
    started_at: Option<Instant>,
    last_at: Option<Instant>,
    last_x: Option<f32>,
    direction: i8,
    reversals: u8,
    distance: f32,
    min_x: f32,
    max_x: f32,
}

impl HorizontalMotion {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn update(&mut self, x: f32, now: Instant) {
        if self
            .last_at
            .is_some_and(|last| now.saturating_duration_since(last) > GESTURE_TIMEOUT)
            || self
                .started_at
                .is_some_and(|start| now.saturating_duration_since(start) > GESTURE_WINDOW)
        {
            self.reset();
        }
        self.last_at = Some(now);
        if self.started_at.is_none() {
            self.started_at = Some(now);
            self.last_x = Some(x);
            self.min_x = x;
            self.max_x = x;
            return;
        }
        let Some(previous) = self.last_x else {
            self.last_x = Some(x);
            return;
        };
        let delta = x - previous;
        if delta.abs() < 0.018 {
            return;
        }
        let next_direction = if delta > 0.0 { 1 } else { -1 };
        if self.direction != 0 && self.direction != next_direction {
            self.reversals = self.reversals.saturating_add(1);
        }
        self.direction = next_direction;
        self.distance += delta.abs();
        self.min_x = self.min_x.min(x);
        self.max_x = self.max_x.max(x);
        self.last_x = Some(x);
    }

    fn span(&self) -> f32 {
        self.max_x - self.min_x
    }
}

#[derive(Clone, Copy, Debug)]
struct CircleState {
    started_at: Instant,
    last_valid_at: Instant,
    last_movement_at: Instant,
    last_point: egui::Vec2,
    last_angle: f32,
    signed_angle: f32,
    absolute_angle: f32,
    path_distance: f32,
    visited_sectors: u8,
}

impl CircleState {
    fn new(point: egui::Vec2, angle: f32, now: Instant) -> Self {
        Self {
            started_at: now,
            last_valid_at: now,
            last_movement_at: now,
            last_point: point,
            last_angle: angle,
            signed_angle: 0.0,
            absolute_angle: 0.0,
            path_distance: 0.0,
            visited_sectors: circle_sector_mask(angle),
        }
    }
}

#[derive(Debug, Default)]
pub struct EasterEggTriggerState {
    drag: Option<DragState>,
    hover: Option<HoverState>,
    hover_emitted: [bool; 4],
    head_pat: HorizontalMotion,
    head_pat_emitted: bool,
    wave: HorizontalMotion,
    wave_emitted: bool,
    circle: Option<CircleState>,
    circle_emitted: bool,
    last_late_night_minute: Option<(i32, u8, u8, u8, u8)>,
}

impl EasterEggTriggerState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin_drag(&mut self, screen_pos: Option<egui::Pos2>, now: Instant) {
        self.reset_pointer_tracking();
        self.drag = screen_pos.map(|pos| DragState {
            started_at: now,
            start: pos,
            last: pos,
            total_distance: 0.0,
        });
    }

    pub fn update_drag(&mut self, screen_pos: Option<egui::Pos2>) {
        if let (Some(drag), Some(pos)) = (self.drag.as_mut(), screen_pos) {
            drag.total_distance += drag.last.distance(pos);
            drag.last = pos;
        }
    }

    pub fn finish_drag(
        &mut self,
        screen_pos: Option<egui::Pos2>,
        now: Instant,
    ) -> Vec<&'static str> {
        self.update_drag(screen_pos);
        let Some(drag) = self.drag.take() else {
            return Vec::new();
        };
        let mut ids = Vec::new();
        if is_long_drag(drag.start, drag.last) {
            ids.push("long_drag");
        }
        if is_fast_drag(
            drag.total_distance,
            now.saturating_duration_since(drag.started_at),
        ) {
            ids.push("fast_drag");
        }
        ids
    }

    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }

    pub fn update_pointer(
        &mut self,
        pointer_pos: Option<egui::Pos2>,
        image_rect: egui::Rect,
        now: Instant,
    ) -> Vec<&'static str> {
        let point = pointer_pos.and_then(|pos| normalize_in_rect(pos, image_rect));
        let around_center = pointer_pos.map(|pos| normalize_around_center(pos, image_rect));
        let mut ids = Vec::new();
        if let Some(id) = self.update_hover(point, now) {
            ids.push(id);
        }
        if let Some(id) = self.update_head_pat(point, now) {
            ids.push(id);
        }
        if let Some(id) = self.update_wave(point, now) {
            ids.push(id);
        }
        if let Some(id) = self.update_circle(around_center, now) {
            ids.push(id);
        }
        ids
    }

    pub fn reset_pointer_tracking(&mut self) {
        self.hover = None;
        self.head_pat.reset();
        self.wave.reset();
        self.circle = None;
    }

    pub fn check_late_night(&mut self, now: LocalDateTime) -> Option<&'static str> {
        let key = (now.year, now.month, now.day, now.hour, now.minute);
        if self.last_late_night_minute == Some(key) {
            return None;
        }
        self.last_late_night_minute = Some(key);
        is_late_night(now.hour, now.minute).then_some("late_night")
    }

    fn update_hover(
        &mut self,
        point: Option<egui::Pos2>,
        now: Instant,
    ) -> Option<&'static str> {
        let Some(region) = point.and_then(body_region_at) else {
            self.hover = None;
            return None;
        };
        if self.hover_emitted[region.index()] {
            self.hover = None;
            return None;
        }
        match self.hover {
            Some(state) if state.region == region => {
                if now.saturating_duration_since(state.entered_at) >= BODY_REGION_HOVER_DURATION {
                    self.hover_emitted[region.index()] = true;
                    self.hover = None;
                    Some(region.id())
                } else {
                    None
                }
            }
            _ => {
                self.hover = Some(HoverState {
                    region,
                    entered_at: now,
                });
                None
            }
        }
    }

    fn update_head_pat(
        &mut self,
        point: Option<egui::Pos2>,
        now: Instant,
    ) -> Option<&'static str> {
        if self.head_pat_emitted {
            return None;
        }
        let Some(point) = point.filter(|point| in_head(*point)) else {
            self.head_pat.reset();
            return None;
        };
        self.head_pat.update(point.x, now);
        let span = self.head_pat.span();
        if self.head_pat.reversals >= 5
            && self.head_pat.distance >= 0.48
            && (0.12..=0.44).contains(&span)
        {
            self.head_pat_emitted = true;
            self.head_pat.reset();
            return Some("head_pat");
        }
        None
    }

    fn update_wave(
        &mut self,
        point: Option<egui::Pos2>,
        now: Instant,
    ) -> Option<&'static str> {
        if self.wave_emitted {
            return None;
        }
        let Some(point) = point.filter(|point| {
            (-0.08..=1.08).contains(&point.x) && (0.20..=0.60).contains(&point.y)
        }) else {
            self.wave.reset();
            return None;
        };
        self.wave.update(point.x, now);
        if self.wave.reversals >= 4 && self.wave.distance >= 1.45 && self.wave.span() >= 0.55 {
            self.wave_emitted = true;
            self.wave.reset();
            return Some("mouse_wave");
        }
        None
    }

    fn update_circle(
        &mut self,
        point: Option<egui::Vec2>,
        now: Instant,
    ) -> Option<&'static str> {
        if self.circle_emitted {
            return None;
        }

        let Some(point) = point.filter(|point| {
            (CIRCLE_MIN_RADIUS..=CIRCLE_MAX_RADIUS).contains(&point.length())
        }) else {
            if self.circle.is_some_and(|state| {
                now.saturating_duration_since(state.last_valid_at) > CIRCLE_GAP_GRACE
                    || now.saturating_duration_since(state.started_at) > CIRCLE_WINDOW
            }) {
                self.circle = None;
            }
            return None;
        };

        let angle = point.y.atan2(point.x);
        let Some(mut state) = self.circle.take() else {
            self.circle = Some(CircleState::new(point, angle, now));
            return None;
        };

        if now.saturating_duration_since(state.started_at) > CIRCLE_WINDOW
            || now.saturating_duration_since(state.last_movement_at) > CIRCLE_GAP_GRACE
        {
            self.circle = Some(CircleState::new(point, angle, now));
            return None;
        }

        state.last_valid_at = now;
        let movement = (state.last_point - point).length();
        if movement >= CIRCLE_MIN_MOVEMENT {
            let delta = wrapped_angle_delta(state.last_angle, angle);
            state.signed_angle += delta;
            state.absolute_angle += delta.abs();
            state.path_distance += movement;
            state.last_point = point;
            state.last_angle = angle;
            state.last_movement_at = now;
            state.visited_sectors |= circle_sector_mask(angle);
        }

        let directional_ratio = if state.absolute_angle > 0.0 {
            state.signed_angle.abs() / state.absolute_angle
        } else {
            0.0
        };
        if state.signed_angle.abs() >= CIRCLE_MIN_TURN
            && state.path_distance >= CIRCLE_MIN_PATH_DISTANCE
            && directional_ratio >= CIRCLE_MIN_DIRECTIONAL_RATIO
            && state.visited_sectors.count_ones() >= CIRCLE_MIN_SECTORS
        {
            self.circle_emitted = true;
            self.circle = None;
            return Some("mouse_circle");
        }

        self.circle = Some(state);
        None
    }
}

pub fn is_long_drag(start: egui::Pos2, end: egui::Pos2) -> bool {
    start.distance(end) >= LONG_DRAG_DISTANCE_PX
}

pub fn is_fast_drag(distance: f32, duration: Duration) -> bool {
    !duration.is_zero()
        && distance >= FAST_DRAG_MIN_DISTANCE_PX
        && distance / duration.as_secs_f32() >= FAST_DRAG_SPEED_PX_PER_SECOND
}

pub fn is_late_night(hour: u8, minute: u8) -> bool {
    let minute_of_day = hour.min(23) as u16 * 60 + minute.min(59) as u16;
    minute_of_day >= LATE_NIGHT_START_MINUTE || minute_of_day < LATE_NIGHT_END_MINUTE
}

fn normalize_in_rect(pos: egui::Pos2, rect: egui::Rect) -> Option<egui::Pos2> {
    if !rect.contains(pos) || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return None;
    }
    Some(egui::pos2(
        (pos.x - rect.left()) / rect.width(),
        (pos.y - rect.top()) / rect.height(),
    ))
}

fn normalize_around_center(pos: egui::Pos2, rect: egui::Rect) -> egui::Vec2 {
    egui::vec2(
        (pos.x - rect.center().x) / (rect.width() * 0.5).max(1.0),
        (pos.y - rect.center().y) / (rect.height() * 0.5).max(1.0),
    )
}

fn body_region_at(point: egui::Pos2) -> Option<BodyRegion> {
    if ellipse(point, 0.36, 0.27, 0.11, 0.13)
        || ellipse(point, 0.64, 0.27, 0.11, 0.13)
    {
        return Some(BodyRegion::Ear);
    }
    if ellipse(point, 0.40, 0.86, 0.11, 0.09)
        || ellipse(point, 0.60, 0.86, 0.11, 0.09)
    {
        return Some(BodyRegion::Paw);
    }
    let tail = ellipse(point, 0.27, 0.70, 0.18, 0.25)
        || ellipse(point, 0.73, 0.70, 0.18, 0.25);
    if tail && (point.x <= 0.36 || point.x >= 0.64) {
        return Some(BodyRegion::Tail);
    }
    ellipse(point, 0.50, 0.68, 0.18, 0.19).then_some(BodyRegion::Belly)
}

fn in_head(point: egui::Pos2) -> bool {
    ellipse(point, 0.50, 0.41, 0.21, 0.18)
}

fn ellipse(point: egui::Pos2, x: f32, y: f32, rx: f32, ry: f32) -> bool {
    ((point.x - x) / rx).powi(2) + ((point.y - y) / ry).powi(2) <= 1.0
}

fn circle_sector_mask(angle: f32) -> u8 {
    let normalized = ((angle + PI) / (PI * 2.0)).clamp(0.0, 0.999_999);
    let sector = (normalized * 8.0).floor() as u32;
    1_u8 << sector
}

fn wrapped_angle_delta(from: f32, to: f32) -> f32 {
    let mut delta = to - from;
    while delta > PI {
        delta -= PI * 2.0;
    }
    while delta < -PI {
        delta += PI * 2.0;
    }
    delta
}

#[cfg(test)]
mod tests {
    use super::*;

    fn later(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    fn local(hour: u8, minute: u8) -> LocalDateTime {
        LocalDateTime {
            year: 2026,
            month: 6,
            day: 24,
            hour,
            minute,
        }
    }

    #[test]
    fn long_drag_boundary_and_directions() {
        let start = egui::Pos2::ZERO;
        assert!(!is_long_drag(start, egui::pos2(479.9, 0.0)));
        assert!(is_long_drag(start, egui::pos2(480.0, 0.0)));
        assert!(is_long_drag(start, egui::pos2(0.0, -480.0)));
    }

    #[test]
    fn fast_drag_rejects_jitter_slow_and_zero_duration() {
        assert!(!is_fast_drag(149.9, Duration::from_millis(1)));
        assert!(!is_fast_drag(200.0, Duration::ZERO));
        assert!(!is_fast_drag(200.0, Duration::from_secs(1)));
        assert!(is_fast_drag(220.0, Duration::from_millis(200)));
    }

    #[test]
    fn one_drag_can_unlock_both_drag_eggs() {
        let mut state = EasterEggTriggerState::new();
        let start = Instant::now();
        state.begin_drag(Some(egui::Pos2::ZERO), start);
        state.update_drag(Some(egui::pos2(500.0, 0.0)));
        assert_eq!(
            state.finish_drag(Some(egui::pos2(520.0, 0.0)), later(start, 200)),
            vec!["long_drag", "fast_drag"]
        );
        assert!(state.finish_drag(None, later(start, 300)).is_empty());
    }

    #[test]
    fn late_night_boundaries() {
        assert!(!is_late_night(22, 59));
        assert!(is_late_night(23, 0));
        assert!(is_late_night(4, 59));
        assert!(!is_late_night(5, 0));
    }

    #[test]
    fn late_night_is_checked_once_per_minute() {
        let mut state = EasterEggTriggerState::new();
        assert_eq!(state.check_late_night(local(23, 0)), Some("late_night"));
        assert_eq!(state.check_late_night(local(23, 0)), None);
        assert_eq!(state.check_late_night(local(12, 0)), None);
    }

    #[test]
    fn all_body_regions_have_distinct_hit_targets() {
        assert_eq!(
            body_region_at(egui::pos2(0.36, 0.27)),
            Some(BodyRegion::Ear)
        );
        assert_eq!(
            body_region_at(egui::pos2(0.50, 0.68)),
            Some(BodyRegion::Belly)
        );
        assert_eq!(
            body_region_at(egui::pos2(0.20, 0.70)),
            Some(BodyRegion::Tail)
        );
        assert_eq!(
            body_region_at(egui::pos2(0.40, 0.86)),
            Some(BodyRegion::Paw)
        );
    }

    #[test]
    fn hover_requires_full_dwell_and_does_not_repeat() {
        let mut state = EasterEggTriggerState::new();
        let start = Instant::now();
        let point = Some(egui::pos2(0.36, 0.27));
        assert_eq!(state.update_hover(point, start), None);
        assert_eq!(state.update_hover(point, later(start, 1_599)), None);
        assert_eq!(
            state.update_hover(point, later(start, 1_600)),
            Some("hover_ear")
        );
        assert_eq!(state.update_hover(point, later(start, 4_000)), None);
    }

    #[test]
    fn leaving_body_region_resets_hover_timer() {
        let mut state = EasterEggTriggerState::new();
        let start = Instant::now();
        let belly = Some(egui::pos2(0.50, 0.68));
        state.update_hover(belly, start);
        state.update_hover(None, later(start, 1_000));
        assert_eq!(state.update_hover(belly, later(start, 1_500)), None);
        assert_eq!(state.update_hover(belly, later(start, 3_000)), None);
        assert_eq!(
            state.update_hover(belly, later(start, 3_100)),
            Some("hover_belly")
        );
    }

    #[test]
    fn repeated_small_head_strokes_trigger_head_pat() {
        let mut state = EasterEggTriggerState::new();
        let start = Instant::now();
        let xs = [0.38, 0.58, 0.39, 0.59, 0.40, 0.58, 0.39];
        let mut found = None;
        for (index, x) in xs.into_iter().enumerate() {
            found = state.update_head_pat(
                Some(egui::pos2(x, 0.41)),
                later(start, index as u64 * 120),
            );
        }
        assert_eq!(found, Some("head_pat"));
    }

    #[test]
    fn wide_left_right_motion_triggers_wave() {
        let mut state = EasterEggTriggerState::new();
        let start = Instant::now();
        let xs = [0.10, 0.90, 0.12, 0.88, 0.11, 0.89];
        let mut found = None;
        for (index, x) in xs.into_iter().enumerate() {
            found = state.update_wave(
                Some(egui::pos2(x, 0.48)),
                later(start, index as u64 * 140),
            );
        }
        assert_eq!(found, Some("mouse_wave"));
    }

    #[test]
    fn narrow_motion_does_not_trigger_wave() {
        let mut state = EasterEggTriggerState::new();
        let start = Instant::now();
        for (index, x) in [0.40, 0.55, 0.41, 0.54, 0.42, 0.53]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                state.update_wave(
                    Some(egui::pos2(x, 0.48)),
                    later(start, index as u64 * 140),
                ),
                None
            );
        }
    }

    #[test]
    fn three_quarter_circle_triggers_circle_egg() {
        let mut state = EasterEggTriggerState::new();
        let start = Instant::now();
        let mut found = None;
        for index in 0..=18 {
            let angle = index as f32 / 24.0 * PI * 2.0;
            if found.is_none() {
                found = state.update_circle(
                    Some(egui::vec2(angle.cos() * 0.9, angle.sin() * 0.9)),
                    later(start, index * 90),
                );
            }
        }
        assert_eq!(found, Some("mouse_circle"));
    }

    #[test]
    fn brief_gap_does_not_cancel_circle() {
        let mut state = EasterEggTriggerState::new();
        let start = Instant::now();
        let mut found = None;
        for index in 0..=20 {
            let now = later(start, index * 90);
            if index == 8 {
                assert_eq!(state.update_circle(None, now), None);
                continue;
            }
            let angle = index as f32 / 24.0 * PI * 2.0;
            if found.is_none() {
                found = state.update_circle(
                    Some(egui::vec2(angle.cos() * 0.85, angle.sin() * 0.85)),
                    now,
                );
            }
        }
        assert_eq!(found, Some("mouse_circle"));
    }

    #[test]
    fn long_pause_resets_circle_progress() {
        let mut state = EasterEggTriggerState::new();
        let start = Instant::now();
        for index in 0..=7 {
            let angle = index as f32 / 24.0 * PI * 2.0;
            assert_eq!(
                state.update_circle(
                    Some(egui::vec2(angle.cos() * 0.9, angle.sin() * 0.9)),
                    later(start, index * 90),
                ),
                None
            );
        }
        assert_eq!(
            state.update_circle(
                Some(egui::vec2(-0.9, 0.0)),
                later(start, 7 * 90 + 1_501),
            ),
            None
        );
        assert!(state
            .circle
            .is_some_and(|circle| circle.signed_angle.abs() < 0.001));
    }

    #[test]
    fn reversing_arc_does_not_trigger_circle() {
        let mut state = EasterEggTriggerState::new();
        let start = Instant::now();
        for (index, angle) in [0.0_f32, 0.8, 1.6, 0.8, 0.0, -0.8, -1.6, -0.8, 0.0]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                state.update_circle(
                    Some(egui::vec2(angle.cos() * 0.9, angle.sin() * 0.9)),
                    later(start, index as u64 * 100),
                ),
                None
            );
        }
    }
}
