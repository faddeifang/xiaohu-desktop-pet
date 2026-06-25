use crate::easter_egg::{
    final_egg_asset, EasterEggAsset, EasterEggDefinition, EASTER_EGG_DEFINITIONS,
    FINAL_EGG_DIALOGUE, FINAL_EGG_HINT, FINAL_EGG_ID, FINAL_EGG_NAME,
};
use crate::easter_egg_progress::EasterEggProgress;
use crate::settings::AppConfig;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CursorIcon, Rect, RichText, Sense, Stroke, TextureHandle,
};

const BROWN: Color32 = Color32::from_rgb(92, 48, 25);
const MUTED: Color32 = Color32::from_rgb(132, 101, 78);
const ORANGE: Color32 = Color32::from_rgb(255, 145, 47);
const ORANGE_LIGHT: Color32 = Color32::from_rgb(255, 184, 93);
const ORANGE_LINE: Color32 = Color32::from_rgb(238, 174, 105);
const PANEL: Color32 = Color32::from_rgb(255, 250, 242);
const CARD_UNLOCKED: Color32 = Color32::from_rgb(255, 249, 239);
const CARD_LOCKED: Color32 = Color32::from_rgb(245, 241, 235);
const LOCKED_TEXT: Color32 = Color32::from_rgb(136, 126, 117);
const LOCKED_BADGE: Color32 = Color32::from_rgb(221, 216, 210);
const PROGRESS_TRACK: Color32 = Color32::from_rgb(248, 228, 197);
const PROGRESS_TRACK_STROKE: Color32 = Color32::from_rgb(228, 197, 153);
const GRID_COLUMNS: usize = 3;
const GRID_ICON_MAX: f32 = 136.0;
const DETAIL_ICON_MAX: f32 = 280.0;
const FINAL_ICON_MAX: f32 = 118.0;

#[derive(Default)]
pub struct EasterEggGallery {
    regular_textures: Vec<EggTexturePair>,
    final_textures: Option<EggTexturePair>,
    selected: Option<SelectedEgg>,
}

