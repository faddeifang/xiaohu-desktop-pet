use super::assets::load_texture;
use super::widgets::{
    render_detail_panel, render_final_card, render_header, render_regular_card, render_resize_grip,
};
use crate::easter_egg::{
    final_egg_asset, EASTER_EGG_DEFINITIONS, FINAL_EGG_DIALOGUE, FINAL_EGG_HINT, FINAL_EGG_ID,
    FINAL_EGG_NAME,
};
use crate::easter_egg_progress::EasterEggProgress;
use crate::settings::AppConfig;
use eframe::egui::{self, vec2, TextureHandle};

const GRID_COLUMNS: usize = 3;
const SIDE_BY_SIDE_MIN_WIDTH: f32 = 480.0;
const PREVIEW_GAP: f32 = 12.0;
const MIN_GRID_WIDTH: f32 = 294.0;
const MIN_PREVIEW_WIDTH: f32 = 168.0;

#[derive(Default)]
pub struct EasterEggGallery {
    regular_textures: Vec<EggTexturePair>,
    final_textures: Option<EggTexturePair>,
    selected: Option<SelectedEgg>,
}

pub(super) struct EggTexturePair {
    colored: Option<TextureHandle>,
    grey: Option<TextureHandle>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SelectedEgg {
    Regular(usize),
    Final,
}

pub(super) struct EggPanelDetail<'a> {
    pub(super) title: String,
    pub(super) subtitle: String,
    pub(super) description: String,
    pub(super) unlocked: bool,
    pub(super) texture: Option<&'a TextureHandle>,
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
        ui.add_space(14.0);

        let available_width = ui.available_width();
        if available_width >= SIDE_BY_SIDE_MIN_WIDTH {
            let max_preview_width =
                (available_width - PREVIEW_GAP - MIN_GRID_WIDTH).max(MIN_PREVIEW_WIDTH);
            let detail_width = (available_width * 0.29)
                .clamp(MIN_PREVIEW_WIDTH, 252.0)
                .min(max_preview_width);
            let grid_width = (available_width - detail_width - PREVIEW_GAP).max(MIN_GRID_WIDTH);

            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(grid_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.render_grid(ui, config, progress),
                );
                ui.add_space(PREVIEW_GAP);
                ui.allocate_ui_with_layout(
                    vec2(detail_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| render_detail_panel(ui, &self.selected_detail(config, progress)),
                );
            });
        } else {
            self.render_grid(ui, config, progress);
            ui.add_space(14.0);
            render_detail_panel(ui, &self.selected_detail(config, progress));
        }

        ui.add_space(14.0);
        let unlocked = progress.is_discovered(FINAL_EGG_ID);
        let texture = self
            .final_textures
            .as_ref()
            .and_then(|pair| select_texture(pair, unlocked));
        let response = render_final_card(
            ui,
            texture,
            unlocked,
            self.selected == Some(SelectedEgg::Final),
            config,
            discovered,
            total,
            completion,
        );
        if response.clicked() {
            self.selected = Some(SelectedEgg::Final);
        }

        render_resize_grip(ui.ctx());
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
        for (row_index, row) in EASTER_EGG_DEFINITIONS.chunks(GRID_COLUMNS).enumerate() {
            ui.columns(GRID_COLUMNS, |columns| {
                for (column_index, definition) in row.iter().enumerate() {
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
                        config,
                    ) {
                        self.selected = Some(SelectedEgg::Regular(real_index));
                    }
                }
            });
            ui.add_space(12.0);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_gallery_uses_three_columns() {
        assert_eq!(GRID_COLUMNS, 3);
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
    }
}
