use egui::{Rect, pos2, vec2};

use super::super::super::models::{
    BlockKind, Diagram, Drawing, Effect, Event, ReadyNoise, Recipe, Skin, TrickKind,
};
use super::making::{bar, block, moves, sound, turned_bar, when};
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiSwatch;

/// How far it leans to each side.
const LEAN: f32 = 0.62;

/// A lever of wood over a block of stone. It goes to the other side with a
/// sound, a little farther each time. It lets sparks out while it is dragged,
/// and jumps when it is let go.
pub(super) fn draw() -> Diagram {
    let mut diagram = Diagram::default();
    let around = pos2(72.0, 104.0);
    let stick = Rect::from_center_size(pos2(72.0, 58.0), vec2(20.0, 92.0));
    let knob = Rect::from_center_size(pos2(72.0, 8.0), vec2(30.0, 26.0));
    let parts = |angle: f32| -> [(Rect, Drawing); 2] {
        [stick, knob].map(|part| turned_bar(part, around, angle))
    };
    let [one, two] = parts(-LEAN);
    let stick = bar(&mut diagram, one, Skin::Wood, YuragiSwatch::Ink);
    let knob = bar(&mut diagram, two, Skin::Gold, YuragiSwatch::Ink);
    let collar = Rect::from_min_size(pos2(44.0, 92.0), vec2(56.0, 24.0));
    let collar = block(&mut diagram, collar, Skin::Metal, YuragiSwatch::Ink);
    let base = Rect::from_min_size(pos2(8.0, 112.0), vec2(128.0, 40.0));
    let base = block(&mut diagram, base, Skin::Cobble, YuragiSwatch::Ink);
    let all = [stick, knob, collar, base];
    diagram.group(&all);

    // The other side is another state of it.
    diagram.add_state(&all, "");
    for (id, (frame, drawing)) in [stick, knob].into_iter().zip(parts(LEAN)) {
        if let Some(shape) = diagram.shape_mut(id) {
            (shape.frame, shape.drawing) = (frame, Some(drawing));
        }
    }
    diagram.show_state(&all, 0);

    let curve = YuragiCurve::OVERSHOOT;
    let next =
        |seconds| BlockKind::Do { target: stick, effect: Effect::NextState { seconds, curve } };
    // Any of its parts can be taken.
    for part in all {
        when(&mut diagram, part, Event::Pressed, vec![sound(part, ReadyNoise::Clack), next(0.28)]);
        let sparks = moves(base, Recipe::Trick(TrickKind::Sparks), 0.6);
        when(&mut diagram, part, Event::Dragged, vec![sound(part, ReadyNoise::Zap), sparks]);
        let mut jump = vec![sound(part, ReadyNoise::Drop)];
        jump.push(moves(base, Recipe::Trick(TrickKind::Dust), 0.6));
        when(&mut diagram, part, Event::Dropped, jump);
    }
    diagram
}
