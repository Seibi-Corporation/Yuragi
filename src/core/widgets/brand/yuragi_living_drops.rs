use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, Ui, pos2};

use crate::core::theme::{YuragiDrops, YuragiMotion, YuragiTheme};

/// How many slices make the bridge between two circles.
const SLICES: u8 = 24;

/// Drops of the colors of the brand that float, meet and part. They are only
/// decoration: nothing is said with them, and they stay still when the person
/// asked for less movement.
pub struct YuragiLivingDrops;

impl YuragiLivingDrops {
    pub fn paint(ui: &Ui, area: Rect) {
        let is_still = YuragiMotion::is_reduced(ui.ctx());
        let (time, pointer) = ui.input(|input| (input.time, input.pointer.hover_pos()));
        let turn = if is_still { 0.0 } else { YuragiDrops::turn(time) };
        let side = area.size().min_elem();
        for drop in YuragiDrops::of(YuragiTheme::current(ui.ctx())) {
            let pointer = pointer.filter(|_| !is_still);
            let circles = drop
                .circles(area, turn)
                .map(|(center, radius)| (push(center, pointer, side), radius));
            bridge(ui.painter(), circles, drop.color);
            for (center, radius) in circles {
                ui.painter().circle_filled(center, radius, drop.color);
            }
        }
        if !is_still {
            ui.ctx().request_repaint();
        }
    }
}

/// The pointer moves the drops aside, more the closer it is.
fn push(center: Pos2, pointer: Option<Pos2>, side: f32) -> Pos2 {
    let Some(pointer) = pointer else { return center };
    let away = center - pointer;
    let near = 1.0 - (away.length() / (YuragiDrops::PUSH_REACH * side)).min(1.0);
    center + away.normalized() * near * near * YuragiDrops::PUSH * side
}

/// The water between two circles that are close. Each side is an arc that
/// touches both circles without a crease, and the bridge breaks when the two
/// arcs meet in the middle.
fn bridge(painter: &Painter, circles: [(Pos2, f32); 2], color: Color32) {
    let [(a, large), (b, small)] = circles;
    let distance = a.distance(b);
    // How much the small one shows: the arc grows from nothing as it comes out.
    let shown = (distance - (large - small)) / small;
    let arc = YuragiDrops::JOIN * small * shown.clamp(0.0, 1.0);
    if arc < 1.0 {
        return;
    }
    // The center of the arc, along the line between the circles and off it.
    let (from_a, from_b) = (large + arc, small + arc);
    let along = (distance.powi(2) + from_a.powi(2) - from_b.powi(2)) / (2.0 * distance);
    let off = (from_a.powi(2) - along.powi(2)).max(0.0).sqrt();
    if off <= arc {
        return;
    }
    let first = (-off).atan2(-along);
    let last = (-off).atan2(distance - along);
    let way = (b - a).normalized();
    let side = |sign: f32| -> Vec<Pos2> {
        (0..=SLICES)
            .map(|slice| {
                let angle = egui::lerp(first..=last, f32::from(slice) / f32::from(SLICES));
                let half = off + angle.sin() * arc;
                a + way * (along + angle.cos() * arc) + way.rot90() * half * sign
            })
            .collect()
    };
    let (top, bottom) = (side(1.0), side(-1.0));
    painter.add(strip(&top, &bottom, color));
    // The mesh has hard edges: a thin line of the same color softens them.
    for edge in [top, bottom] {
        painter.add(Shape::line(edge, Stroke::new(1.0, color)));
    }
}

fn strip(top: &[Pos2], bottom: &[Pos2], color: Color32) -> Mesh {
    let mut mesh = Mesh::default();
    for (top, bottom) in top.iter().zip(bottom) {
        mesh.colored_vertex(pos2(top.x, top.y), color);
        mesh.colored_vertex(*bottom, color);
    }
    for slice in 0..u32::from(SLICES) {
        let first = slice * 2;
        mesh.add_triangle(first, first + 1, first + 2);
        mesh.add_triangle(first + 1, first + 2, first + 3);
    }
    mesh
}
