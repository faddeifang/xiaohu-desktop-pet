use super::gallery::EggPanelDetail;
use super::{
    BROWN, CARD_LOCKED, CARD_UNLOCKED, LOCKED_BADGE, LOCKED_TEXT, MUTED, ORANGE,
    ORANGE_LIGHT, ORANGE_LINE, PANEL, PROGRESS_TRACK, PROGRESS_TRACK_STROKE,
};
use crate::easter_egg::{
    EasterEggDefinition, FINAL_EGG_DIALOGUE, FINAL_EGG_HINT, FINAL_EGG_NAME,
};
use crate::settings::AppConfig;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CursorIcon, Order, Rect, ResizeDirection, RichText,
    Sense, Stroke, TextureHandle, ViewportCommand,
};

const GRID_ICON_MAX: f32 = 132.0;
const DETAIL_ICON_MAX: f32 = 240.0;
const FINAL_ICON_MAX: f32 = 112.0;

pub(super) fn render_header(
    ui: &mut egui::Ui,
    discovered: usize,
    total: usize,
    completion: f32,
) {
    egui::Frame::none()
        .fill(Color32::from_rgb(255, 239, 214))
        .rounding(18.0)
        .stroke(Stroke::new(1.0, ORANGE_LINE))
        .inner_margin(egui::Margin::same(18.0))
        .show(ui, |ui| {
            ui.label(RichText::new("收藏进度").size(27.0).strong().color(BROWN));
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    RichText::new("这里记录你和小狐一起发现的小惊喜，继续探索更多彩蛋吧！")
                        .size(14.0)
                        .color(MUTED),
                )
                .wrap(),
            );
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("已发现 {discovered} / {total}"))
                        .size(15.0)
                        .strong()
                        .color(BROWN),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("收藏进度 {:.0}%", completion * 100.0))
                            .size(14.0)
                            .color(MUTED),
                    );
                });
            });
            ui.add_space(8.0);
            ui.add_sized(
                [ui.available_width(), 16.0],
                ProgressBar::new(completion, false),
            );
        });
}

pub(super) fn grid_column_count(available_width: f32) -> usize {
    if available_width >= 620.0 {
        3
    } else if available_width >= 380.0 {
        2
    } else {
        1
    }
}

pub(super) fn render_regular_card(
    ui: &mut egui::Ui,
    index: usize,
    definition: &EasterEggDefinition,
    texture: Option<&TextureHandle>,
    unlocked: bool,
    selected: bool,
    config: &AppConfig,
) -> bool {
    let stroke = if selected {
        Stroke::new(1.8, ORANGE)
    } else if unlocked {
        Stroke::new(1.0, ORANGE_LINE)
    } else {
        Stroke::new(1.0, Color32::from_rgb(210, 202, 194))
    };

    let outer_width = ui.available_width().max(116.0);
    let content_width = (outer_width - 24.0).max(92.0);
    let icon_box = (content_width - 8.0).clamp(84.0, GRID_ICON_MAX);
    let inner = egui::Frame::none()
        .fill(if unlocked { CARD_UNLOCKED } else { CARD_LOCKED })
        .rounding(18.0)
        .stroke(stroke)
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(content_width);
            ui.set_min_height(icon_box + 78.0);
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
                ui.add(
                    egui::Label::new(
                        RichText::new(name).size(17.0).strong().color(if unlocked {
                            BROWN
                        } else {
                            LOCKED_TEXT
                        }),
                    )
                    .wrap(),
                );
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

pub(super) fn render_detail_panel(ui: &mut egui::Ui, detail: &EggPanelDetail<'_>) {
    egui::Frame::none()
        .fill(PANEL)
        .rounding(20.0)
        .stroke(Stroke::new(1.0, ORANGE_LINE))
        .inner_margin(egui::Margin::same(18.0))
        .show(ui, |ui| {
            let content_width = ui.available_width();
            if content_width >= 620.0 {
                ui.horizontal_top(|ui| {
                    let icon_box = (content_width * 0.34).clamp(170.0, DETAIL_ICON_MAX);
                    render_centered_icon(ui, detail.texture, icon_box);
                    ui.add_space(18.0);
                    ui.vertical(|ui| render_detail_text(ui, detail));
                });
            } else {
                ui.vertical_centered(|ui| {
                    let icon_box = ui.available_width().min(DETAIL_ICON_MAX);
                    render_centered_icon(ui, detail.texture, icon_box);
                });
                ui.add_space(10.0);
                render_detail_text(ui, detail);
            }
        });
}

pub(super) fn render_final_card(
    ui: &mut egui::Ui,
    texture: Option<&TextureHandle>,
    unlocked: bool,
    selected: bool,
    config: &AppConfig,
    discovered: usize,
    total: usize,
    completion: f32,
) -> egui::Response {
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
            if ui.available_width() >= 560.0 {
                ui.horizontal_top(|ui| {
                    render_centered_icon(ui, texture, FINAL_ICON_MAX);
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        render_final_text(ui, config, unlocked);
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{discovered} / {total}"))
                                    .size(18.0)
                                    .strong()
                                    .color(if unlocked { ORANGE } else { LOCKED_TEXT }),
                            );
                            ui.add_space(10.0);
                            ui.add_sized(
                                [ui.available_width(), 16.0],
                                ProgressBar::new(completion, unlocked),
                            );
                        });
                    });
                });
            } else {
                ui.vertical_centered(|ui| {
                    render_centered_icon(ui, texture, FINAL_ICON_MAX);
                });
                ui.add_space(10.0);
                render_final_text(ui, config, unlocked);
                ui.add_space(12.0);
                ui.label(
                    RichText::new(format!("收集进度 {discovered} / {total}"))
                        .size(15.0)
                        .strong()
                        .color(if unlocked { ORANGE } else { LOCKED_TEXT }),
                );
                ui.add_space(6.0);
                ui.add_sized(
                    [ui.available_width(), 16.0],
                    ProgressBar::new(completion, unlocked),
                );
            }
            ui.add_space(12.0);
            status_chip(ui, unlocked);
        });

    let response = ui.interact(
        inner.response.rect,
        ui.make_persistent_id("easter-egg-final-strip"),
        Sense::click(),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

pub(super) fn render_resize_grip(ctx: &egui::Context) {
    let screen = ctx.screen_rect();
    let size = vec2(24.0, 24.0);
    let position = pos2(screen.max.x - size.x - 9.0, screen.max.y - size.y - 9.0);

    egui::Area::new(egui::Id::new("settings-window-resize-grip"))
        .order(Order::Foreground)
        .fixed_pos(position)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(size, Sense::drag());
            if response.hovered() || response.dragged() {
                ctx.set_cursor_icon(CursorIcon::ResizeNwSe);
            }
            if response.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(ResizeDirection::SouthEast));
            }
            for offset in [0.0, 6.0, 12.0] {
                ui.painter().line_segment(
                    [
                        pos2(rect.max.x - 3.0 - offset, rect.max.y - 3.0),
                        pos2(rect.max.x - 3.0, rect.max.y - 3.0 - offset),
                    ],
                    Stroke::new(1.4, ORANGE_LINE),
                );
            }
        });
}

