//! Stories of computing joined to what a person uses.

use egui::{Pos2, Rect, pos2, vec2};

use super::super::super::models::{Diagram, ObjectId, ShapeKind, Story, StoryKind};
use crate::core::theme::YuragiSwatch;

fn story(diagram: &mut Diagram, kind: StoryKind, corner: Pos2, pace: f32) -> ObjectId {
    let frame = Rect::from_min_size(corner, ShapeKind::Story.size());
    let id = diagram.add(ShapeKind::Story, frame, YuragiSwatch::default());
    if let Some(shape) = diagram.shape_mut(id) {
        let values = vec![7, 3, 9, 1, 6, 4, 8, 2];
        shape.story = Some(Story { values, pace, ..Story::new(kind) });
    }
    id
}

fn part(diagram: &mut Diagram, kind: ShapeKind, corner: Pos2, words: &str) -> ObjectId {
    let frame = Rect::from_min_size(corner, kind.size());
    let id = diagram.add(kind, frame, YuragiSwatch::default());
    if let Some(shape) = diagram.shape_mut(id) {
        words.clone_into(&mut shape.text);
    }
    id
}

/// One switch starts two ways to sort, to see which one ends first.
pub fn race(words: &str) -> Diagram {
    let mut diagram = Diagram::default();
    let switch = part(&mut diagram, ShapeKind::Switch, pos2(0.0, 332.0), words);
    let corners = [pos2(200.0, 0.0), pos2(200.0, 372.0)];
    for (kind, corner) in [StoryKind::Bubble, StoryKind::Quick].into_iter().zip(corners) {
        let one = story(&mut diagram, kind, corner, 4.0);
        diagram.connect(switch, one);
    }
    diagram
}

/// A slider goes through the story, forward and back.
pub fn slider(words: &str) -> Diagram {
    let mut diagram = Diagram::default();
    let tree = story(&mut diagram, StoryKind::Heap, pos2(0.0, 0.0), 1.0);
    let place = pos2(0.0, 372.0) + vec2(120.0, 0.0);
    let slider = part(&mut diagram, ShapeKind::Slider, place, words);
    diagram.connect(slider, tree);
    diagram
}
