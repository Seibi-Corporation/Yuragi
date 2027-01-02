use egui::scroll_area::ScrollAreaOutput;
use egui::{
    Color32, Margin, Mesh, Rangef, Rect, ScrollArea, Sense, Shape, Ui, UiBuilder, UiStack, Vec2,
    pos2, vec2,
};

use crate::core::theme::{YuragiBorders, YuragiColors, YuragiSizes, YuragiSpacing};

/// A scroll that says where there is more: a soft shadow on each edge with
/// something behind it, that leaves when the end is in view.
pub struct YuragiScroll;

/// The edges of its panel where a scroll arrives: nothing else is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YuragiScrollEdge {
    Both,
    Bottom,
}

impl YuragiScroll {
    pub fn show<R>(
        area: ScrollArea,
        ui: &mut Ui,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> ScrollAreaOutput<R> {
        let output = area.show(ui, content);
        shades(ui, &output, [false; 2]);
        output
    }

    /// The same, over the margins of the panel: what goes on below is cut by the
    /// border itself, and not before. The margin goes inside, after the last one.
    pub fn show_to<R>(
        edge: YuragiScrollEdge,
        area: ScrollArea,
        tall: f32,
        ui: &mut Ui,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> ScrollAreaOutput<R> {
        let margin = panel(ui).map_or(Margin::ZERO, |panel| panel.info.frame.inner_margin);
        let above = if edge == YuragiScrollEdge::Both { f32::from(margin.top) } else { 0.0 };
        let below = f32::from(margin.bottom);
        let start = ui.cursor().min;
        let room = vec2(ui.available_width(), tall + above + below);
        let place = Rect::from_min_size(start - vec2(0.0, above), room);
        let mut inner = ui.new_child(UiBuilder::new().max_rect(place));
        let area = area.max_height(room.y).min_scrolled_height(room.y);
        let output = area.show(&mut inner, |ui| {
            let spacing = std::mem::take(&mut ui.spacing_mut().item_spacing.y);
            ui.add_space(above);
            let inside = ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = spacing;
                content(ui)
            });
            ui.add_space(below);
            inside.inner
        });
        // What it took, that is less when there is little inside.
        let seen = inner.min_rect();
        let taken = Rect::from_min_max(start, pos2(seen.right(), seen.bottom() - below));
        ui.allocate_rect(taken, Sense::hover());
        shades(ui, &output, [above > 0.0, true]);
        output
    }
}

/// The shadows of the four edges. `borders` says if the ones above and below
/// are the border of the panel, that can be round.
fn shades<R>(ui: &Ui, output: &ScrollAreaOutput<R>, borders: [bool; 2]) {
    let (seen, before) = (output.inner_rect, output.state.clamped_offset());
    let after = output.content_size - seen.size() - before;
    let wide = Rect::from_x_y_ranges(reach(ui, seen), seen.y_range());
    let round = panel(ui).map_or(0.0, |panel| f32::from(panel.info.frame.corner_radius.se));
    let round = borders.map(|is_border| if is_border { round } else { 0.0 });
    shade(ui, wide, Vec2::DOWN, after.y, round[1]);
    shade(ui, wide, Vec2::UP, before.y, round[0]);
    shade(ui, seen, Vec2::RIGHT, after.x, 0.0);
    shade(ui, seen, Vec2::LEFT, before.x, 0.0);
}

/// The one with a color where this is.
fn panel(ui: &Ui) -> Option<&UiStack> {
    ui.stack().iter().find(|one| one.info.frame.fill != Color32::TRANSPARENT)
}

/// From one side of its panel to the other, over the margins: a shadow that ends
/// before looks like one more thing of the list.
fn reach(ui: &Ui, seen: Rect) -> Rangef {
    let Some(panel) = panel(ui) else { return seen.x_range() };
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
fn shade(ui: &Ui, seen: Rect, toward: Vec2, hidden: f32, round: f32) {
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
        let inward = deep * (1.0 - part);
        let middle = edge - toward * inward;
        // It follows the round corners of the panel.
        let missing = (round - inward).max(0.0);
        let cut = round - (round * round - missing * missing).max(0.0).sqrt();
        let side = side - vec2(toward.y, toward.x).abs() * cut;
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
