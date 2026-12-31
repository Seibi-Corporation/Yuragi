//! What each story of computing shows, step by step. The steps come from really
//! doing it with the numbers of the person, never from a drawing made before.

mod finding;
mod graphs;
mod keeping;
mod linking;
mod machines;
mod scene;
mod sorting;
mod trees;
mod working;

use super::super::models::{Shape, Story, StoryKind};

pub use scene::{Figure, Line, Link, Mood, Scene, Token};

/// The room where the tokens of a scene are.
pub const STORY_SIZE: [f32; 2] = [100.0, 60.0];

/// Every scene of a story, from the first to the last.
#[must_use]
pub fn scenes(story: &Story) -> Vec<Scene> {
    let Story { kind, values, target, .. } = story;
    match kind {
        StoryKind::Bubble => sorting::bubble(values),
        StoryKind::Insertion => sorting::insertion(values),
        StoryKind::Selection => sorting::selection(values),
        StoryKind::Merge => sorting::merge(values),
        StoryKind::Quick => sorting::quick(values),
        StoryKind::Linear => finding::linear(values, *target),
        StoryKind::Binary => finding::binary(values, *target),
        StoryKind::Stack => keeping::stack(values),
        StoryKind::Queue => keeping::queue(values),
        StoryKind::Hash => keeping::hash(values),
        StoryKind::List => linking::list(values, *target),
        StoryKind::Heap => trees::heap(values),
        StoryKind::Tree => trees::tree(values, *target),
        StoryKind::Breadth => graphs::walk(false),
        StoryKind::Depth => graphs::walk(true),
        StoryKind::Shortest => graphs::shortest(),
        StoryKind::Calls => working::calls(*target),
        StoryKind::Pointers => working::pointers(),
        StoryKind::Network => machines::network(),
        StoryKind::Cache => machines::cache(values),
        StoryKind::Threads => machines::threads(),
    }
}

/// How many steps a story has.
#[must_use]
pub fn story_steps(story: &Story) -> usize {
    scenes(story).len().saturating_sub(1).max(1)
}

/// Where a story is with a level: the scene that was left, and how far the
/// next one is, from 0 to 1.
#[must_use]
pub fn story_place(level: f32, steps: usize) -> (usize, f32) {
    let place = level / Shape::FULL * steps as f32;
    // The level of a step comes back as that step, not as almost it.
    let near = place.round();
    let place = if (place - near).abs() < 0.001 { near } else { place };
    let index = (place.floor() as usize).min(steps);
    (index, if index == steps { 0.0 } else { place - index as f32 })
}
