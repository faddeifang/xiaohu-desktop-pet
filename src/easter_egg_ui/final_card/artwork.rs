mod backdrop;
mod fox;

use self::backdrop::paint_backdrop;
use self::fox::draw_fox;
use eframe::egui::{self, vec2, Sense, TextureHandle};

pub(super) const ARTWORK_SIZE: f32 = 160.0;

pub(super) fn render_artwork(ui: &mut egui::Ui, texture: Option<&TextureHandle>) {
    let (rect, _) = ui.allocate_exact_size(vec2(ARTWORK_SIZE, ARTWORK_SIZE), Sense::hover());
    paint_backdrop(ui, rect);
    draw_fox(ui, rect, texture);
}
