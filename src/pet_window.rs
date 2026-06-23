use eframe::egui;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PetInteraction {
    None,
    Click,
    DoubleClick,
    DragEnd,
}

#[derive(Debug)]
pub struct PetWindowState {
    dragged: bool,
    hovered_last_frame: bool,
    hover_entered: bool,
    drag_started: bool,
    pending_click_at: Option<Instant>,
    double_click_delay: Duration,
}

impl PetWindowState {
    pub fn new() -> Self {
        Self {
            dragged: false,
            hovered_last_frame: false,
            hover_entered: false,
            drag_started: false,
            pending_click_at: None,
            double_click_delay: Duration::from_millis(300),
        }
    }

    pub fn handle_response(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        allow_drag: bool,
    ) -> PetInteraction {
        let now = Instant::now();
        self.hover_entered = response.hovered() && !self.hovered_last_frame;
        self.drag_started = false;
        self.hovered_last_frame = response.hovered();
        let mut interaction = PetInteraction::None;

        if response.drag_started() && allow_drag {
            self.dragged = true;
            self.drag_started = true;
            self.pending_click_at = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        // Preserve the gesture's drag state until click/double-click handling is
        // complete. egui may report drag_stopped and clicked in the same frame.
        let dragged_this_gesture = self.dragged;
        if response.drag_stopped() && allow_drag && dragged_this_gesture {
            interaction = PetInteraction::DragEnd;
        }

        if response.double_clicked() && !dragged_this_gesture {
            self.pending_click_at = None;
            self.dragged = false;
            return PetInteraction::DoubleClick;
        }

        if response.clicked() && !dragged_this_gesture {
            self.pending_click_at = Some(now + self.double_click_delay);
        } else if dragged_this_gesture {
            self.pending_click_at = None;
        }

        if response.drag_stopped() {
            self.dragged = false;
        }

        if let Some(due) = self.pending_click_at {
            if now >= due {
                self.pending_click_at = None;
                // A due click is more specific than a hover edge.
                interaction = PetInteraction::Click;
            } else {
                ctx.request_repaint_after(due.saturating_duration_since(now));
            }
        }

        interaction
    }

    /// One-frame pulse set when the pointer crosses from outside to inside the
    /// pet response. Query after `handle_response`.
    pub fn hover_entered(&self) -> bool {
        self.hover_entered
    }

    /// One-frame pulse set only after pointer movement reaches the drag
    /// threshold. Query after `handle_response`.
    pub fn drag_started(&self) -> bool {
        self.drag_started
    }

    pub fn reset_hover(&mut self) {
        self.hovered_last_frame = false;
        self.hover_entered = false;
    }

    pub fn cancel_pointer_gesture(&mut self) {
        self.dragged = false;
        self.drag_started = false;
        self.pending_click_at = None;
    }
}

impl Default for PetWindowState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PET_RECT: egui::Rect =
        egui::Rect::from_min_max(egui::pos2(10.0, 10.0), egui::pos2(110.0, 110.0));

    fn pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn run_frame(
        ctx: &egui::Context,
        state: &mut PetWindowState,
        time: f64,
        events: Vec<egui::Event>,
    ) -> (PetInteraction, bool) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(200.0, 200.0),
            )),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut result = None;

        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let response = ui.allocate_rect(PET_RECT, egui::Sense::click_and_drag());
                let interaction = state.handle_response(ctx, &response, true);
                result = Some((interaction, state.hover_entered()));
            });
        });

        result.expect("pet response should be handled")
    }

    #[test]
    fn single_click_is_emitted_only_after_double_click_delay() {
        let ctx = egui::Context::default();
        let mut state = PetWindowState::new();
        let pos = PET_RECT.center();

        assert_eq!(
            run_frame(
                &ctx,
                &mut state,
                0.0,
                vec![egui::Event::PointerMoved(pos), pointer_button(pos, true)],
            )
            .0,
            PetInteraction::None
        );
        assert_eq!(
            run_frame(&ctx, &mut state, 0.1, vec![pointer_button(pos, false)],).0,
            PetInteraction::None
        );

        state.pending_click_at = Some(Instant::now());
        assert_eq!(
            run_frame(&ctx, &mut state, 0.4, Vec::new()).0,
            PetInteraction::Click
        );
        assert_eq!(
            run_frame(&ctx, &mut state, 0.5, Vec::new()).0,
            PetInteraction::None
        );
    }

    #[test]
    fn fast_double_click_emits_only_double_click() {
        let ctx = egui::Context::default();
        let mut state = PetWindowState::new();
        let pos = PET_RECT.center();

        run_frame(
            &ctx,
            &mut state,
            0.0,
            vec![egui::Event::PointerMoved(pos), pointer_button(pos, true)],
        );
        assert_eq!(
            run_frame(&ctx, &mut state, 0.05, vec![pointer_button(pos, false)],).0,
            PetInteraction::None
        );
        run_frame(&ctx, &mut state, 0.1, vec![pointer_button(pos, true)]);
        assert_eq!(
            run_frame(&ctx, &mut state, 0.15, vec![pointer_button(pos, false)],).0,
            PetInteraction::DoubleClick
        );

        assert!(state.pending_click_at.is_none());
        assert_eq!(
            run_frame(&ctx, &mut state, 0.5, Vec::new()).0,
            PetInteraction::None
        );
    }

    #[test]
    fn drag_emits_drag_end_without_click_or_double_click() {
        let ctx = egui::Context::default();
        let mut state = PetWindowState::new();
        let start = PET_RECT.center();
        let dragged = start + egui::vec2(30.0, 0.0);

        run_frame(
            &ctx,
            &mut state,
            -0.1,
            vec![egui::Event::PointerMoved(start)],
        );
        run_frame(
            &ctx,
            &mut state,
            0.0,
            vec![
                egui::Event::PointerMoved(start),
                pointer_button(start, true),
            ],
        );
        assert_eq!(
            run_frame(
                &ctx,
                &mut state,
                0.1,
                vec![egui::Event::PointerMoved(dragged)],
            )
            .0,
            PetInteraction::None
        );
        assert!(state.drag_started());
        assert_eq!(
            run_frame(&ctx, &mut state, 0.2, vec![pointer_button(dragged, false)],).0,
            PetInteraction::DragEnd
        );

        assert!(state.pending_click_at.is_none());
        assert_eq!(
            run_frame(&ctx, &mut state, 0.6, Vec::new()).0,
            PetInteraction::None
        );
    }

    #[test]
    fn hover_entered_pulses_only_on_entry_edges() {
        let ctx = egui::Context::default();
        let mut state = PetWindowState::new();
        let outside = egui::pos2(150.0, 150.0);
        let inside = PET_RECT.center();

        assert!(
            !run_frame(
                &ctx,
                &mut state,
                0.0,
                vec![egui::Event::PointerMoved(outside)],
            )
            .1
        );
        assert!(
            run_frame(
                &ctx,
                &mut state,
                0.1,
                vec![egui::Event::PointerMoved(inside)],
            )
            .1
        );
        assert!(!run_frame(&ctx, &mut state, 0.2, Vec::new()).1);
        assert!(
            !run_frame(
                &ctx,
                &mut state,
                0.3,
                vec![egui::Event::PointerMoved(outside)],
            )
            .1
        );
        assert!(
            run_frame(
                &ctx,
                &mut state,
                0.4,
                vec![egui::Event::PointerMoved(inside)],
            )
            .1
        );
    }
}
