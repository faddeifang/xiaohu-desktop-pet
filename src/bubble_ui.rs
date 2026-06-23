use eframe::egui::{self, Color32, Mesh, Shape, Stroke};
use eframe::epaint::{EllipseShape, PathShape};

pub const CARD_WIDTH: f32 = 180.0;
pub const CARD_HEIGHT: f32 = 90.0;
pub const BODY_HEIGHT: f32 = 66.0;
pub const BODY_RADIUS: f32 = 14.0;
pub const BODY_BOTTOM_INSET: f32 = CARD_HEIGHT - BODY_HEIGHT;
pub const SIMPLE_TAIL_INSET: f32 = 20.0;
pub const SIMPLE_TAIL_CENTER_FROM_RIGHT: f32 = 34.0;
pub const SIMPLE_PAINT_GUARD_X: f32 = 3.0;
pub const SIMPLE_PAINT_GUARD_TOP: f32 = 3.0;
pub const SIMPLE_PAINT_GUARD_BOTTOM: f32 = 6.0;

#[derive(Clone, Copy, Debug)]
pub struct BubbleTail {
    pub center_x: f32,
    pub width: f32,
    pub height: f32,
    pub roundness: f32,
}

impl BubbleTail {
    pub fn bottom_right(body: egui::Rect) -> Self {
        Self {
            center_x: body.right() - 42.0,
            width: 23.0,
            height: 22.0,
            roundness: 5.0,
        }
    }
}

fn body_rect_with_tail_inset(rect: egui::Rect, tail_inset: f32) -> egui::Rect {
    let body_bottom = (rect.bottom() - tail_inset).max(rect.top());
    egui::Rect::from_min_max(rect.min, egui::pos2(rect.right(), body_bottom))
}

pub fn bubble_body_rect(rect: egui::Rect) -> egui::Rect {
    body_rect_with_tail_inset(rect, BODY_BOTTOM_INSET)
}

pub fn simple_bubble_visual_rect(outer_rect: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_max(
        outer_rect.min + egui::vec2(SIMPLE_PAINT_GUARD_X, SIMPLE_PAINT_GUARD_TOP),
        outer_rect.max - egui::vec2(SIMPLE_PAINT_GUARD_X, SIMPLE_PAINT_GUARD_BOTTOM),
    )
}

pub fn simple_bubble_body_rect(outer_rect: egui::Rect) -> egui::Rect {
    body_rect_with_tail_inset(simple_bubble_visual_rect(outer_rect), SIMPLE_TAIL_INSET)
}

pub fn paint_bubble_chrome(ui: &egui::Ui, rect: egui::Rect, alpha: u8, show_paw_decoration: bool) {
    let body = bubble_body_rect(rect);
    let outline = build_bubble_outline(body, BODY_RADIUS, BubbleTail::bottom_right(body));

    for (offset, opacity) in [(egui::vec2(0.0, 6.0), 10), (egui::vec2(0.0, 3.0), 14)] {
        paint_outline_fill(
            ui,
            &outline
                .iter()
                .map(|point| *point + offset)
                .collect::<Vec<_>>(),
            Color32::from_rgba_unmultiplied(150, 80, 20, alpha / opacity),
        );
    }

    paint_outline_fill(
        ui,
        &outline,
        with_alpha(Color32::from_rgb(255, 248, 236), alpha),
    );
    ui.painter().add(Shape::Path(PathShape {
        points: outline,
        closed: true,
        fill: Color32::TRANSPARENT,
        stroke: Stroke::new(1.0, with_alpha(Color32::from_rgb(242, 154, 46), alpha)).into(),
    }));

    paint_inner_stitch(
        ui,
        body.shrink(7.0),
        with_alpha(Color32::from_rgb(234, 169, 86), alpha / 2),
    );
    if show_paw_decoration {
        let paw_scale = (body.width() / CARD_WIDTH).clamp(1.0, 1.2);
        paint_paw(
            ui,
            egui::pos2(
                body.left() + 17.0 * paw_scale,
                body.bottom() - 14.0 * paw_scale,
            ),
            16.0 * paw_scale,
            with_alpha(Color32::from_rgb(224, 132, 42), alpha / 3),
            with_alpha(Color32::from_rgb(183, 91, 24), alpha / 2),
        );
    }
}

