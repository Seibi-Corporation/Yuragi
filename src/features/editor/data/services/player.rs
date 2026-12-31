use std::collections::{BTreeMap, BTreeSet, VecDeque};

use egui::Rect;

use super::super::models::{Animation, Diagram, Effect, Event, ObjectId, Rule, Shape, ShapeKind};
use crate::core::motion::YuragiCurve;

/// How many times one object can change by one action. Two switches that turn
/// each other on and off would never end.
const MOST_CHANGES: u32 = 8;

/// A diagram that is being used: its parts answer, and the one that is drawn
/// stays as it was.
#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    diagram: Diagram,
    hidden: BTreeSet<ObjectId>,
    /// The movements that began and nobody has shown yet.
    cues: Vec<Cue>,
}

/// A movement that begins now.
#[derive(Debug, Clone, PartialEq)]
pub enum Cue {
    Animate(ObjectId, Animation),
    /// It was like this, and it already is something else.
    Morph {
        was: Shape,
        seconds: f32,
        curve: YuragiCurve,
    },
}

/// Something that happened and still has to be answered.
type Happened = (ObjectId, Event);

impl Player {
    #[must_use]
    pub fn start(diagram: &Diagram) -> Self {
        let mut player =
            Self { diagram: diagram.clone(), hidden: BTreeSet::new(), cues: Vec::new() };
        for shape in diagram.shapes() {
            player.cues.extend(shape.entrance.map(|entrance| Cue::Animate(shape.id, entrance)));
        }
        let objects: Vec<_> =
            diagram.shapes().iter().map(|shape| (shape.id, shape.level)).collect();
        // What starts on already lights what it is joined to.
        for (id, _) in objects.iter().filter(|(_, level)| *level > 0.0) {
            player.answer(vec![(*id, Event::Changed)]);
        }
        player.answer(objects.iter().map(|(id, _)| (*id, Event::Started)).collect());
        player
    }

    #[must_use]
    pub const fn diagram(&self) -> &Diagram {
        &self.diagram
    }

    /// The movements that began since the last time.
    pub fn take_cues(&mut self) -> Vec<Cue> {
        std::mem::take(&mut self.cues)
    }

    #[must_use]
    pub fn is_hidden(&self, id: ObjectId) -> bool {
        self.hidden.contains(&id)
    }

    /// A person can do something with it.
    #[must_use]
    pub fn is_usable(&self, shape: &Shape) -> bool {
        let is_control =
            matches!(shape.kind, ShapeKind::Switch | ShapeKind::Button | ShapeKind::Slider);
        is_control || self.diagram.rules_of(shape.id).any(|rule| rule.when == Event::Pressed)
    }

    /// The person pressed an object. A switch turns, and a button turns what
    /// it is joined to.
    pub fn press(&mut self, id: ObjectId) {
        let Some(kind) = self.diagram.shape(id).map(|shape| shape.kind) else { return };
        let mut happened = vec![(id, Event::Pressed)];
        match kind {
            ShapeKind::Switch => happened.extend(self.toggle(id)),
            ShapeKind::Button => {
                for target in self.joined(id) {
                    happened.extend(self.toggle(target));
                }
            }
            _ => {}
        }
        self.answer(happened);
    }

    /// The person moved a slider.
    pub fn slide(&mut self, id: ObjectId, level: f32) {
        let happened = self.set_level(id, level);
        self.answer(happened);
    }

    /// Follows everything that comes from what happened, until it is quiet.
    fn answer(&mut self, happened: Vec<Happened>) {
        let mut waiting = VecDeque::from(happened);
        let mut changes: BTreeMap<ObjectId, u32> = BTreeMap::new();
        while let Some((id, event)) = waiting.pop_front() {
            if event == Event::Changed {
                let count = changes.entry(id).or_default();
                *count += 1;
                if *count > MOST_CHANGES {
                    continue;
                }
                let level = self.level(id);
                for target in self.joined(id) {
                    waiting.extend(self.set_level(target, level));
                }
            }
            let rules: Vec<Rule> =
                self.diagram.rules_of(id).filter(|rule| rule.when == event).cloned().collect();
            for rule in rules {
                let is_true = rule
                    .only_if
                    .is_none_or(|condition| condition.check.is_true(self.level(condition.object)));
                if is_true {
                    waiting.extend(self.apply(&rule));
                }
            }
        }
    }

    fn apply(&mut self, rule: &Rule) -> Vec<Happened> {
        let target = rule.target;
        match rule.then {
            Effect::TurnOn => self.set_level(target, Shape::FULL),
            Effect::TurnOff => self.set_level(target, 0.0),
            Effect::Toggle => self.toggle(target),
            Effect::Copy => self.set_level(target, self.level(rule.source)),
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
            Effect::Morph { into, seconds, curve } => {
                self.morph(target, into, seconds, curve);
                Vec::new()
            }
            Effect::Show => {
                self.hidden.remove(&target);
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
            self.cues.push(Cue::Morph { was: Shape { id, ..was.clone() }, seconds, curve });
            if let Some(shape) = self.diagram.shape_mut(id) {
                shape.kind = look.kind;
                shape.frame = look.frame.translate(by);
                shape.swatch = look.swatch;
                shape.text.clone_from(&look.text);
            }
        }
    }

    fn level(&self, id: ObjectId) -> f32 {
        self.diagram.shape(id).map_or(0.0, |shape| shape.level)
    }

    fn toggle(&mut self, id: ObjectId) -> Vec<Happened> {
        let level = if self.level(id) > 0.0 { 0.0 } else { Shape::FULL };
        self.set_level(id, level)
    }

    /// Says what happened, which is nothing when the level was the same.
    fn set_level(&mut self, id: ObjectId, level: f32) -> Vec<Happened> {
        let Some(shape) = self.diagram.shape_mut(id).filter(|shape| shape.kind.is_part()) else {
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
    fn joined(&self, from: ObjectId) -> Vec<ObjectId> {
        let mut found = Vec::new();
        let mut seen = BTreeSet::from([from]);
        let mut waiting = VecDeque::from([from]);
        while let Some(id) = waiting.pop_front() {
            for one in self.diagram.connectors().iter().filter(|one| one.from == id) {
                if !seen.insert(one.to) {
                    continue;
                }
                let is_part = self.diagram.shape(one.to).is_some_and(|shape| shape.kind.is_part());
                if is_part { found.push(one.to) } else { waiting.push_back(one.to) }
            }
        }
        found
    }
}
