use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::super::models::{Diagram, Effect, Event, ObjectId, Rule, Shape, ShapeKind};

/// How many times one object can change by one action. Two switches that turn
/// each other on and off would never end.
const MOST_CHANGES: u32 = 8;

/// A diagram that is being used: its parts answer, and the one that is drawn
/// stays as it was.
#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    diagram: Diagram,
    hidden: BTreeSet<ObjectId>,
}

/// Something that happened and still has to be answered.
type Happened = (ObjectId, Event);

impl Player {
    #[must_use]
    pub fn start(diagram: &Diagram) -> Self {
        let mut player = Self { diagram: diagram.clone(), hidden: BTreeSet::new() };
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
