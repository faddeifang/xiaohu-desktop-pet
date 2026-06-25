use super::super::{BROWN, LOCKED_TEXT, MUTED, ORANGE, ORANGE_LIGHT};
use crate::easter_egg::FINAL_EGG_NAME;
use crate::settings::AppConfig;
use eframe::egui::{self, RichText};

pub(super) fn render_title(ui: &mut egui::Ui, completed: bool, config: &AppConfig) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{7ec8}\u{6781}\u{5f69}\u{86cb} - \u{5168}\u{6536}\u{96c6}\u{5956}\u{52b1}")
                .size(14.5)
                .strong()
                .color(ORANGE),
        );
        ui.label(RichText::new("\u{2726}").size(18.0).color(ORANGE_LIGHT));
    });
    ui.add_space(10.0);
    ui.label(
        RichText::new(config.render_dialogue(FINAL_EGG_NAME))
            .size(28.0)
            .strong()
            .color(if completed { BROWN } else { LOCKED_TEXT }),
    );
}

pub(super) fn render_body(ui: &mut egui::Ui, body: String, completed: bool) {
    ui.add(
        egui::Label::new(
            RichText::new(body)
                .size(14.5)
                .color(if completed { MUTED } else { LOCKED_TEXT }),
        )
        .wrap(),
    );
}
