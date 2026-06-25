use super::super::{BROWN, LOCKED_TEXT, MUTED, ORANGE};
use eframe::egui::{self, Color32, RichText, Stroke};

pub(super) const STATUS_WIDTH: f32 = 126.0;
pub(super) const STATUS_HEIGHT: f32 = 156.0;

pub(super) fn render_status_card(ui: &mut egui::Ui, completed: bool) {
    let fill = if completed {
        Color32::from_rgb(255, 239, 214)
    } else {
        Color32::from_rgb(239, 236, 231)
    };
    let stroke_color = if completed {
        Color32::from_rgb(236, 178, 95)
    } else {
        Color32::from_rgb(207, 198, 188)
    };

    egui::Frame::none()
        .fill(fill)
        .rounding(18.0)
        .stroke(Stroke::new(1.0, stroke_color))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_width(STATUS_WIDTH);
            ui.set_min_height(STATUS_HEIGHT);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(if completed { "OK" } else { "--" })
                        .size(20.0)
                        .strong()
                        .color(if completed { ORANGE } else { LOCKED_TEXT }),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(if completed {
                        "\u{5df2}\u{89e3}\u{9501}"
                    } else {
                        "\u{5c1a}\u{672a}\u{89e3}\u{9501}"
                    })
                    .size(18.0)
                    .strong()
                    .color(if completed { BROWN } else { LOCKED_TEXT }),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(if completed {
                        "\u{5168}\u{6536}\u{96c6}\u{8fbe}\u{6210}"
                    } else {
                        "\u{96c6}\u{9f50}\u{5168}\u{90e8}\u{5f69}\u{86cb}\u{540e}\u{89e3}\u{9501}"
                    })
                    .size(11.5)
                    .color(if completed { MUTED } else { LOCKED_TEXT }),
                );
            });
        });
}
