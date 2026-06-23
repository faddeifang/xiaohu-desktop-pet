#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HideAnimation {
    None,
    Entering,
    Exiting,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HideState {
    Visible,
    Entering,
    Hidden,
    Exiting,
}

#[derive(Debug)]
pub struct HideMode {
    state: HideState,
}

impl HideMode {
    pub fn new(hidden: bool) -> Self {
        Self {
            state: if hidden {
                HideState::Hidden
            } else {
                HideState::Visible
            },
        }
    }

    /// Remains true while exiting so callers keep rendering the hole/show
    /// presentation until `finish_exit`.
    pub fn is_hidden(&self) -> bool {
        matches!(self.state, HideState::Hidden | HideState::Exiting)
    }

    pub fn is_transitioning(&self) -> bool {
        matches!(self.state, HideState::Entering | HideState::Exiting)
    }

    pub fn animation(&self) -> HideAnimation {
        match self.state {
            HideState::Entering => HideAnimation::Entering,
            HideState::Exiting => HideAnimation::Exiting,
            HideState::Visible | HideState::Hidden => HideAnimation::None,
        }
    }

    pub fn enter_hide_mode(&mut self) {
        if !matches!(self.state, HideState::Hidden | HideState::Entering) {
            self.state = HideState::Entering;
        }
    }

    pub fn exit_hide_mode(&mut self) {
        if !matches!(self.state, HideState::Visible | HideState::Exiting) {
            self.state = HideState::Exiting;
        }
    }

    pub fn finish_enter(&mut self) {
        if self.state == HideState::Entering {
            self.state = HideState::Hidden;
        }
    }

    pub fn finish_exit(&mut self) {
        if self.state == HideState::Exiting {
            self.state = HideState::Visible;
        }
    }

    pub fn set_hidden_without_animation(&mut self, hidden: bool) {
        self.state = if hidden {
            HideState::Hidden
        } else {
            HideState::Visible
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hide_and_show_transitions_reach_stable_states() {
        let mut mode = HideMode::new(false);
        mode.enter_hide_mode();
        assert_eq!(mode.animation(), HideAnimation::Entering);
        assert!(mode.is_transitioning());
        mode.finish_enter();
        assert!(mode.is_hidden());
        assert!(!mode.is_transitioning());

        mode.exit_hide_mode();
        assert_eq!(mode.animation(), HideAnimation::Exiting);
        mode.finish_exit();
        assert!(!mode.is_hidden());
        assert!(!mode.is_transitioning());
    }

    #[test]
    fn repeated_transition_requests_are_idempotent() {
        let mut mode = HideMode::new(false);
        mode.enter_hide_mode();
        mode.enter_hide_mode();
        assert_eq!(mode.animation(), HideAnimation::Entering);
        mode.finish_enter();
        mode.exit_hide_mode();
        mode.exit_hide_mode();
        assert_eq!(mode.animation(), HideAnimation::Exiting);
    }
}
