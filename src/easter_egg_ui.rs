use crate::easter_egg::{
    EasterEggDefinition, EASTER_EGG_DEFINITIONS, FINAL_EGG_COLOR_ICON, FINAL_EGG_DIALOGUE,
    FINAL_EGG_GREY_ICON, FINAL_EGG_HINT, FINAL_EGG_NAME,
};
use crate::settings::AppConfig;
use eframe::egui::{self, pos2, Align2, Color32, Rect, RichText, Sense, Stroke, TextureHandle};
use std::collections::HashSet;

const BROWN: Color32 = Color32::from_rgb(92, 48, 25);
const MUTED: Color32 = Color32::from_rgb(132, 101, 78);
const ORANGE: Color32 = Color32::from_rgb(255, 145, 47);
const ORANGE_LINE: Color32 = Color32::from_rgb(238, 174, 105);
const CARD_UNLOCKED: Color32 = Color32::from_rgb(255, 247, 232);
const CARD_LOCKED: Color32 = Color32::from_rgb(245, 241, 235);
const LOCKED_TEXT: Color32 = Color32::from_rgb(136, 126, 117);
const PROGRESS_TRACK: Color32 = Color32::from_rgb(248, 228, 197);
const PROGRESS_TRACK_STROKE: Color32 = Color32::from_rgb(228, 197, 153);
const REGULAR_ICON_BOX: f32 = 108.0;
const FINAL_ICON_BOX: f32 = 132.0;

#[derive(Default)]
pub struct EasterEggGallery {
    regular_textures: Vec<EggTexturePair>,
    final_textures: Option<EggTexturePair>,
    discovered_ids: HashSet<String>,
}

struct EggTexturePair {
    colored: Option<TextureHandle>,
    grey: Option<TextureHandle>,
}

impl EasterEggGallery {
    pub fn ensure_textures(&mut self, ctx: &egui::Context) {
        if self.regular_textures.len() != EASTER_EGG_DEFINITIONS.len() {
            self.regular_textures = EASTER_EGG_DEFINITIONS
                .iter()
                .map(|definition| EggTexturePair {
                    colored: load_texture(
                        ctx,
                        &format!("easter-egg-{}-colored", definition.id),
                        definition.color_icon,
                    ),
                    grey: load_texture(
                        ctx,
                        &format!("easter-egg-{}-grey", definition.id),
                        definition.grey_icon,
                    ),
                })
                .collect();
        }
        if self.final_textures.is_none() {
            self.final_textures = Some(EggTexturePair {
                colored: load_texture(ctx, "easter-egg-final-colored", FINAL_EGG_COLOR_ICON),
                grey: load_texture(ctx, "easter-egg-final-grey", FINAL_EGG_GREY_ICON),
            });
        }
    }

    #[allow(dead_code)]
    pub fn set_discovered<I, S>(&mut self, ids: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.discovered_ids = ids.into_iter().map(Into::into).collect();
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, config: &AppConfig) {
        self.ensure_textures(ui.ctx());

        let discovered = EASTER_EGG_DEFINITIONS
            .iter()
            .filter(|definition| self.discovered_ids.contains(definition.id))
            .count();
        let total = EASTER_EGG_DEFINITIONS.len();
        let progress = if total == 0 {
            0.0
        } else {
            discovered as f32 / total as f32
        };

        egui::Frame::none()
            .fill(Color32::from_rgb(255, 239, 214))
            .rounding(14.0)
            .stroke(Stroke::new(1.0, ORANGE_LINE))
            .inner_margin(egui::Margin::same(14.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("和小狐相处时，留意那些悄悄出现的小惊喜。")
                                .size(14.0)
                                .color(BROWN),
                        );
                        ui.label(
                            RichText::new("未发现的彩蛋会以灰色纪念章显示，并保留一条线索。")
                                .size(12.0)
                                .color(MUTED),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("已发现 {discovered} / {total}"))
                                .size(15.0)
                                .strong()
                                .color(BROWN),
                        );
                    });
                });
                ui.add_space(8.0);
                render_progress_bar(ui, progress);
            });

        ui.add_space(14.0);
        for (row_index, row) in EASTER_EGG_DEFINITIONS.chunks(2).enumerate() {
            ui.columns(2, |columns| {
                for (column_index, definition) in row.iter().enumerate() {
                    let index = row_index * 2 + column_index;
                    let unlocked = self.discovered_ids.contains(definition.id);
                    let texture = self.regular_textures.get(index).and_then(|pair| {
                        if unlocked {
                            pair.colored.as_ref()
                        } else {
                            pair.grey.as_ref()
                        }
                    });
                    render_regular_card(
                        &mut columns[column_index],
                        index,
                        definition,
                        texture,
                        unlocked,
                        config,
                    );
                }
            });
            ui.add_space(12.0);
        }

        let final_unlocked = discovered == total;
        let final_texture = self.final_textures.as_ref().and_then(|pair| {
            if final_unlocked {
                pair.colored.as_ref()
            } else {
                pair.grey.as_ref()
            }
        });
        render_final_card(ui, final_texture, final_unlocked, config);
    }
}

