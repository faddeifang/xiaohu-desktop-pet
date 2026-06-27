use super::super::{BROWN, LOCKED_TEXT, MUTED, ORANGE, ORANGE_LIGHT, ORANGE_LINE};
use super::artwork::{render_artwork, ARTWORK_SIZE};
use crate::easter_egg::{FINAL_EGG_DIALOGUE, FINAL_EGG_HINT, FINAL_EGG_NAME};
use crate::settings::AppConfig;
use eframe::egui::{
    self, pos2, vec2, Color32, Painter, Pos2, Rect, RichText, Sense, Stroke, TextureHandle,
};

const STATUS_WIDTH: f32 = 126.0;
const STATUS_CONTENT_WIDTH: f32 = STATUS_WIDTH - 28.0;

#[allow(clippy::too_many_arguments)]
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
    let stroke = if selected {
        Stroke::new(1.8, ORANGE)
    } else if completed {
        Stroke::new(1.4, ORANGE_LINE)
    } else {
        Stroke::new(1.0, Color32::from_rgb(210, 202, 194))
    };
    let inner = egui::Frame::none()
        .fill(if completed {
            Color32::from_rgb(255, 249, 240)
        } else {
            Color32::from_rgb(246, 243, 238)
        })
        .rounding(22.0)
        .stroke(stroke)
        .inner_margin(egui::Margin::same(22.0))
        .show(ui, |ui| {
            if ui.available_width() >= 620.0 {
                let gap = 18.0;
                let center_width =
                    (ui.available_width() - ARTWORK_SIZE - STATUS_WIDTH - gap * 2.0).max(280.0);
                ui.horizontal_top(|ui| {
                    render_artwork(ui, texture);
                    ui.add_space(gap);
                    ui.allocate_ui_with_layout(
                        vec2(center_width, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            render_center(ui, completed, config, found, total, ratio);
                        },
                    );
                    ui.add_space(gap);
                    render_status(ui, completed);
                });
            } else {
                ui.vertical_centered(|ui| render_artwork(ui, texture));
                ui.add_space(12.0);
                render_center(ui, completed, config, found, total, ratio);
                ui.add_space(12.0);
                ui.vertical_centered(|ui| render_status(ui, completed));
            }
        });
    let response = ui.interact(
        inner.response.rect,
        ui.make_persistent_id("easter-egg-final-strip"),
        Sense::click(),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn render_center(
    ui: &mut egui::Ui,
    done: bool,
    config: &AppConfig,
    found: usize,
    total: usize,
    ratio: f32,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(
                "\u{7ec8}\u{6781}\u{5f69}\u{86cb} \u{b7} \u{5168}\u{6536}\u{96c6}\u{5956}\u{52b1}",
            )
            .size(14.5)
            .strong()
            .color(ORANGE),
        );
        render_sparkle_icon(ui, 18.0, ORANGE_LIGHT);
    });
    ui.add_space(10.0);
    ui.label(
        RichText::new(config.render_dialogue(FINAL_EGG_NAME))
            .size(28.0)
            .strong()
            .color(if done { BROWN } else { LOCKED_TEXT }),
    );
    ui.add_space(10.0);
    let body = config.render_dialogue(if done {
        FINAL_EGG_DIALOGUE
    } else {
        FINAL_EGG_HINT
    });
    ui.add(
        egui::Label::new(RichText::new(body).size(14.5).color(if done {
            MUTED
        } else {
            LOCKED_TEXT
        }))
        .wrap(),
    );
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{found} / {total}"))
                .size(22.0)
                .strong()
                .color(ORANGE),
        );
        ui.label(
            RichText::new(if done {
                "\u{5df2}\u{5168}\u{90e8}\u{6536}\u{96c6}"
            } else {
                "\u{6536}\u{96c6}\u{4e2d}"
            })
            .size(15.0)
            .color(if done { BROWN } else { LOCKED_TEXT }),
        );
        ui.add_sized(
            [ui.available_width(), 16.0],
            egui::ProgressBar::new(ratio.clamp(0.0, 1.0)).fill(if done {
                ORANGE
            } else {
                ORANGE_LIGHT
            }),
        );
    });
}

fn render_status(ui: &mut egui::Ui, done: bool) {
    egui::Frame::none()
        .fill(if done {
            Color32::from_rgb(255, 239, 214)
        } else {
            Color32::from_rgb(239, 236, 231)
        })
        .rounding(18.0)
        .stroke(Stroke::new(
            1.0,
            if done {
                Color32::from_rgb(236, 178, 95)
            } else {
                Color32::from_rgb(207, 198, 188)
            },
        ))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_size(vec2(STATUS_CONTENT_WIDTH, 128.0));
            ui.vertical_centered(|ui| {
                render_status_icon(ui, done);
                ui.label(
                    RichText::new(if done {
                        "\u{5df2}\u{89e3}\u{9501}"
                    } else {
                        "\u{5c1a}\u{672a}\u{89e3}\u{9501}"
                    })
                    .size(18.0)
                    .strong()
                    .color(if done { BROWN } else { LOCKED_TEXT }),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(if done {
                        "\u{5168}\u{6536}\u{96c6}\u{8fbe}\u{6210}"
                    } else {
                        "\u{96c6}\u{9f50}\u{5168}\u{90e8}\u{5f69}\u{86cb}\u{540e}\u{89e3}\u{9501}"
                    })
                    .size(11.5)
                    .color(if done { MUTED } else { LOCKED_TEXT }),
                );
            });
        });
}

fn render_sparkle_icon(ui: &mut egui::Ui, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    paint_sparkle(ui.painter(), rect.center(), size * 0.38, color);
}

fn render_status_icon(ui: &mut egui::Ui, done: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
    let color = if done { ORANGE } else { LOCKED_TEXT };
    let icon_rect = Rect::from_center_size(rect.center(), vec2(30.0, 30.0));
    let painter = ui.painter();

    painter.rect(
        icon_rect,
        2.0,
        Color32::TRANSPARENT,
        Stroke::new(2.0, color),
    );

    if done {
        let left = pos2(icon_rect.left() + 7.0, icon_rect.center().y);
        let middle = pos2(icon_rect.center().x - 1.0, icon_rect.bottom() - 8.0);
        let right = pos2(icon_rect.right() - 6.0, icon_rect.top() + 8.0);
        painter.line_segment([left, middle], Stroke::new(2.4, color));
        painter.line_segment([middle, right], Stroke::new(2.4, color));
    } else {
        painter.line_segment(
            [
                pos2(icon_rect.left() + 8.0, icon_rect.center().y),
                pos2(icon_rect.right() - 8.0, icon_rect.center().y),
            ],
            Stroke::new(2.0, color),
        );
    }
}

fn paint_sparkle(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let main = Stroke::new(1.5, color);
    let minor = Stroke::new(1.0, color);
    let diagonal = radius * 0.45;

    painter.line_segment(
        [
            pos2(center.x, center.y - radius),
            pos2(center.x, center.y + radius),
        ],
        main,
    );
    painter.line_segment(
        [
            pos2(center.x - radius, center.y),
            pos2(center.x + radius, center.y),
        ],
        main,
    );
    painter.line_segment(
        [
            pos2(center.x - diagonal, center.y - diagonal),
            pos2(center.x + diagonal, center.y + diagonal),
        ],
        minor,
    );
    painter.line_segment(
        [
            pos2(center.x + diagonal, center.y - diagonal),
            pos2(center.x - diagonal, center.y + diagonal),
        ],
        minor,
    );
}
