use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Rect, Stroke, Ui};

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
