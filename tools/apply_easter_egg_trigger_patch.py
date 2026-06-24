from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "src" / "app.rs"
WORKFLOW = ROOT / ".github" / "workflows" / "apply-easter-egg-triggers.yml"
SELF = Path(__file__)


def replace_once(text: str, old: str, new: str, label: str) -> str:
    count = text.count(old)
    if count != 1:
        raise RuntimeError(f"{label}: expected exactly one match, found {count}")
    return text.replace(old, new, 1)


app = APP.read_text(encoding="utf-8")

app = replace_once(
    app,
    "use crate::easter_egg_progress::EasterEggProgressStore;\n"
    "use crate::easter_egg_runtime::{EasterEggFeedback, EasterEggRuntime};\n",
    "use crate::easter_egg_progress::EasterEggProgressStore;\n"
    "use crate::easter_egg_runtime::{EasterEggFeedback, EasterEggRuntime};\n"
    "use crate::easter_egg_triggers::EasterEggTriggerState;\n",
    "trigger import",
)

app = replace_once(
    app,
    "    easter_egg_runtime: EasterEggRuntime,\n"
    "    pending_easter_egg_feedbacks: VecDeque<EasterEggFeedback>,\n"
    "    assets_root: PathBuf,\n",
    "    easter_egg_runtime: EasterEggRuntime,\n"
    "    pending_easter_egg_feedbacks: VecDeque<EasterEggFeedback>,\n"
    "    easter_egg_triggers: EasterEggTriggerState,\n"
    "    assets_root: PathBuf,\n",
    "trigger field",
)

app = replace_once(
    app,
    "            easter_egg_runtime,\n"
    "            pending_easter_egg_feedbacks: VecDeque::new(),\n"
    "        };\n",
    "            easter_egg_runtime,\n"
    "            pending_easter_egg_feedbacks: VecDeque::new(),\n"
    "            easter_egg_triggers: EasterEggTriggerState::new(),\n"
    "        };\n",
    "trigger initialization",
)

app = replace_once(
    app,
    "        self.pet_window.cancel_pointer_gesture();\n"
    "        self.dragging = false;\n"
    "        if self.show_configured_bubble(BubbleTriggerMode::SettingsEntry, BubblePriority::Settings) {\n",
    "        self.pet_window.cancel_pointer_gesture();\n"
    "        self.easter_egg_triggers.cancel_drag();\n"
    "        self.easter_egg_triggers.reset_pointer_tracking();\n"
    "        self.dragging = false;\n"
    "        if self.show_configured_bubble(BubbleTriggerMode::SettingsEntry, BubblePriority::Settings) {\n",
    "right-click cancellation",
)

app = replace_once(
    app,
    "        self.settings.open(&self.config);\n"
    "        self.pet_window.cancel_pointer_gesture();\n"
    "        ctx.request_repaint();\n",
    "        self.settings.open(&self.config);\n"
    "        self.pet_window.cancel_pointer_gesture();\n"
    "        self.easter_egg_triggers.cancel_drag();\n"
    "        self.easter_egg_triggers.reset_pointer_tracking();\n"
    "        ctx.request_repaint();\n",
    "settings cancellation",
)

app = replace_once(
    app,
    "        if self.pending_easter_egg_feedbacks.is_empty()\n"
    "            || self.reminder_blocked()\n"
    "            || !self.pet_visible\n"
    "        {\n",
    "        if self.pending_easter_egg_feedbacks.is_empty()\n"
    "            || self.reminder_blocked()\n"
    "            || !self.pet_visible\n"
    "            || self.bubble.is_visible()\n"
    "        {\n",
    "feedback queue blocking",
)