struct EggTexturePair {
    colored: Option<TextureHandle>,
    grey: Option<TextureHandle>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SelectedEgg {
    Regular(usize),
    Final,
}

#[derive(Clone)]
struct EggPanelDetail<'a> {
    title: String,
    subtitle: String,
    description: String,
    unlocked: bool,
    texture: Option<&'a TextureHandle>,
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
                        definition.colored_asset(),
                    ),
                    grey: load_texture(
                        ctx,
                        &format!("easter-egg-{}-grey", definition.id),
                        definition.grey_asset(),
                    ),
                })
                .collect();
        }
        if self.final_textures.is_none() {
            self.final_textures = Some(EggTexturePair {
                colored: load_texture(ctx, "easter-egg-final-colored", final_egg_asset(true)),
                grey: load_texture(ctx, "easter-egg-final-grey", final_egg_asset(false)),
            });
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, config: &AppConfig, progress: &EasterEggProgress) {
        self.ensure_textures(ui.ctx());
        self.sync_selection(progress);

        let discovered = progress.discovered_regular_count();
        let total = EASTER_EGG_DEFINITIONS.len();
        let completion = completion_ratio(discovered, total);

        render_header(ui, discovered, total, completion);
        ui.add_space(16.0);

        let available_width = ui.available_width();
        let show_side_by_side = available_width >= 640.0;
        if show_side_by_side {
            let detail_width = (available_width * 0.32).clamp(228.0, 288.0);
            let gap = 16.0;
            let grid_width = (available_width - detail_width - gap).max(0.0);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(grid_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.render_grid(ui, config, progress),
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    vec2(detail_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.render_detail_panel(ui, config, progress),
                );
            });
        } else {
            self.render_grid(ui, config, progress);
            ui.add_space(14.0);
            self.render_detail_panel(ui, config, progress);
        }

        ui.add_space(14.0);
        self.render_final_strip(ui, config, progress, discovered, total, completion);
    }

    fn sync_selection(&mut self, progress: &EasterEggProgress) {
        self.selected = Some(match self.selected {
            Some(SelectedEgg::Regular(index)) if index < EASTER_EGG_DEFINITIONS.len() => {
                SelectedEgg::Regular(index)
            }
            Some(SelectedEgg::Final) => SelectedEgg::Final,
            _ => SelectedEgg::Regular(default_regular_selection(progress)),
        });
    }

    fn render_grid(&mut self, ui: &mut egui::Ui, config: &AppConfig, progress: &EasterEggProgress) {
        let spacing = ui.spacing().item_spacing.x;
        let total_width = ui.available_width();
        let raw_width =
            ((total_width - spacing * (GRID_COLUMNS as f32 - 1.0)) / GRID_COLUMNS as f32).max(96.0);
        let card_width = raw_width.clamp(108.0, 150.0);
        let icon_box = (card_width - 28.0).clamp(82.0, GRID_ICON_MAX);

        for (row_index, row) in EASTER_EGG_DEFINITIONS.chunks(GRID_COLUMNS).enumerate() {
            ui.columns(GRID_COLUMNS, |columns| {
                for column_index in 0..GRID_COLUMNS {
                    let Some(definition) = row.get(column_index) else {
                        continue;
                    };
                    let real_index = row_index * GRID_COLUMNS + column_index;
                    let unlocked = progress.is_discovered(definition.id);
                    let texture = self
                        .regular_textures
                        .get(real_index)
                        .and_then(|pair| select_texture(pair, unlocked));
                    let selected = self.selected == Some(SelectedEgg::Regular(real_index));
                    if render_regular_card(
                        &mut columns[column_index],
                        real_index,
                        definition,
                        texture,
                        unlocked,
                        selected,
                        icon_box,
                        card_width,
                        config,
                    ) {
                        self.selected = Some(SelectedEgg::Regular(real_index));
                    }
                }
            });
            ui.add_space(12.0);
        }
    }

    fn render_detail_panel(
        &self,
        ui: &mut egui::Ui,
        config: &AppConfig,
        progress: &EasterEggProgress,
    ) {
        let detail = self.selected_detail(config, progress);
        egui::Frame::none()
            .fill(PANEL)
            .rounding(20.0)
            .stroke(Stroke::new(1.0, ORANGE_LINE))
            .inner_margin(egui::Margin::same(18.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    render_centered_icon(
                        ui,
                        detail.texture,
                        ui.available_width().min(DETAIL_ICON_MAX),
                    );
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(detail.subtitle)
                            .size(12.0)
                            .color(if detail.unlocked { MUTED } else { LOCKED_TEXT }),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        status_badge(ui, detail.unlocked);
                    });
                });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(detail.title)
                        .size(26.0)
                        .strong()
                        .color(if detail.unlocked { BROWN } else { LOCKED_TEXT }),
                );
                ui.add_space(10.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(detail.description)
                            .size(14.0)
                            .color(if detail.unlocked { MUTED } else { LOCKED_TEXT }),
                    )
                    .wrap(),
                );
                ui.add_space(16.0);
                ui.separator();
                ui.add_space(12.0);
                ui.label(RichText::new("提示信息").size(13.0).strong().color(BROWN));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(if detail.unlocked {
                        "已发现彩蛋会继续保存在本地，下次打开仍会保留。"
                    } else {
                        "未发现的彩蛋会保留线索，但不会提前泄露真实内容。"
                    })
                    .size(13.0)
                    .color(if detail.unlocked { MUTED } else { LOCKED_TEXT }),
                );
            });
    }

    fn render_final_strip(
        &mut self,
        ui: &mut egui::Ui,
        config: &AppConfig,
        progress: &EasterEggProgress,
        discovered: usize,
        total: usize,
        completion: f32,
    ) {
        let unlocked = progress.is_discovered(FINAL_EGG_ID);
        let texture = self
            .final_textures
            .as_ref()
            .and_then(|pair| select_texture(pair, unlocked));
        let selected = self.selected == Some(SelectedEgg::Final);
        let stroke = if selected {
            Stroke::new(1.8, ORANGE)
        } else if unlocked {
            Stroke::new(1.4, ORANGE_LINE)
        } else {
            Stroke::new(1.0, Color32::from_rgb(210, 202, 194))
        };

        let inner = egui::Frame::none()
            .fill(if unlocked {
                Color32::from_rgb(255, 245, 228)
            } else {
                Color32::from_rgb(246, 243, 238)
            })
            .rounding(22.0)
            .stroke(stroke)
            .inner_margin(egui::Margin::same(18.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    render_centered_icon(ui, texture, FINAL_ICON_MAX);
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("终极彩蛋")
                                .size(13.0)
                                .strong()
                                .color(if unlocked { ORANGE } else { LOCKED_TEXT }),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(config.render_dialogue(FINAL_EGG_NAME))
                                .size(28.0)
                                .strong()
                                .color(if unlocked { BROWN } else { LOCKED_TEXT }),
                        );
                        ui.add_space(5.0);
                        ui.label(
                            RichText::new(config.render_dialogue(if unlocked {
                                FINAL_EGG_DIALOGUE
                            } else {
                                FINAL_EGG_HINT
                            }))
                            .size(13.5)
                            .color(if unlocked {
                                MUTED
                            } else {
                                LOCKED_TEXT
                            }),
                        );
                    });
                    ui.add_space(18.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(format!("{discovered} / {total}"))
                                .size(22.0)
                                .strong()
                                .color(if unlocked { ORANGE } else { LOCKED_TEXT }),
                        );
                        ui.add_space(8.0);
                        ui.add_sized([160.0, 16.0], ProgressBar::new(completion, unlocked));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        status_chip(ui, unlocked);
                    });
                });
            });
        let response = ui.interact(
            inner.response.rect,
            ui.make_persistent_id("easter-egg-final-strip"),
            Sense::click(),
        );
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if response.clicked() {
            self.selected = Some(SelectedEgg::Final);
        }
    }

    fn selected_detail<'a>(
        &'a self,
        config: &AppConfig,
        progress: &EasterEggProgress,
    ) -> EggPanelDetail<'a> {
        match self
            .selected
            .unwrap_or(SelectedEgg::Regular(default_regular_selection(progress)))
        {
            SelectedEgg::Regular(index) => {
                let definition = &EASTER_EGG_DEFINITIONS[index];
                let unlocked = progress.is_discovered(definition.id);
                EggPanelDetail {
                    title: if unlocked {
                        config.render_dialogue(definition.name)
                    } else {
                        "未发现的彩蛋".to_owned()
                    },
                    subtitle: format!("彩蛋 {:02}", index + 1),
                    description: config.render_dialogue(if unlocked {
                        definition.dialogue
                    } else {
                        definition.hint
                    }),
                    unlocked,
                    texture: self
                        .regular_textures
                        .get(index)
                        .and_then(|pair| select_texture(pair, unlocked)),
                }
            }
            SelectedEgg::Final => {
                let unlocked = progress.is_discovered(FINAL_EGG_ID);
                EggPanelDetail {
                    title: config.render_dialogue(FINAL_EGG_NAME),
                    subtitle: "终极彩蛋".to_owned(),
                    description: config.render_dialogue(if unlocked {
                        FINAL_EGG_DIALOGUE
                    } else {
                        FINAL_EGG_HINT
                    }),
                    unlocked,
                    texture: self
                        .final_textures
                        .as_ref()
                        .and_then(|pair| select_texture(pair, unlocked)),
                }
            }
        }
    }
}

