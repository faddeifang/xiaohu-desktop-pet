use super::super::{BROWN, LOCKED_TEXT, ORANGE, ORANGE_LIGHT};
use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Ui};

pub(super) fn paint_backdrop(ui: &Ui, rect: Rect) {
    let painter = ui.painter();
    let center = rect.center();
    let pedestal = Rect::from_center_size(
        pos2(center.x, rect.max.y - 14.0),
        vec2(rect.width() * 0.92, 22.0),
    );

    painter.circle_filled(center, 68.0, Color32::from_rgb(255, 236, 205));
    painter.circle_stroke(
        center,
        70.0,
        Stroke::new(1.4, Color32::from_rgb(248, 226, 194)),
    );
    painter.circle_stroke(
        center,
        76.0,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 245, 229, 220)),
    );
    painter.rect(
        pedestal,
        11.0,
        Color32::from_rgb(247, 214, 162),
        Stroke::new(1.0, Color32::from_rgb(232, 185, 115)),
    );
    painter.text(
        pos2(rect.min.x + 12.0, rect.min.y + 12.0),
        Align2::LEFT_TOP,
        "\u{2726}",
        FontId::proportional(18.0),
        Color32::from_rgb(255, 224, 174),
    );
    painter.text(
        pos2(rect.max.x - 16.0, rect.min.y + 26.0),
        Align2::CENTER_TOP,
        "\u{2726}",
        FontId::proportional(16.0),
        Color32::from_rgb(255, 215, 150),
    );
}

pub(super) fn render_gauge(ui: &mut eframe::egui::Ui, found: usize, total: usize, ratio: f32, done: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{found} / {total}")).size(22.0).strong().color(ORANGE));
        ui.label(RichText::new("|").size(18.0).color(ORANGE_LIGHT));
        ui.label(
            RichText::new(if done {
                "\u{5df2}\u{5168}\u{90e8}\u{6536}\u{96c6}"
            } else {
                "\u{6536}\u{96c6}\u{4e2d}"
            })
            .size(15.0)
            .color(if done { BROWN } else { LOCKED_TEXT }),
        );
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width().max(80.0), 14.0), Sense::hover());
        ui.painter().rect(rect, 7.0, Color32::from_rgb(255, 241, 220), Stroke::new(1.0, Color32::from_rgb(240, 201, 148)));
        let width = rect.width() * ratio.clamp(0.0, 1.0);
        if width > 0.0 {
            let fill = Rect::from_min_max(rect.min, pos2(rect.min.x + width, rect.max.y));
            ui.painter().rect_filled(fill, 7.0, if done { ORANGE } else { ORANGE_LIGHT });
        }
    });
}
