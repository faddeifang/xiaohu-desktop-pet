use crate::settings::{HealthReminderConfig, HungerReminderConfig};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReminderKind {
    Health,
    Hunger,
}

#[derive(Debug, Default)]
struct ReminderTimer {
    next_at: Option<Instant>,
    interval: Option<Duration>,
}

impl ReminderTimer {
    fn sync(&mut self, enabled: bool, interval: Duration) {
        if !enabled {
            self.next_at = None;
            self.interval = None;
            return;
        }

        if self.next_at.is_none() || self.interval != Some(interval) {
            self.next_at = Some(Instant::now() + interval);
        }
        self.interval = Some(interval);
    }

    fn take_due(&mut self, now: Instant) -> bool {
        if self.next_at.is_none_or(|next_at| now < next_at) {
            return false;
        }

        if let Some(interval) = self.interval {
            self.next_at = Some(now + interval);
        } else {
            self.next_at = None;
        }
        true
    }

    fn next_delay(&self, now: Instant) -> Option<Duration> {
        self.next_at
            .map(|next_at| next_at.saturating_duration_since(now))
    }
}

#[derive(Debug, Default)]
pub struct ReminderScheduler {
    health: ReminderTimer,
    hunger: ReminderTimer,
}

impl ReminderScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sync(&mut self, health: &HealthReminderConfig, hunger: &HungerReminderConfig) {
        self.health.sync(
            health.enabled,
            Duration::from_secs(health.interval_minutes.saturating_mul(60)),
        );
        self.hunger.sync(
            hunger.enabled,
            Duration::from_secs(hunger.interval_minutes.saturating_mul(60)),
        );
    }

    pub fn take_due(&mut self) -> Vec<ReminderKind> {
        let now = Instant::now();
        let mut due = Vec::with_capacity(2);
        if self.health.take_due(now) {
            due.push(ReminderKind::Health);
        }
        if self.hunger.take_due(now) {
            due.push(ReminderKind::Hunger);
        }
        due
    }

    pub fn next_delay(&self) -> Option<Duration> {
        let now = Instant::now();
        [self.health.next_delay(now), self.hunger.next_delay(now)]
            .into_iter()
            .flatten()
            .min()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn reset_kind(&mut self, kind: ReminderKind) {
        match kind {
            ReminderKind::Health => self.health = ReminderTimer::default(),
            ReminderKind::Hunger => self.hunger = ReminderTimer::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{HealthReminderConfig, HungerReminderConfig};

    #[test]
    fn disabled_reminders_have_no_wakeup() {
        let mut scheduler = ReminderScheduler::new();
        let mut health = HealthReminderConfig::default();
        let mut hunger = HungerReminderConfig::default();
        health.enabled = false;
        hunger.enabled = false;
        scheduler.sync(&health, &hunger);
        assert!(scheduler.next_delay().is_none());
        assert!(scheduler.take_due().is_empty());
    }

    #[test]
    fn resetting_one_timer_preserves_the_other() {
        let mut scheduler = ReminderScheduler::new();
        let health = HealthReminderConfig::default();
        let hunger = HungerReminderConfig::default();
        scheduler.sync(&health, &hunger);
        scheduler.reset_kind(ReminderKind::Health);
        assert!(scheduler.health.next_at.is_none());
        assert!(scheduler.hunger.next_at.is_some());
    }
}