struct ProgressBar {
    progress: f32,
    unlocked: bool,
}

impl ProgressBar {
    fn new(progress: f32, unlocked: bool) -> Self {
        Self {
            progress: progress.clamp(0.0, 1.0),
            unlocked,
        }
    }
}

impl egui::Widget for ProgressBar {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let desired_size = vec2(ui.available_width(), 16.0);
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::hover());
        let radius = rect.height() * 0.5;
        ui.painter().rect(
            rect,
            radius,
            PROGRESS_TRACK,
            Stroke::new(1.0, PROGRESS_TRACK_STROKE),
        );
        let fill_width = rect.width() * self.progress;
        if fill_width > 0.0 {
            let fill_rect = Rect::from_min_max(rect.min, pos2(rect.min.x + fill_width, rect.max.y));
            ui.painter().rect_filled(
                fill_rect,
                fill_width.min(rect.height()) * 0.5,
                if self.unlocked { ORANGE } else { ORANGE_LIGHT },
            );
        }
        response
    }
}

fn render_header(ui: &mut egui::Ui, discovered: usize, total: usize, completion: f32) {
    egui::Frame::none()
        .fill(Color32::from_rgb(255, 239, 214))
        .rounding(18.0)
        .stroke(Stroke::new(1.0, ORANGE_LINE))
        .inner_margin(egui::Margin::same(18.0))
        .show(ui, |ui| {
            ui.label(RichText::new("彩蛋收藏").size(31.0).strong().color(BROWN));
            ui.add_space(4.0);
            ui.label(
                RichText::new("这里记录你和小狐一起发现的小惊喜，继续探索更多彩蛋吧！")
                    .size(14.0)
                    .color(MUTED),
            );
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                let bar_width = (ui.available_width() - 142.0).max(120.0);
                ui.label(
                    RichText::new(format!("已发现 {discovered} / {total}"))
                        .size(15.0)
                        .strong()
                        .color(BROWN),
                );
                ui.add_space(12.0);
                ui.add_sized([bar_width, 16.0], ProgressBar::new(completion, false));
                ui.add_space(12.0);
                ui.label(
                    RichText::new(format!("收藏进度 {:.0}%", completion * 100.0))
                        .size(14.0)
                        .color(MUTED),
                );
            });
        });
}