fn render_regular_card(
    ui: &mut egui::Ui,
    index: usize,
    definition: &EasterEggDefinition,
    texture: Option<&TextureHandle>,
    unlocked: bool,
    config: &AppConfig,
) {
    egui::Frame::none()
        .fill(if unlocked { CARD_UNLOCKED } else { CARD_LOCKED })
        .rounding(16.0)
        .stroke(Stroke::new(
            1.0,
            if unlocked {
                ORANGE_LINE
            } else {
                Color32::from_rgb(210, 202, 194)
            },
        ))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_height(224.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("彩蛋 {:02}", index + 1))
                        .size(11.0)
                        .color(if unlocked { MUTED } else { LOCKED_TEXT }),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_badge(ui, unlocked);
                });
            });
            ui.add_space(5.0);
            ui.vertical_centered(|ui| {
                render_centered_icon(ui, texture, REGULAR_ICON_BOX);
                ui.add_space(4.0);
                let name = if unlocked {
                    config.render_dialogue(definition.name)
                } else {
                    "未发现的彩蛋".to_owned()
                };
                ui.label(RichText::new(name).size(17.0).strong().color(if unlocked {
                    BROWN
                } else {
                    LOCKED_TEXT
                }));
                ui.add_space(3.0);
                let description = if unlocked {
                    config.render_dialogue(definition.dialogue)
                } else {
                    config.render_dialogue(definition.hint)
                };
                ui.add_sized(
                    [ui.available_width(), 34.0],
                    egui::Label::new(RichText::new(description).size(12.5).color(if unlocked {
                        MUTED
                    } else {
                        LOCKED_TEXT
                    }))
                    .wrap(),
                );
            });
        });
}

fn render_final_card(
    ui: &mut egui::Ui,
    texture: Option<&TextureHandle>,
    unlocked: bool,
    config: &AppConfig,
) {
    egui::Frame::none()
        .fill(if unlocked {
            Color32::from_rgb(255, 235, 199)
        } else {
            Color32::from_rgb(239, 236, 232)
        })
        .rounding(18.0)
        .stroke(Stroke::new(
            1.4,
            if unlocked {
                ORANGE
            } else {
                Color32::from_rgb(198, 190, 183)
            },
        ))
        .inner_margin(egui::Margin::same(18.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                render_centered_icon(ui, texture, FINAL_ICON_BOX);
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("全收集彩蛋").size(12.0).color(if unlocked {
                            MUTED
                        } else {
                            LOCKED_TEXT
                        }));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            status_badge(ui, unlocked)
                        });
                    });
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(config.render_dialogue(FINAL_EGG_NAME))
                            .size(22.0)
                            .strong()
                            .color(if unlocked { BROWN } else { LOCKED_TEXT }),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(config.render_dialogue(if unlocked {
                                FINAL_EGG_DIALOGUE
                            } else {
                                FINAL_EGG_HINT
                            }))
                            .size(13.0)
                            .color(if unlocked {
                                MUTED
                            } else {
                                LOCKED_TEXT
                            }),
                        )
                        .wrap(),
                    );
                });
            });
        });
}

fn status_badge(ui: &mut egui::Ui, unlocked: bool) {
    egui::Frame::none()
        .fill(if unlocked {
            Color32::from_rgb(255, 207, 135)
        } else {
            Color32::from_rgb(221, 216, 210)
        })
        .rounding(10.0)
        .inner_margin(egui::Margin::symmetric(8.0, 3.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(if unlocked { "已发现" } else { "未发现" })
                    .size(11.0)
                    .strong()
                    .color(if unlocked { BROWN } else { LOCKED_TEXT }),
            );
        });
}

fn render_progress_bar(ui: &mut egui::Ui, progress: f32) {
    let progress = progress.clamp(0.0, 1.0);
    ui.label(
        RichText::new(format!("收藏进度 {:.0}%", progress * 100.0))
            .size(14.0)
            .strong()
            .color(BROWN),
    );
    ui.add_space(6.0);
    let desired_size = egui::vec2(ui.available_width(), 16.0);
    let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());
    let radius = rect.height() * 0.5;
    ui.painter().rect(
        rect,
        radius,
        PROGRESS_TRACK,
        Stroke::new(1.0, PROGRESS_TRACK_STROKE),
    );
    let fill_width = rect.width() * progress;
    if fill_width > 0.0 {
        let fill_rect = Rect::from_min_max(rect.min, pos2(rect.min.x + fill_width, rect.max.y));
        ui.painter()
            .rect_filled(fill_rect, fill_width.min(rect.height()) * 0.5, ORANGE);
    }
}

fn render_centered_icon(ui: &mut egui::Ui, texture: Option<&TextureHandle>, box_size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(box_size, box_size), Sense::hover());
    let Some(texture) = texture else {
        return;
    };
    let texture_size = texture.size_vec2();
    if texture_size.x <= 0.0 || texture_size.y <= 0.0 {
        return;
    }
    let scale = (box_size / texture_size.x).min(box_size / texture_size.y);
    let draw_size = texture_size * scale;
    let image_rect = Align2::CENTER_CENTER.align_size_within_rect(draw_size, rect);
    ui.painter().image(
        texture.id(),
        image_rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

fn load_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(ctx.load_texture(
        name,
        egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
        egui::TextureOptions::LINEAR,
    ))
}
