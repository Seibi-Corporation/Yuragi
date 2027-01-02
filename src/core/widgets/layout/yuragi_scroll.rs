use egui::scroll_area::ScrollAreaOutput;
use egui::{Color32, Mesh, Rangef, Rect, ScrollArea, Shape, Ui, Vec2, pos2, vec2};

use crate::core::theme::{YuragiBorders, YuragiColors, YuragiSizes, YuragiSpacing};

/// A scroll that says where there is more: a soft shadow on each edge with
/// something behind it, that leaves when the end is in view.
pub struct YuragiScroll;

impl YuragiScroll {
    pub fn show<R>(
        area: ScrollArea,
        ui: &mut Ui,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> ScrollAreaOutput<R> {
        let output = area.show(ui, content);
        let (seen, before) = (output.inner_rect, output.state.clamped_offset());
        let after = output.content_size - seen.size() - before;
        let wide = Rect::from_x_y_ranges(reach(ui, seen), seen.y_range());
        shade(ui, wide, Vec2::DOWN, after.y);
        shade(ui, wide, Vec2::UP, before.y);
        shade(ui, seen, Vec2::RIGHT, after.x);
        shade(ui, seen, Vec2::LEFT, before.x);
        output
    }
}

/// From one side of its panel to the other, over the margins: a shadow that ends
/// before looks like one more thing of the list.
fn reach(ui: &Ui, seen: Rect) -> Rangef {
    let panel = ui.stack().iter().find(|one| one.info.frame.fill != Color32::TRANSPARENT);
    let Some(panel) = panel else { return seen.x_range() };
    let frame = panel.info.frame;
    let inside = panel.max_rect.x_range();
    let most = YuragiSpacing::GAP_16;
    let [left, right] = [f32::from(frame.inner_margin.left), f32::from(frame.inner_margin.right)];
    let (from, to) = (inside.min - left, inside.max + right);
    // Beside other things, it stays in its place.
    Rangef::new(
        if (0.0..=most + left).contains(&(seen.left() - from)) { from } else { seen.left() },
        if (0.0..=most + right).contains(&(to - seen.right())) { to } else { seen.right() },
    )
}

/// The shadow of the edge that is in a direction, with `hidden` behind it.
fn shade(ui: &Ui, seen: Rect, toward: Vec2, hidden: f32) {
    // Less than a point is only how it was rounded.
    if hidden < 1.0 || !seen.is_positive() {
        return;
    }
    let across = (seen.size() * toward).length();
    let deep = YuragiSizes::SCROLL_SHADE.min(across * YuragiSizes::SCROLL_SHADE_PART);
    let deep = deep.min(free(ui, seen, toward));
    // It comes little by little, and never in one jump.
    let strength = (hidden / YuragiSpacing::GAP_24).min(1.0);
    let color = YuragiColors::of(ui.ctx()).shade;
    let edge = seen.center() + seen.size() * toward / 2.0;
    let side = (seen.size() * vec2(toward.y, toward.x).abs()) / 2.0;
    let mut mesh = Mesh::default();
    for row in 0..=YuragiSizes::SCROLL_SHADE_ROWS {
        let part = f32::from(row) / f32::from(YuragiSizes::SCROLL_SHADE_ROWS);
        let middle = edge - toward * deep * (1.0 - part);
        // Slow at first, so it has no line where it begins.
        let color = color.gamma_multiply(strength * part * part);
        let first = u32::from(row) * 2;
        mesh.colored_vertex(pos2(middle.x - side.x, middle.y - side.y), color);
        mesh.colored_vertex(pos2(middle.x + side.x, middle.y + side.y), color);
        if row > 0 {
            mesh.add_triangle(first - 2, first - 1, first);
            mesh.add_triangle(first - 1, first, first + 1);
        }
    }
    ui.painter().with_clip_rect(seen.intersect(ui.clip_rect())).add(Shape::mesh(mesh));
}

/// The room between the edge and what the keyboard is on: the ring is never
/// under the shadow.
fn free(ui: &Ui, seen: Rect, toward: Vec2) -> f32 {
    let focused = ui.ctx().memory(egui::Memory::focused);
    let one = focused.and_then(|id| ui.ctx().read_response(id));
    let Some(one) = one.filter(|one| one.layer_id == ui.layer_id()) else { return f32::INFINITY };
    let ring = one.rect.expand(YuragiBorders::FOCUS_OUTSET + YuragiBorders::FOCUS_RING);
    if !seen.intersects(ring) {
        return f32::INFINITY;
    }
    let edge = (seen.center() + seen.size() * toward / 2.0).to_vec2();
    let end = (ring.center() + ring.size() * toward / 2.0).to_vec2();
    (edge - end).dot(toward).max(0.0)
}