fn render_regular_card(
    ui: &mut egui::Ui,
    index: usize,
    definition: &EasterEggDefinition,
    texture: Option<&TextureHandle>,
    unlocked: bool,
    selected: bool,
    icon_box: f32,
    card_width: f32,
    config: &AppConfig,
) -> bool {
    let stroke = if selected {
        Stroke::new(1.8, ORANGE)
    } else if unlocked {
        Stroke::new(1.0, ORANGE_LINE)
    } else {
        Stroke::new(1.0, Color32::from_rgb(210, 202, 194))
    };
    let inner = egui::Frame::none()
        .fill(if unlocked { CARD_UNLOCKED } else { CARD_LOCKED })
        .rounding(18.0)
        .stroke(stroke)
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(card_width);
            ui.set_min_height(icon_box + 86.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{:02}", index + 1))
                        .size(12.0)
                        .strong()
                        .color(if unlocked { MUTED } else { LOCKED_TEXT }),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_badge(ui, unlocked);
                });
            });
            ui.add_space(6.0);
            ui.vertical_centered(|ui| {
                render_centered_icon(ui, texture, icon_box);
                ui.add_space(6.0);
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
            });
        });
    let response = ui.interact(
        inner.response.rect,
        ui.make_persistent_id(("easter-egg-card", definition.id)),
        Sense::click(),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.clicked()
}

fn render_centered_icon(ui: &mut egui::Ui, texture: Option<&TextureHandle>, box_size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(box_size, box_size), Sense::hover());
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

fn status_badge(ui: &mut egui::Ui, unlocked: bool) {
    egui::Frame::none()
        .fill(if unlocked {
            Color32::from_rgb(255, 232, 200)
        } else {
            LOCKED_BADGE
        })
        .rounding(10.0)
        .inner_margin(egui::Margin::symmetric(8.0, 3.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(if unlocked { "已发现" } else { "未发现" })
                    .size(11.0)
                    .strong()
                    .color(if unlocked { ORANGE } else { LOCKED_TEXT }),
            );
        });
}