pub fn paint_festival_bubble_chrome(
    ui: &egui::Ui,
    rect: egui::Rect,
    alpha: u8,
    show_paw_decoration: bool,
) {
    let body = bubble_body_rect(rect);
    let outline = build_bubble_outline(body, BODY_RADIUS, BubbleTail::bottom_right(body));
    for (offset, divisor) in [(egui::vec2(0.0, 7.0), 9), (egui::vec2(0.0, 3.5), 14)] {
        paint_outline_fill(
            ui,
            &outline
                .iter()
                .map(|point| *point + offset)
                .collect::<Vec<_>>(),
            Color32::from_rgba_unmultiplied(173, 91, 38, alpha / divisor),
        );
    }
    paint_outline_fill(
        ui,
        &outline,
        with_alpha(Color32::from_rgb(255, 244, 229), alpha),
    );
    ui.painter().add(Shape::Path(PathShape {
        points: outline,
        closed: true,
        fill: Color32::TRANSPARENT,
        stroke: Stroke::new(1.35, with_alpha(Color32::from_rgb(232, 153, 48), alpha)).into(),
    }));
    paint_inner_stitch(
        ui,
        body.shrink(7.0),
        with_alpha(Color32::from_rgb(238, 173, 92), alpha / 2),
    );
    paint_sparkle(
        ui,
        body.left_top() + egui::vec2(18.0, 16.0),
        5.5,
        with_alpha(
            Color32::from_rgb(242, 166, 47),
            ((u16::from(alpha) * 3) / 4) as u8,
        ),
    );
    paint_sparkle(
        ui,
        body.right_top() + egui::vec2(-35.0, 20.0),
        3.8,
        with_alpha(
            Color32::from_rgb(235, 127, 105),
            ((u16::from(alpha) * 2) / 3) as u8,
        ),
    );
    if show_paw_decoration {
        let paw_scale = (body.width() / CARD_WIDTH).clamp(1.0, 1.2);
        paint_paw(
            ui,
            egui::pos2(
                body.left() + 18.0 * paw_scale,
                body.bottom() - 14.0 * paw_scale,
            ),
            16.0 * paw_scale,
            with_alpha(Color32::from_rgb(235, 153, 76), alpha / 3),
            with_alpha(Color32::from_rgb(188, 91, 44), alpha / 2),
        );
    }
}

fn paint_sparkle(ui: &egui::Ui, center: egui::Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.15, color);
    ui.painter().line_segment(
        [
            center - egui::vec2(size, 0.0),
            center + egui::vec2(size, 0.0),
        ],
        stroke,
    );
    ui.painter().line_segment(
        [
            center - egui::vec2(0.0, size),
            center + egui::vec2(0.0, size),
        ],
        stroke,
    );
    let diagonal = size * 0.55;
    ui.painter().line_segment(
        [
            center - egui::vec2(diagonal, diagonal),
            center + egui::vec2(diagonal, diagonal),
        ],
        Stroke::new(0.8, color),
    );
    ui.painter().line_segment(
        [
            center + egui::vec2(diagonal, -diagonal),
            center + egui::vec2(-diagonal, diagonal),
        ],
        Stroke::new(0.8, color),
    );
}

pub fn paint_simple_bubble_chrome(ui: &egui::Ui, outer_rect: egui::Rect, alpha: u8) {
    let visual_rect = simple_bubble_visual_rect(outer_rect);
    let body = body_rect_with_tail_inset(visual_rect, SIMPLE_TAIL_INSET);
    let outline = build_bubble_outline(
        body,
        15.0,
        BubbleTail {
            center_x: body.right() - SIMPLE_TAIL_CENTER_FROM_RIGHT,
            width: 21.0,
            height: 18.0,
            roundness: 5.0,
        },
    );

    for (offset, divisor) in [(egui::vec2(0.0, 4.0), 12), (egui::vec2(0.0, 2.0), 18)] {
        paint_outline_fill(
            ui,
            &outline
                .iter()
                .map(|point| *point + offset)
                .collect::<Vec<_>>(),
            Color32::from_rgba_unmultiplied(137, 73, 23, alpha / divisor),
        );
    }

    paint_outline_fill(
        ui,
        &outline,
        with_alpha(Color32::from_rgb(255, 251, 244), alpha),
    );
    ui.painter().add(Shape::Path(PathShape {
        points: outline,
        closed: true,
        fill: Color32::TRANSPARENT,
        stroke: Stroke::new(1.2, with_alpha(Color32::from_rgb(242, 154, 46), alpha)).into(),
    }));
}

