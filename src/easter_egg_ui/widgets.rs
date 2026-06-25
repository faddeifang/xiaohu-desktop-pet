use super::gallery::EggPanelDetail;
use super::{
    BROWN, CARD_LOCKED, CARD_UNLOCKED, LOCKED_BADGE, LOCKED_TEXT, MUTED, ORANGE, ORANGE_LIGHT,
    ORANGE_LINE, PANEL, PROGRESS_TRACK, PROGRESS_TRACK_STROKE,
};
use crate::easter_egg::{EasterEggDefinition, FINAL_EGG_DIALOGUE, FINAL_EGG_HINT, FINAL_EGG_NAME};
use crate::settings::AppConfig;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CursorIcon, Order, Rect, ResizeDirection, RichText, Sense,
    Stroke, TextureHandle, ViewportCommand,
};

const GRID_ICON_MAX: f32 = 92.0;
const DETAIL_ICON_MAX: f32 = 184.0;
const FINAL_ICON_MAX: f32 = 94.0;
const FINAL_STATUS_WIDTH: f32 = 96.0;
const DETAIL_MIN_HEIGHT: f32 = 500.0;

pub(super) fn render_header(ui: &mut egui::Ui, discovered: usize, total: usize, completion: f32) {
    ui.add(
        egui::Label::new(
            RichText::new("这里记录你发现的所有彩蛋，继续探索更多惊喜吧！")
                .size(14.0)
                .color(MUTED),
        )
        .wrap(),
    );
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("已发现  {discovered} / {total}"))
                .size(16.0)
                .strong()
                .color(BROWN),
        );
        ui.add_space(10.0);
        let bar_width = (ui.available_width() - 52.0).max(90.0);
        ui.add_sized([bar_width, 14.0], ProgressBar::new(completion, false));
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!("{:.0}%", completion * 100.0))
                .size(13.0)
                .color(MUTED),
        );
    });
}

pub(super) fn render_regular_card(
    ui: &mut egui::Ui,
    _index: usize,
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

    let outer_width = ui.available_width().max(86.0);
    let content_width = (outer_width - 16.0).max(66.0);
    let icon_box = (content_width - 10.0).clamp(54.0, GRID_ICON_MAX);
    let inner = egui::Frame::none()
        .fill(if unlocked { CARD_UNLOCKED } else { CARD_LOCKED })
        .rounding(14.0)
        .stroke(stroke)
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            ui.set_width(content_width);
            ui.set_min_height(icon_box + 52.0);
            ui.vertical_centered(|ui| {
                render_centered_icon(ui, texture, icon_box);
                ui.add_space(4.0);
                let name = if unlocked {
                    config.render_dialogue(definition.name)
                } else {
                    "神秘彩蛋".to_owned()
                };
                ui.add(
                    egui::Label::new(RichText::new(name).size(14.0).strong().color(if unlocked {
                        BROWN
                    } else {
                        LOCKED_TEXT
                    }))
                    .wrap(),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(if unlocked {
                        "已发现  ●"
                    } else {
                        "未发现  □"
                    })
                    .size(11.0)
                    .color(if unlocked { ORANGE } else { LOCKED_TEXT }),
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
        .rounding(18.0)
        .stroke(Stroke::new(1.0, ORANGE_LINE))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_height(DETAIL_MIN_HEIGHT);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&detail.subtitle)
                        .size(11.5)
                        .color(if detail.unlocked { MUTED } else { LOCKED_TEXT }),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_badge(ui, detail.unlocked);
                });
            });
            ui.add_space(10.0);
            ui.vertical_centered(|ui| {
                let icon_box = ui.available_width().min(DETAIL_ICON_MAX);
                render_centered_icon(ui, detail.texture, icon_box);
            });
            ui.add_space(10.0);
            ui.add(
                egui::Label::new(
                    RichText::new(&detail.title)
                        .size(22.0)
                        .strong()
                        .color(if detail.unlocked { BROWN } else { LOCKED_TEXT }),
                )
                .wrap(),
            );
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(
                    RichText::new(&detail.description)
                        .size(13.0)
                        .color(if detail.unlocked { MUTED } else { LOCKED_TEXT }),
                )
                .wrap(),
            );
            ui.add_space(14.0);
            ui.separator();
            ui.add_space(10.0);
            ui.label(RichText::new("提示信息").size(12.5).strong().color(BROWN));
            ui.add_space(5.0);
            ui.add(
                egui::Label::new(
                    RichText::new(if detail.unlocked {
                        "这个彩蛋已经收入收藏，会一直保存在本地。"
                    } else {
                        "未发现的彩蛋会保留线索，继续和小狐互动看看吧。"
                    })
                    .size(12.0)
                    .color(if detail.unlocked { MUTED } else { LOCKED_TEXT }),
                )
                .wrap(),
            );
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
        .rounding(20.0)
        .stroke(stroke)
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            if ui.available_width() >= 520.0 {
                let gap = 14.0;
                let text_width =
                    (ui.available_width() - FINAL_ICON_MAX - FINAL_STATUS_WIDTH - gap * 2.0)
                        .max(240.0);

                ui.horizontal_top(|ui| {
                    render_centered_icon(ui, texture, FINAL_ICON_MAX);
                    ui.add_space(gap);
                    ui.allocate_ui_with_layout(
                        vec2(text_width, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            render_final_text(ui, config, unlocked);
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{discovered} / {total}"))
                                        .size(16.0)
                                        .strong()
                                        .color(if unlocked { ORANGE } else { LOCKED_TEXT }),
                                );
                                ui.add_space(8.0);
                                ui.add_sized(
                                    [ui.available_width(), 14.0],
                                    ProgressBar::new(completion, unlocked),
                                );
                            });
                        },
                    );
                    ui.add_space(gap);
                    ui.allocate_ui_with_layout(
                        vec2(FINAL_STATUS_WIDTH, FINAL_ICON_MAX),
                        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            status_chip(ui, unlocked);
                        },
                    );
                });
            } else {
                ui.vertical_centered(|ui| render_centered_icon(ui, texture, FINAL_ICON_MAX));
                ui.add_space(8.0);
                render_final_text(ui, config, unlocked);
                ui.add_space(10.0);
                ui.add_sized(
                    [ui.available_width(), 14.0],
                    ProgressBar::new(completion, unlocked),
                );
                ui.add_space(8.0);
                status_chip(ui, unlocked);
            }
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

fn render_final_text(ui: &mut egui::Ui, config: &AppConfig, unlocked: bool) {
    ui.label(
        RichText::new("终极彩蛋")
            .size(13.0)
            .strong()
            .color(if unlocked { ORANGE } else { LOCKED_TEXT }),
    );
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new(config.render_dialogue(FINAL_EGG_NAME))
                .size(23.0)
                .strong()
                .color(if unlocked { BROWN } else { LOCKED_TEXT }),
        )
        .wrap(),
    );
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new(config.render_dialogue(if unlocked {
                FINAL_EGG_DIALOGUE
            } else {
                FINAL_EGG_HINT
            }))
            .size(13.0)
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
        .inner_margin(egui::Margin::symmetric(7.0, 3.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(if unlocked { "已发现" } else { "未发现" })
                    .size(10.5)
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
                RichText::new(if unlocked {
                    "已解锁"
                } else {
                    "尚未解锁"
                })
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
        let desired_size = vec2(ui.available_width(), 14.0);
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
