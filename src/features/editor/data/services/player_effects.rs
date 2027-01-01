use std::collections::{BTreeSet, VecDeque};

use egui::Rect;

use super::super::models::{Effect, Event, ObjectId, Shape};
use super::player::{Cue, Happened, Player};
use crate::core::motion::YuragiCurve;

/// What changes in the objects.
impl Player {
    pub(super) fn change(
        &mut self,
        effect: Effect,
        target: ObjectId,
        source: ObjectId,
    ) -> Vec<Happened> {
        match effect {
            Effect::TurnOn => self.set_level(target, Shape::FULL),
            Effect::TurnOff => self.set_level(target, 0.0),
            Effect::Toggle => self.toggle(target),
            Effect::Copy => self.set_level(target, self.level(source)),
            Effect::SetLevel(level) => self.set_level(target, level),
            Effect::Paint(swatch) => {
                if let Some(shape) = self.diagram.shape_mut(target) {
                    shape.swatch = swatch;
                }
                Vec::new()
            }
            Effect::Animate(animation) => {
                self.cues.push(Cue::Animate(target, animation));
                Vec::new()
            }
            Effect::Sound { noise, volume } => {
                self.cues.push(Cue::Sound { noise, volume });
                Vec::new()
            }
            Effect::Morph { into, seconds, curve } => {
                self.morph(target, into, seconds, curve);
                Vec::new()
            }
            Effect::NextState { seconds, curve } | Effect::PreviousState { seconds, curve } => {
                let group = self.diagram.group_of(target);
                let states = self.diagram.states(&group);
                let now = self.diagram.state_now(&group).id;
                let place = states.iter().position(|state| state.id == now).unwrap_or_default();
                let is_back = matches!(effect, Effect::PreviousState { .. });
                // Before the first one there is nothing, and after the last one
                // it begins again.
                let next = if is_back { place.checked_sub(1) } else { Some(place + 1) };
                let next = next.and_then(|next| states.get(next % states.len().max(1)));
                let Some(next) = next else { return Vec::new() };
                self.change(Effect::GoTo { state: next.id, seconds, curve }, target, source)
            }
            // The script goes through them, one by one.
            Effect::EachState { .. } => Vec::new(),
            Effect::GoTo { state, seconds, curve } => {
                let group = self.diagram.group_of(target);
                let was: Vec<_> =
                    group.iter().filter_map(|id| self.diagram.shape(*id).cloned()).collect();
                self.diagram.show_state(&group, state);
                for was in was {
                    if self.diagram.shape(was.id).is_some_and(|now| !now.is_seen_as(&was)) {
                        self.cues.push(Cue::Morph { was: Box::new(was), seconds, curve });
                    }
                }
                Vec::new()
            }
            Effect::Show => {
                self.hidden.remove(&target);
                if let Some(shape) = self.diagram.shape_mut(target) {
                    shape.set_away(false);
                }
                Vec::new()
            }
            Effect::Hide => {
                self.hidden.insert(target);
                Vec::new()
            }
        }
    }

    /// Gives an object the look of another one. With groups, each shape takes
    /// the look of the one in the same place of the list; the ones that are
    /// left over hide, and the ones that are missing come out of the last.
    fn morph(&mut self, target: ObjectId, into: ObjectId, seconds: f32, curve: YuragiCurve) {
        let shapes = |ids: Vec<ObjectId>| -> Vec<Shape> {
            ids.into_iter().filter_map(|id| self.diagram.shape(id).cloned()).collect()
        };
        let before = shapes(self.diagram.group_of(target));
        let after = shapes(self.diagram.group_of(into));
        let around = |shapes: &[Shape]| shapes.iter().map(|shape| shape.frame).reduce(Rect::union);
        let (Some(here), Some(there)) = (around(&before), around(&after)) else { return };
        let by = here.center() - there.center();
        for index in 0..before.len().max(after.len()) {
            let Some(was) = before.get(index).or(before.last()) else { return };
            let Some(look) = after.get(index) else {
                self.hidden.insert(was.id);
                continue;
            };
            let id = if index < before.len() { was.id } else { self.diagram.copy_of(was) };
            self.hidden.remove(&id);
            self.cues.push(Cue::Morph {
                was: Box::new(Shape { id, ..was.clone() }),
                seconds,
                curve,
            });
            if let Some(shape) = self.diagram.shape_mut(id) {
                shape.frame = look.frame.translate(by);
                shape.take_figure(look);
                shape.text.clone_from(&look.text);
            }
        }
    }

    pub(super) fn level(&self, id: ObjectId) -> f32 {
        self.diagram.shape(id).map_or(0.0, |shape| shape.level)
    }

    pub(super) fn toggle(&mut self, id: ObjectId) -> Vec<Happened> {
        let level = if self.level(id) > 0.0 { 0.0 } else { Shape::FULL };
        self.set_level(id, level)
    }

    /// Says what happened, which is nothing when the level was the same.
    pub(super) fn set_level(&mut self, id: ObjectId, level: f32) -> Vec<Happened> {
        let Some(shape) = self.diagram.shape_mut(id).filter(|shape| shape.kind.has_level()) else {
            return Vec::new();
        };
        let (was_on, before) = (shape.is_on(), shape.level);
        shape.set_level(level);
        if (shape.level - before).abs() < f32::EPSILON {
            return Vec::new();
        }
        let mut happened = vec![(id, Event::Changed)];
        match (was_on, shape.is_on()) {
            (false, true) => happened.push((id, Event::TurnedOn)),
            (true, false) => happened.push((id, Event::TurnedOff)),
            _ => {}
        }
        happened
    }

    /// The parts at the end of its connectors. A figure in between lets the
    /// signal go on.
    pub(super) fn joined(&self, from: ObjectId) -> Vec<ObjectId> {
        let mut found = Vec::new();
        let mut seen = BTreeSet::from([from]);
        let mut waiting = VecDeque::from([from]);
        while let Some(id) = waiting.pop_front() {
            for one in self.diagram.connectors().iter().filter(|one| one.from == id) {
                if !seen.insert(one.to) {
                    continue;
                }
                let is_part =
                    self.diagram.shape(one.to).is_some_and(|shape| shape.kind.has_level());
                if is_part { found.push(one.to) } else { waiting.push_back(one.to) }
            }
        }
        found
    }
}