fn paint_outline_fill(ui: &egui::Ui, points: &[egui::Pos2], color: Color32) {
    let mut mesh = Mesh::default();
    for point in points {
        mesh.colored_vertex(*point, color);
    }
    for [a, b, c] in triangulate_polygon(points) {
        mesh.add_triangle(a as u32, b as u32, c as u32);
    }
    ui.painter().add(Shape::mesh(mesh));
}

fn triangulate_polygon(points: &[egui::Pos2]) -> Vec<[usize; 3]> {
    let mut remaining: Vec<usize> = (0..points.len()).collect();
    loop {
        let removable = (0..remaining.len()).find(|position| {
            let previous = remaining[(*position + remaining.len() - 1) % remaining.len()];
            let current = remaining[*position];
            let next = remaining[(*position + 1) % remaining.len()];
            cross(points[previous], points[current], points[next]).abs() <= 0.0001
        });
        if let Some(position) = removable {
            remaining.remove(position);
        } else {
            break;
        }
    }
    let clockwise = signed_area(points) < 0.0;
    let mut triangles = Vec::with_capacity(points.len().saturating_sub(2));
    let mut attempts = 0;

    while remaining.len() > 3 && attempts < points.len() * points.len() {
        attempts += 1;
        let mut clipped = false;
        for position in 0..remaining.len() {
            let previous = remaining[(position + remaining.len() - 1) % remaining.len()];
            let current = remaining[position];
            let next = remaining[(position + 1) % remaining.len()];
            let a = points[previous];
            let b = points[current];
            let c = points[next];
            let turn = cross(a, b, c);
            if (clockwise && turn >= -0.0001) || (!clockwise && turn <= 0.0001) {
                continue;
            }
            if remaining.iter().copied().any(|candidate| {
                candidate != previous
                    && candidate != current
                    && candidate != next
                    && point_in_triangle(points[candidate], a, b, c)
            }) {
                continue;
            }
            triangles.push([previous, current, next]);
            remaining.remove(position);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if remaining.len() == 3 {
        triangles.push([remaining[0], remaining[1], remaining[2]]);
    }
    triangles
}

fn signed_area(points: &[egui::Pos2]) -> f32 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .take(points.len())
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum::<f32>()
        * 0.5
}

fn cross(a: egui::Pos2, b: egui::Pos2, c: egui::Pos2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn point_in_triangle(point: egui::Pos2, a: egui::Pos2, b: egui::Pos2, c: egui::Pos2) -> bool {
    let first = cross(a, b, point);
    let second = cross(b, c, point);
    let third = cross(c, a, point);
    let has_negative = first < -0.0001 || second < -0.0001 || third < -0.0001;
    let has_positive = first > 0.0001 || second > 0.0001 || third > 0.0001;
    !(has_negative && has_positive)
}

pub fn build_bubble_outline(body: egui::Rect, radius: f32, tail: BubbleTail) -> Vec<egui::Pos2> {
    let radius = radius.min(body.width() * 0.5).min(body.height() * 0.5);
    let tail_half = tail.width * 0.5;
    let tail_left = egui::pos2(tail.center_x - tail_half, body.bottom());
    let tail_right = egui::pos2(tail.center_x + tail_half, body.bottom());
    let tail_tip = egui::pos2(tail.center_x, body.bottom() + tail.height);
    let mut points = Vec::with_capacity(72);

    points.push(egui::pos2(body.left() + radius, body.top()));
    points.push(egui::pos2(body.right() - radius, body.top()));
    add_arc_points(
        &mut points,
        egui::pos2(body.right() - radius, body.top() + radius),
        radius,
        -90.0,
        0.0,
        8,
    );
    points.push(egui::pos2(body.right(), body.bottom() - radius));
    add_arc_points(
        &mut points,
        egui::pos2(body.right() - radius, body.bottom() - radius),
        radius,
        0.0,
        90.0,
        8,
    );
    points.push(tail_right);
    add_cubic_points(
        &mut points,
        tail_right,
        tail_right + egui::vec2(-tail.roundness, 4.0),
        tail_tip + egui::vec2(5.0, -5.0),
        tail_tip,
        10,
    );
    add_cubic_points(
        &mut points,
        tail_tip,
        tail_tip + egui::vec2(-5.0, -5.0),
        tail_left + egui::vec2(tail.roundness, 4.0),
        tail_left,
        10,
    );
    points.push(egui::pos2(body.left() + radius, body.bottom()));
    add_arc_points(
        &mut points,
        egui::pos2(body.left() + radius, body.bottom() - radius),
        radius,
        90.0,
        180.0,
        8,
    );
    points.push(egui::pos2(body.left(), body.top() + radius));
    add_arc_points(
        &mut points,
        egui::pos2(body.left() + radius, body.top() + radius),
        radius,
        180.0,
        270.0,
        8,
    );
    points
}

fn add_arc_points(
    points: &mut Vec<egui::Pos2>,
    center: egui::Pos2,
    radius: f32,
    start_degrees: f32,
    end_degrees: f32,
    segments: usize,
) {
    for step in 1..=segments {
        let progress = step as f32 / segments as f32;
        let angle = (start_degrees + (end_degrees - start_degrees) * progress).to_radians();
        points.push(center + egui::vec2(angle.cos() * radius, angle.sin() * radius));
    }
}

fn add_cubic_points(
    points: &mut Vec<egui::Pos2>,
    start: egui::Pos2,
    control_a: egui::Pos2,
    control_b: egui::Pos2,
    end: egui::Pos2,
    segments: usize,
) {
    for step in 1..=segments {
        let progress = step as f32 / segments as f32;
        let inverse = 1.0 - progress;
        points.push(egui::pos2(
            inverse.powi(3) * start.x
                + 3.0 * inverse.powi(2) * progress * control_a.x
                + 3.0 * inverse * progress.powi(2) * control_b.x
                + progress.powi(3) * end.x,
            inverse.powi(3) * start.y
                + 3.0 * inverse.powi(2) * progress * control_a.y
                + 3.0 * inverse * progress.powi(2) * control_b.y
                + progress.powi(3) * end.y,
        ));
    }
}

fn paint_inner_stitch(ui: &egui::Ui, rect: egui::Rect, color: Color32) {
    let radius = 10.0;
    let mut path = Vec::with_capacity(48);
    path.push(egui::pos2(rect.left() + radius, rect.top()));
    path.push(egui::pos2(rect.right() - radius, rect.top()));
    add_arc_points(
        &mut path,
        egui::pos2(rect.right() - radius, rect.top() + radius),
        radius,
        -90.0,
        0.0,
        6,
    );
    path.push(egui::pos2(rect.right(), rect.bottom() - radius));
    add_arc_points(
        &mut path,
        egui::pos2(rect.right() - radius, rect.bottom() - radius),
        radius,
        0.0,
        90.0,
        6,
    );
    path.push(egui::pos2(rect.left() + radius, rect.bottom()));
    add_arc_points(
        &mut path,
        egui::pos2(rect.left() + radius, rect.bottom() - radius),
        radius,
        90.0,
        180.0,
        6,
    );
    path.push(egui::pos2(rect.left(), rect.top() + radius));
    add_arc_points(
        &mut path,
        egui::pos2(rect.left() + radius, rect.top() + radius),
        radius,
        180.0,
        270.0,
        6,
    );
    paint_dashed_path(ui, &path, true, 4.0, 4.0, Stroke::new(0.75, color));
}

fn paint_dashed_path(
    ui: &egui::Ui,
    points: &[egui::Pos2],
    closed: bool,
    dash: f32,
    gap: f32,
    stroke: Stroke,
) {
    let segment_count = if closed {
        points.len()
    } else {
        points.len().saturating_sub(1)
    };
    let period = dash + gap;
    let mut distance = 0.0;
    for index in 0..segment_count {
        let start = points[index];
        let end = points[(index + 1) % points.len()];
        let vector = end - start;
        let length = vector.length();
        if length <= f32::EPSILON {
            continue;
        }
        let direction = vector / length;
        let mut cursor = 0.0;
        while cursor < length {
            let phase = (distance + cursor) % period;
            let step = (period - phase).min(length - cursor);
            if phase < dash {
                let visible = (dash - phase).min(step);
                ui.painter().line_segment(
                    [
                        start + direction * cursor,
                        start + direction * (cursor + visible),
                    ],
                    stroke,
                );
            }
            cursor += step.max(0.01);
        }
        distance += length;
    }
}

fn paint_paw(ui: &egui::Ui, center: egui::Pos2, size: f32, fill: Color32, outline: Color32) {
    let pad_center = center + egui::vec2(0.0, 3.5);
    let pad_radius = egui::vec2(size * 0.36, size * 0.29);
    ui.painter().add(Shape::Ellipse(EllipseShape {
        center: pad_center,
        radius: pad_radius,
        fill,
        stroke: Stroke::new(0.8, outline),
    }));
    for offset in [
        egui::vec2(-6.2, -5.0),
        egui::vec2(-2.2, -8.0),
        egui::vec2(2.4, -8.0),
        egui::vec2(6.3, -4.8),
    ] {
        let toe_center = center + offset;
        let toe_radius = size * 0.14;
        ui.painter().circle_filled(toe_center, toe_radius, fill);
        ui.painter()
            .circle_stroke(toe_center, toe_radius, Stroke::new(0.7, outline));
    }
}

fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_enters_tail_instead_of_crossing_its_base() {
        let body = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(CARD_WIDTH, BODY_HEIGHT));
        let tail = BubbleTail::bottom_right(body);
        let outline = build_bubble_outline(body, BODY_RADIUS, tail);
        let base_crossings = outline
            .windows(2)
            .filter(|pair| {
                pair[0].y == body.bottom()
                    && pair[1].y == body.bottom()
                    && pair[0].x > tail.center_x - tail.width * 0.5
                    && pair[1].x < tail.center_x + tail.width * 0.5
            })
            .count();
        assert_eq!(base_crossings, 0);
        assert!(outline.iter().any(|point| point.y > body.bottom()));
        let triangles = triangulate_polygon(&outline);
        let triangle_area = triangles
            .iter()
            .map(|[a, b, c]| cross(outline[*a], outline[*b], outline[*c]).abs() * 0.5)
            .sum::<f32>();
        assert!((triangle_area - signed_area(&outline).abs()).abs() < 0.5);
    }

    #[test]
    fn body_rect_uses_fixed_tail_inset_for_larger_cards() {
        let card = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(270.0, 150.0));
        let body = bubble_body_rect(card);
        assert_eq!(body.top(), card.top());
        assert_eq!(body.bottom(), card.bottom() - BODY_BOTTOM_INSET);
        assert_eq!(body.height(), 126.0);
    }

    #[test]
    fn simple_body_rect_excludes_its_tail_space() {
        let outer = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(186.0, 97.0));
        let visual = simple_bubble_visual_rect(outer);
        let body = simple_bubble_body_rect(outer);
        assert_eq!(body.top(), visual.top());
        assert_eq!(body.bottom(), visual.bottom() - SIMPLE_TAIL_INSET);
        assert!(outer.contains_rect(visual));
        assert!(body.height() > 0.0);
    }

    #[test]
    fn simple_outline_enters_tail_without_crossing_the_base() {
        let outer = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(186.0, 97.0));
        let visual = simple_bubble_visual_rect(outer);
        let body = simple_bubble_body_rect(outer);
        let tail = BubbleTail {
            center_x: body.right() - SIMPLE_TAIL_CENTER_FROM_RIGHT,
            width: 21.0,
            height: 18.0,
            roundness: 5.0,
        };
        let outline = build_bubble_outline(body, 15.0, tail);
        assert!(outline.iter().any(|point| point.y > body.bottom()));
        assert!(outline.iter().all(|point| point.y <= visual.bottom()));
        assert!(outline
            .iter()
            .all(|point| outer.expand(-1.0).contains(*point)));
        let shadow_bottom = outline
            .iter()
            .map(|point| point.y + 4.0)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(shadow_bottom < outer.bottom());
    }
}
