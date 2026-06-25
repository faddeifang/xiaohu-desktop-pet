mod animation;
mod app;
mod autostart;
mod bubble_content;
mod bubble_ui;
mod config;
mod dialogue;
mod easter_egg;
mod easter_egg_progress;
mod easter_egg_runtime;
mod easter_egg_triggers;
mod easter_egg_ui;
mod festival_reminder;
mod hide_mode;
mod pet_window;
mod png_image;
mod scheduler;
mod settings;
mod settings_window;
mod speech_bubble;

use app::PetApp;
use config::ConfigStore;
use eframe::egui;
use settings::APP_NAME;

fn main() -> eframe::Result<()> {
    let store = ConfigStore::new();
    let config = store.load_or_default();
    let initial_pos = egui::pos2(config.window.x, config.window.y);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_decorations(false)
        .with_transparent(true)
        .with_taskbar(config.window.show_taskbar_icon)
        .with_position(initial_pos)
        .with_inner_size(egui::vec2(
            240.0 * config.window.scale,
            260.0 * config.window.scale,
        ))
        .with_resizable(false);
    if config.window.always_on_top {
        viewport = viewport.with_always_on_top();
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(move |cc| Ok(Box::new(PetApp::new(cc, store, config)))),
    )
}
