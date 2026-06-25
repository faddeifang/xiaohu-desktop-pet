pub(super) mod artwork;
mod reward;

use crate::settings::AppConfig;
use eframe::egui::{self, TextureHandle};

pub(super) fn render_final_card(
    ui: &mut egui::Ui,
    texture: Option<&TextureHandle>,
    completed: bool,
    selected: bool,
    config: &AppConfig,
    found: usize,
    total: usize,
    ratio: f32,
) -> egui::Response {
    reward::render_final_card(
        ui,
        texture,
        completed,
        selected,
        config,
        found,
        total,
        ratio,
    )
}
