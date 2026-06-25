use eframe::egui::Color32;

pub(super) const BROWN: Color32 = Color32::from_rgb(92, 48, 25);
pub(super) const MUTED: Color32 = Color32::from_rgb(132, 101, 78);
pub(super) const ORANGE: Color32 = Color32::from_rgb(255, 145, 47);
pub(super) const ORANGE_LIGHT: Color32 = Color32::from_rgb(255, 184, 93);
pub(super) const ORANGE_LINE: Color32 = Color32::from_rgb(238, 174, 105);
pub(super) const PANEL: Color32 = Color32::from_rgb(255, 250, 242);
pub(super) const CARD_UNLOCKED: Color32 = Color32::from_rgb(255, 249, 239);
pub(super) const CARD_LOCKED: Color32 = Color32::from_rgb(245, 241, 235);
pub(super) const LOCKED_TEXT: Color32 = Color32::from_rgb(136, 126, 117);
pub(super) const LOCKED_BADGE: Color32 = Color32::from_rgb(221, 216, 210);
pub(super) const PROGRESS_TRACK: Color32 = Color32::from_rgb(248, 228, 197);
pub(super) const PROGRESS_TRACK_STROKE: Color32 = Color32::from_rgb(228, 197, 153);

mod assets;
mod final_card;
mod gallery;
mod legacy;
mod widgets {
    pub(super) use super::final_card::render_final_card;
    pub(super) use super::legacy::{
        render_detail_panel, render_header, render_regular_card, render_resize_grip,
    };
}

pub use gallery::EasterEggGallery;