fn status_chip(ui: &mut egui::Ui, unlocked: bool) {
    egui::Frame::none()
        .fill(if unlocked {
            Color32::from_rgb(255, 232, 200)
        } else {
            Color32::from_rgb(236, 233, 228)
        })
        .rounding(26.0)
        .stroke(Stroke::new(
            1.0,
            if unlocked {
                ORANGE_LINE
            } else {
                Color32::from_rgb(204, 196, 188)
            },
        ))
        .inner_margin(egui::Margin::symmetric(14.0, 10.0))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(if unlocked {
                        "已解锁"
                    } else {
                        "尚未解锁"
                    })
                    .size(15.0)
                    .strong()
                    .color(if unlocked { BROWN } else { LOCKED_TEXT }),
                );
                if !unlocked {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("集齐全部彩蛋后解锁")
                            .size(11.5)
                            .color(LOCKED_TEXT),
                    );
                }
            });
        });
}

fn select_texture(pair: &EggTexturePair, discovered: bool) -> Option<&TextureHandle> {
    if discovered {
        pair.colored.as_ref()
    } else {
        pair.grey.as_ref()
    }
}

fn completion_ratio(discovered: usize, total: usize) -> f32 {
    if total == 0 {
        0.0
    } else {
        discovered as f32 / total as f32
    }
}

fn default_regular_selection(progress: &EasterEggProgress) -> usize {
    EASTER_EGG_DEFINITIONS
        .iter()
        .position(|definition| progress.is_discovered(definition.id))
        .unwrap_or(0)
}

fn load_texture(ctx: &egui::Context, name: &str, asset: EasterEggAsset) -> Option<TextureHandle> {
    let image = decode_color_image(asset)?;
    Some(ctx.load_texture(name, image, egui::TextureOptions::LINEAR))
}

fn decode_color_image(asset: EasterEggAsset) -> Option<egui::ColorImage> {
    let image = match image::load_from_memory(asset.bytes) {
        Ok(image) => image.to_rgba8(),
        Err(error) => {
            eprintln!(
                "easter-eggs: failed to decode image for id={} path={} error={}",
                asset.id, asset.path, error
            );
            return None;
        }
    };
    let size = [image.width() as usize, image.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(
        size,
        image.as_raw(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::easter_egg::{final_egg_asset, EASTER_EGG_DEFINITIONS};

    #[test]
    fn decode_rejects_invalid_png_bytes_without_panicking() {
        let asset = EasterEggAsset {
            id: "broken",
            path: "assets/eggs/broken.png",
            bytes: b"not-a-png",
        };
        assert!(decode_color_image(asset).is_none());
    }

    #[test]
    fn default_selection_prefers_first_discovered_regular_egg() {
        let mut progress = EasterEggProgress::default();
        progress.discover(EASTER_EGG_DEFINITIONS[3].id).unwrap();
        progress.discover(EASTER_EGG_DEFINITIONS[7].id).unwrap();

        assert_eq!(default_regular_selection(&progress), 3);
    }

    #[test]
    fn default_selection_falls_back_to_first_regular_egg() {
        let progress = EasterEggProgress::default();
        assert_eq!(default_regular_selection(&progress), 0);
    }

    #[test]
    fn final_asset_state_follows_progress_logic() {
        let mut progress = EasterEggProgress::default();
        assert_eq!(
            final_egg_asset(progress.is_discovered(FINAL_EGG_ID)).id,
            FINAL_EGG_ID
        );
        for definition in EASTER_EGG_DEFINITIONS {
            progress.discover(definition.id).unwrap();
        }
        assert!(progress.is_discovered(FINAL_EGG_ID));
        assert_eq!(
            final_egg_asset(progress.is_discovered(FINAL_EGG_ID)).id,
            FINAL_EGG_ID
        );
    }
}
