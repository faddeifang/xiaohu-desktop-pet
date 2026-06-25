use eframe::egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Stroke, Ui};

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

    paint_sparkle(
        painter,
        pos2(rect.min.x + 18.0, rect.min.y + 18.0),
        8.0,
        Color32::from_rgb(255, 224, 174),
    );
    paint_sparkle(
        painter,
        pos2(rect.max.x - 18.0, rect.min.y + 31.0),
        7.0,
        Color32::from_rgb(255, 215, 150),
    );
}

fn paint_sparkle(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let main = Stroke::new(1.5, color);
    let minor = Stroke::new(1.0, color);
    let diagonal = radius * 0.45;

    painter.line_segment(
        [
            pos2(center.x, center.y - radius),
            pos2(center.x, center.y + radius),
        ],
        main,
    );
    painter.line_segment(
        [
            pos2(center.x - radius, center.y),
            pos2(center.x + radius, center.y),
        ],
        main,
    );
    painter.line_segment(
        [
            pos2(center.x - diagonal, center.y - diagonal),
            pos2(center.x + diagonal, center.y + diagonal),
        ],
        minor,
    );
    painter.line_segment(
        [
            pos2(center.x + diagonal, center.y - diagonal),
            pos2(center.x - diagonal, center.y + diagonal),
        ],
        minor,
    );
}