app = replace_once(
    app,
    "    fn cancel_resize(&mut self) {\n"
    "        if self.resizing {\n"
    "            release_windows_pointer();\n"
    "        }\n"
    "        self.resizing = false;\n"
    "        self.resize_start_pointer_screen = None;\n"
    "        self.resize_anchor_bottom_center = None;\n"
    "        self.pet_window.cancel_pointer_gesture();\n"
    "        self.dragging = false;\n"
    "    }\n",
    "    fn cancel_resize(&mut self) {\n"
    "        if self.resizing {\n"
    "            release_windows_pointer();\n"
    "        }\n"
    "        self.resizing = false;\n"
    "        self.resize_start_pointer_screen = None;\n"
    "        self.resize_anchor_bottom_center = None;\n"
    "        self.pet_window.cancel_pointer_gesture();\n"
    "        self.easter_egg_triggers.cancel_drag();\n"
    "        self.easter_egg_triggers.reset_pointer_tracking();\n"
    "        self.dragging = false;\n"
    "    }\n",
    "resize cancellation",
)

app = replace_once(
    app,
    "            self.dragging = false;\n"
    "            self.pet_window.cancel_pointer_gesture();\n"
    "            self.bubble.hide_priority(BubblePriority::Ordinary);\n",
    "            self.dragging = false;\n"
    "            self.pet_window.cancel_pointer_gesture();\n"
    "            self.easter_egg_triggers.cancel_drag();\n"
    "            self.easter_egg_triggers.reset_pointer_tracking();\n"
    "            self.bubble.hide_priority(BubblePriority::Ordinary);\n",
    "resize start cancellation",
)

app = replace_once(
    app,
    "        if self.pending_festival.is_none() {\n"
    "            self.pending_festival = self\n"
    "                .festival_scheduler\n"
    "                .take_due(&self.config.festival_reminders, LocalDateTime::now());\n"
    "        }\n",
    "        let local_now = LocalDateTime::now();\n"
    "        if self.pending_festival.is_none() {\n"
    "            self.pending_festival = self\n"
    "                .festival_scheduler\n"
    "                .take_due(&self.config.festival_reminders, local_now);\n"
    "        }\n"
    "        if !self\n"
    "            .easter_egg_runtime\n"
    "            .progress()\n"
    "            .is_discovered(\"late_night\")\n"
    "        {\n"
    "            if let Some(id) = self.easter_egg_triggers.check_late_night(local_now) {\n"
    "                self.discover_easter_egg(ctx, id);\n"
    "            }\n"
    "            ctx.request_repaint_after(Duration::from_secs(30));\n"
    "        }\n",
    "late-night scheduling",
)

app = replace_once(
    app,
    "                if !self.pet_visible {\n"
    "                    self.pet_window.reset_hover();\n"
    "                    ui.allocate_response(ui.available_size(), Sense::hover());\n"
    "                    return;\n"
    "                }\n",
    "                if !self.pet_visible {\n"
    "                    self.pet_window.reset_hover();\n"
    "                    self.easter_egg_triggers.cancel_drag();\n"
    "                    self.easter_egg_triggers.reset_pointer_tracking();\n"
    "                    ui.allocate_response(ui.available_size(), Sense::hover());\n"
    "                    return;\n"
    "                }\n",
    "hidden pet reset",
)

old_interaction = """                    let interaction =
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
                    if self.pet_window.drag_started() {
                        self.dragging = true;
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
                        }
                        PetInteraction::DragEnd => {
                            self.dragging = false;
                            self.capture_position(ctx);
                            self.save_config();
                            if !self.hide_mode.is_hidden() {
                                self.say(DialogueKind::DragEnd);
                            }
                        }
                    }
                    if hover_entered && !settings_right_click {
                        self.trigger_hover_speech();
                    }
"""

new_interaction = """                    let interaction =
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
"""

app = replace_once(app, old_interaction, new_interaction, "interaction wiring")
APP.write_text(app, encoding="utf-8")

# Keep the feature branch clean after this one-shot migration has run.
SELF.unlink(missing_ok=True)
WORKFLOW.unlink(missing_ok=True)
