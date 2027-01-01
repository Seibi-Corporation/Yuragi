use egui::{Rect, Ui};

use super::super::super::super::data::models::{
    Animation, Diagram, OwnAnimation, Pose, Recipe, Shape, ShapeKind,
};
use super::super::painters::moving_shape::paint_pose;
use super::animation_fields::MoveChoice;
use crate::core::theme::{YuragiMotion, YuragiSizes, YuragiSwatch};

/// A small figure that does a movement again and again, to choose it by how it
/// looks. With less movement, it is seen halfway.
pub struct MovePicture;

impl MovePicture {
    pub fn recipe(ui: &Ui, place: Rect, recipe: Recipe) {
        let animation = Animation::new(recipe, YuragiMotion::PICTURED);
        Self::paint(ui, place, |time| Pose::of(&animation, time));
    }

    pub fn own(ui: &Ui, place: Rect, own: &OwnAnimation) {
        Self::paint(ui, place, |time| own.pose(time));
    }

    /// The one of a list of movements.
    pub fn choice(ui: &Ui, place: Rect, one: MoveChoice, diagram: &Diagram, kept: &[OwnAnimation]) {
        match one {
            MoveChoice::Recipe(Recipe::Own(id)) => {
                if let Some(own) = diagram.animations().get(&id) {
                    Self::own(ui, place, own);
                }
            }
            MoveChoice::Recipe(recipe) => Self::recipe(ui, place, recipe),
            MoveChoice::Library(index) => {
                if let Some(own) = kept.get(index) {
                    Self::own(ui, place, own);
                }
            }
        }
    }

    fn paint(ui: &Ui, place: Rect, pose: impl Fn(f32) -> Pose) {
        let frame = Rect::from_center_size(place.center(), YuragiSizes::OPTION_FIGURE.into());
        let shape = Shape::sample(ShapeKind::Rounded, frame, YuragiSwatch::Vermilion);
        let painter = ui.painter().with_clip_rect(place.intersect(ui.clip_rect()));
        if YuragiMotion::is_reduced(ui.ctx()) {
            paint_pose(&painter, &shape, frame, 0.5, pose(0.5));
            return;
        }
        let whole = f64::from(YuragiMotion::PICTURED + YuragiMotion::REST);
        let time = ui.input(|input| input.time).rem_euclid(whole);
        let time = (time / f64::from(YuragiMotion::PICTURED)).min(1.0);
        paint_pose(&painter, &shape, frame, 0.5, pose(small(time)));
        ui.ctx().request_repaint();
    }
}

#[expect(clippy::cast_possible_truncation, reason = "between zero and one")]
const fn small(time: f64) -> f32 {
    time as f32
}
