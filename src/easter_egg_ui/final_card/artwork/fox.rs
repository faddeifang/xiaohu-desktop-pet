use eframe::egui::{pos2, vec2, Align2, Color32, Rect, TextureHandle, Ui};

pub(super) const FOX_DRAW_SIZE: f32 = 112.0;

pub(super) fn draw_fox(ui: &Ui, rect: Rect, texture: Option<&TextureHandle>) {
    let Some(texture) = texture else {
        return;
    };
    let source = texture.size_vec2();
    if source.x <= 0.0 || source.y <= 0.0 {
        return;
    }

    let center = rect.center();
    let target = Rect::from_center_size(
        pos2(center.x, center.y + 4.0),
        vec2(FOX_DRAW_SIZE, FOX_DRAW_SIZE),
    );
    let scale = (target.width() / source.x).min(target.height() / source.y);
    let draw_size = source * scale;
    let draw_rect = Align2::CENTER_CENTER.align_size_within_rect(draw_size, target);
    ui.painter().image(
        texture.id(),
        draw_rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}
