use egui::{Pos2, Rect, emath::Rot2};

use super::super::super::models::{
    Animation, BlockKind, Contour, Diagram, Drawing, Effect, Event, Knot, Noise, ObjectId,
    ReadyNoise, Recipe, ShapeKind, Skin, Slot, Texture,
};
use crate::core::theme::YuragiSwatch;

/// Short ways to make the parts of an example.
pub(super) fn block(
    diagram: &mut Diagram,
    frame: Rect,
    skin: Skin,
    swatch: YuragiSwatch,
) -> ObjectId {
    let id = diagram.add(ShapeKind::Rectangle, frame, swatch);
    if let Some(shape) = diagram.shape_mut(id) {
        shape.texture = Some(Texture::new(skin));
    }
    id
}

/// A bar that turned around a point: where it goes, and its drawing.
pub(super) fn turned_bar(bar: Rect, around: Pos2, angle: f32) -> (Rect, Drawing) {
    let corners = [bar.left_top(), bar.right_top(), bar.right_bottom(), bar.left_bottom()];
    let corners = corners.map(|one| around + Rot2::from_angle(angle) * (one - around));
    let frame = Rect::from_points(&corners);
    let knots = corners.map(|one| Knot::corner(((one - frame.min) / frame.size()).to_pos2()));
    let contour = Contour { knots: knots.to_vec(), is_closed: true };
    (frame, Drawing::new(vec![contour], None))
}

pub(super) fn bar(
    diagram: &mut Diagram,
    (frame, drawing): (Rect, Drawing),
    skin: Skin,
    swatch: YuragiSwatch,
) -> ObjectId {
    let id = diagram.add(ShapeKind::Drawing, frame, swatch);
    if let Some(shape) = diagram.shape_mut(id) {
        shape.drawing = Some(drawing);
        shape.texture = Some(Texture::new(skin));
    }
    id
}

/// What happens after an event, one thing after another.
pub(super) fn when(diagram: &mut Diagram, source: ObjectId, event: Event, blocks: Vec<BlockKind>) {
    let script = diagram.add_script(source, event);
    for (index, kind) in blocks.into_iter().enumerate() {
        diagram.add_block(Slot { script, within: None, index }, kind);
    }
}

pub(super) const fn sound(target: ObjectId, noise: ReadyNoise) -> BlockKind {
    let effect = Effect::Sound { noise: Noise::Ready(noise), volume: Noise::VOLUME };
    BlockKind::Do { target, effect }
}

pub(super) const fn moves(target: ObjectId, recipe: Recipe, seconds: f32) -> BlockKind {
    BlockKind::Do { target, effect: Effect::Animate(Animation::new(recipe, seconds)) }
}