fn render_detail_text(ui: &mut egui::Ui, detail: &EggPanelDetail<'_>) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(&detail.subtitle)
                .size(12.0)
                .color(if detail.unlocked { MUTED } else { LOCKED_TEXT }),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            status_badge(ui, detail.unlocked);
        });
    });
    ui.add_space(8.0);
    ui.add(
        egui::Label::new(
            RichText::new(&detail.title)
                .size(26.0)
                .strong()
                .color(if detail.unlocked { BROWN } else { LOCKED_TEXT }),
        )
        .wrap(),
    );
    ui.add_space(10.0);
    ui.add(
        egui::Label::new(
            RichText::new(&detail.description)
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
    ui.add(
        egui::Label::new(
            RichText::new(if detail.unlocked {
                "已发现彩蛋会继续保存在本地，下次打开仍会保留。"
            } else {
                "未发现的彩蛋会保留线索，但不会提前泄露真实内容。"
            })
            .size(13.0)
            .color(if detail.unlocked { MUTED } else { LOCKED_TEXT }),
        )
        .wrap(),
    );
}

fn render_final_text(ui: &mut egui::Ui, config: &AppConfig, unlocked: bool) {
    ui.label(
        RichText::new("终极彩蛋")
            .size(13.0)
            .strong()
            .color(if unlocked { ORANGE } else { LOCKED_TEXT }),
    );
    ui.add_space(5.0);
    ui.add(
        egui::Label::new(
            RichText::new(config.render_dialogue(FINAL_EGG_NAME))
                .size(25.0)
                .strong()
                .color(if unlocked { BROWN } else { LOCKED_TEXT }),
        )
        .wrap(),
    );
    ui.add_space(5.0);
    ui.add(
        egui::Label::new(
            RichText::new(config.render_dialogue(if unlocked {
                FINAL_EGG_DIALOGUE
            } else {
                FINAL_EGG_HINT
            }))
            .size(13.5)
            .color(if unlocked { MUTED } else { LOCKED_TEXT }),
        )
        .wrap(),
    );
}

fn render_centered_icon(ui: &mut egui::Ui, texture: Option<&TextureHandle>, box_size: f32) {
    let box_size = box_size.max(1.0);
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
        .rounding(18.0)
        .stroke(Stroke::new(
            1.0,
            if unlocked {
                ORANGE_LINE
            } else {
                Color32::from_rgb(204, 196, 188)
            },
        ))
        .inner_margin(egui::Margin::symmetric(12.0, 7.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(if unlocked { "已解锁" } else { "尚未解锁" })
                    .size(13.0)
                    .strong()
                    .color(if unlocked { BROWN } else { LOCKED_TEXT }),
            );
        });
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responsive_grid_never_uses_more_than_three_columns() {
        assert_eq!(grid_column_count(300.0), 1);
        assert_eq!(grid_column_count(500.0), 2);
        assert_eq!(grid_column_count(900.0), 3);
    }
}
