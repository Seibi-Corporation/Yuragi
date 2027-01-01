use egui::{Rect, Sense, Stroke, StrokeKind, Ui, Vec2, vec2};

use super::super::super::super::data::models::{Pose, Shape, ShapeKind};
use super::super::super::state::AnimationEditing;
use super::super::painters::moving_shape::paint_pose;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiSwatch,
};

/// A shape that plays the animation again and again while it is edited. With
/// less movement, all its steps are seen at once.
pub struct AnimationPreview;

impl AnimationPreview {
    /// Gives back the moment that is seen, from 0 to 1.
    pub fn show(ui: &mut Ui, editing: &AnimationEditing) -> f32 {
        let colors = YuragiColors::of(ui.ctx());
        let size = vec2(ui.available_width(), YuragiSizes::ANIMATION_PREVIEW);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        let border = Stroke::new(YuragiBorders::THIN, colors.border);
        ui.painter().rect(
            area,
            YuragiRadius::CONTROL,
            colors.background,
            border,
            StrokeKind::Inside,
        );
        let painter = ui.painter().with_clip_rect(area.shrink(YuragiBorders::THIN));
        // Small enough to see where it goes.
        let animation = &editing.animation;
        // Along the way too: a formula can go farther than the steps.
        const LOOKS: u8 = 60;
        let looks = (0..=LOOKS).map(|look| f32::from(look) / f32::from(LOOKS));
        let far = looks.map(|moment| {
            let pose = animation.pose(moment);
            pose.offset.abs() + pose.scale / 2.0
        });
        let far = far.fold(Vec2::splat(1.0), Vec2::max);
        let side = (size / 2.0 / far).min_elem().max(YuragiSizes::ICON) - YuragiBorders::THICK;
        let frame = Rect::from_center_size(area.center(), Vec2::splat(side));
        let shape = Shape::sample(ShapeKind::Rounded, frame, YuragiSwatch::Vermilion);
        if YuragiMotion::is_reduced(ui.ctx()) {
            let quarters = (0..4_u8).map(|quarter| f32::from(quarter) / f32::from(4_u8));
            let steps = animation.steps.iter().map(|step| step.at);
            for moment in steps.chain(quarters.filter(|_| !animation.formulas.is_empty())) {
                let pose = animation.pose(moment);
                let opacity = pose.opacity.max(YuragiMotion::FLASH) / 2.0;
                paint_pose(&painter, &shape, frame, 1.0, Pose { opacity, ..pose });
            }
            let chosen = editing.step();
            if let Some(step) = chosen {
                paint_pose(&painter, &shape, frame, 1.0, step.pose);
            }
            return chosen.map_or(0.0, |step| step.at);
        }
        let whole = f64::from(editing.seconds + YuragiMotion::REST);
        let time = ui.input(|input| input.time).rem_euclid(whole) / f64::from(editing.seconds);
        let now = small(time).min(1.0);
        paint_pose(&painter, &shape, frame, 1.0, animation.pose(now));
        ui.ctx().request_repaint();
        now
    }
}

#[expect(clippy::cast_possible_truncation, reason = "a small number of seconds")]
const fn small(time: f64) -> f32 {
    time as f32
}
