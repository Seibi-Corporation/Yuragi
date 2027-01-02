//! The stories of computing while a diagram is used.

use std::collections::BTreeMap;

use super::super::models::{Diagram, Event, ObjectId, Shape, ShapeKind};
use super::player::{Happened, Player};
use super::stories::{story_place, story_steps};
use crate::core::theme::YuragiMotion;

/// A story that a person can start, stop, and see step by step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Telling {
    pub steps: usize,
    /// The step where it goes. Without one, it rests.
    goal: Option<usize>,
    /// How many steps in a second.
    pace: f64,
    repeats: bool,
    /// When it was last looked at, or when it will begin again.
    since: f64,
}

impl Telling {
    pub(super) fn all(diagram: &Diagram) -> BTreeMap<ObjectId, Self> {
        let stories = diagram.shapes().iter().filter_map(|shape| {
            if let Some(plan) = &shape.plan {
                let steps = plan.days() as usize;
                let goal = plan.repeats.then_some(steps);
                let pace = steps as f64 / f64::from(YuragiMotion::PLAN_RUNS);
                let telling = Self { steps, goal, pace, repeats: plan.repeats, since: 0.0 };
                return Some((shape.id, telling));
            }
            let story = shape.story.as_ref()?;
            let steps = story_steps(story);
            let goal = story.repeats.then_some(steps);
            let pace = f64::from(story.pace);
            Some((shape.id, Self { steps, goal, pace, repeats: story.repeats, since: 0.0 }))
        });
        stories.collect()
    }

    #[must_use]
    pub const fn is_going(&self) -> bool {
        self.goal.is_some()
    }
}

impl Player {
    #[must_use]
    pub fn telling(&self, id: ObjectId) -> Option<&Telling> {
        self.stories.get(&id)
    }

    /// Starts it, or lets it rest. At its end it begins again. Says if it is a
    /// story.
    pub fn start_or_rest(&mut self, id: ObjectId) -> bool {
        let level = self.level(id);
        let Some(telling) = self.stories.get_mut(&id) else { return false };
        telling.since = self.now;
        telling.goal = if telling.is_going() { None } else { Some(telling.steps) };
        if telling.is_going() && level >= Shape::FULL {
            let happened = self.set_level(id, 0.0);
            self.answer(happened);
        }
        true
    }

    /// Goes to the next step, or to the one before.
    pub fn step_story(&mut self, id: ObjectId, is_back: bool) {
        let level = self.level(id);
        let Some(telling) = self.stories.get_mut(&id) else { return };
        let (index, part) = story_place(level, telling.steps);
        let goal = match telling.goal {
            // Pressed again before it arrives: from where it was going.
            Some(goal) if goal != telling.steps => goal,
            _ if is_back && part > 0.0 => index + 1,
            _ => index,
        };
        let goal = if is_back { goal.saturating_sub(1) } else { (goal + 1).min(telling.steps) };
        (telling.goal, telling.since) = (Some(goal), self.now);
    }

    /// What comes through a connector. A switch starts a story and stops it; a
    /// slider takes it to a step.
    pub(super) fn receive(&mut self, id: ObjectId, level: f32, from: ObjectId) -> Vec<Happened> {
        let is_switch = |shape: &Shape| {
            matches!(shape.kind, ShapeKind::Switch | ShapeKind::Button | ShapeKind::Lamp)
        };
        let is_switch = self.diagram.shape(from).is_some_and(is_switch);
        if let Some(telling) = self.stories.get_mut(&id) {
            if is_switch {
                if telling.is_going() != (level > 0.0) {
                    self.start_or_rest(id);
                }
                return Vec::new();
            }
            telling.goal = None;
        }
        self.set_level(id, level)
    }

    pub(super) fn run_stories(&mut self) {
        let going = self.stories.iter().filter(|(_, telling)| telling.is_going());
        let ids: Vec<_> = going.map(|(id, _)| *id).collect();
        for id in ids {
            let level = self.level(id);
            let Some(telling) = self.stories.get_mut(&id) else { continue };
            let Some(goal) = telling.goal else { continue };
            let passed = self.now - telling.since;
            if passed <= 0.0 {
                continue;
            }
            telling.since = self.now;
            let steps = telling.steps as f64;
            let place = f64::from(level / Shape::FULL) * steps;
            let more = passed * telling.pace;
            let goal = goal as f64;
            let next =
                if place < goal { (place + more).min(goal) } else { (place - more).max(goal) };
            let is_there = (next - goal).abs() < f64::EPSILON;
            let level = if is_there && telling.repeats && goal >= steps {
                if place >= goal {
                    0.0
                } else {
                    // It stays a while, so that the end can be seen.
                    telling.since = self.now + YuragiMotion::STORY_RESTS;
                    Shape::FULL
                }
            } else {
                if is_there {
                    telling.goal = None;
                }
                (next / steps) as f32 * Shape::FULL
            };
            let happened = self.set_level(id, level);
            // Who is joined to it is told each step, not each picture.
            let (was, now) = (story_place(place as f32, 1).0, next as usize);
            let is_step = is_there || was != now;
            let happened =
                happened.into_iter().filter(|(_, event)| is_step || *event != Event::Changed);
            self.answer(happened.collect());
        }
    }

    pub(super) fn story_rests(&self) -> Option<f64> {
        let going = self.stories.values().filter(|telling| telling.is_going());
        going.map(|telling| (telling.since - self.now).max(0.0)).min_by(f64::total_cmp)
    }
}
