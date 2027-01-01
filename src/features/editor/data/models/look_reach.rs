//! Until where a change in one state of a widget goes.

use egui::{Rect, Vec2};

use super::look::Look;
use super::{BlockKind, Diagram, Effect, ObjectId, Shape};

/// Which states take what is changed now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Reach {
    /// Only the one that is seen.
    #[default]
    This,
    /// All of them, as when something new is put in its place.
    All,
}

impl Reach {
    pub const ALL: [Self; 2] = [Self::This, Self::All];
}

/// How far its corner went, when it has the same size.
fn moved(was: &Shape, now: &Shape) -> Option<Vec2> {
    let by = now.frame.min - was.frame.min;
    let is_same_size = (now.frame.max - was.frame.max - by).length() < 0.5;
    (is_same_size && by != Vec2::ZERO).then_some(by)
}

impl Look {
    /// Changes here what changed there.
    fn take(&mut self, was: &Shape, now: &Shape) {
        let sides = |frame: Rect| [frame.left(), frame.top(), frame.right(), frame.bottom()];
        let (before, after) = (sides(was.frame), sides(now.frame));
        let frame = [0, 1, 2, 3].map(|one| self.frame[one] + after[one] - before[one]);
        // One that is smaller here cannot lose as much.
        if frame[2] > frame[0] && frame[3] > frame[1] {
            self.frame = frame;
        }
        // What was already different here stays so.
        if self.color == was.swatch {
            self.color = now.swatch;
        }
        if self.text == was.text {
            self.text.clone_from(&now.text);
        }
        if self.kind == was.kind && self.drawing == was.drawing {
            self.kind = now.kind;
            self.drawing.clone_from(&now.drawing);
        }
    }
}

impl Diagram {
    /// A widget that was moved whole goes to its new place in all its states. A
    /// part that changed alone only did in the one that is seen, unless the
    /// person wants it in all.
    pub fn carry_states(&mut self, before: &Self, reach: Reach) {
        let same_state = |shape: &Shape| {
            before.shape(shape.id).filter(|was| was.looks.now.id == shape.looks.now.id)
        };
        let has_moved = |shape: &Shape| moved(same_state(shape)?, shape);
        let has_changed = |shape: &&Shape| same_state(shape).is_some_and(|was| was != *shape);
        let changed: Vec<_> = self
            .shapes
            .iter()
            .filter(|shape| !shape.looks.kept.is_empty())
            .filter(has_changed)
            .map(|shape| (shape.id, has_moved(shape)))
            .collect();
        for (id, by) in changed {
            let is_whole = by.is_some_and(|by| {
                self.group_of(id).iter().all(|one| {
                    let other = self.shape(*one).and_then(has_moved);
                    other.is_some_and(|other| (other - by).length() < 0.5)
                })
            });
            let Some(was) = before.shape(id) else { continue };
            let Some(shape) = self.shapes.get_mut(id) else { continue };
            if let Some(by) = by.filter(|_| is_whole) {
                shape.looks.translate(by);
            } else if reach == Reach::All {
                let now = shape.clone();
                shape.looks.kept.iter_mut().for_each(|look| look.take(was, &now));
            }
        }
    }

    /// Some shapes come to be parts of another widget. They bring how they were
    /// in the states that it has too, and the others are left out.
    pub fn adopt(&mut self, new: &[ObjectId], widget: &[ObjectId]) {
        let (tags, now) = (self.states(widget), self.state_now(widget).id);
        let known = |id: u32| tags.iter().find(|tag| tag.id == id);
        if new.iter().any(|id| self.shape(*id).is_some_and(|one| known(one.looks.now.id).is_none()))
        {
            self.show_state(new, 0);
        }
        for id in new {
            let Some(shape) = self.shapes.get_mut(*id) else { continue };
            shape.looks.kept.retain(|look| known(look.tag.id).is_some());
            let kept = shape.looks.kept.iter_mut().map(|look| &mut look.tag);
            for tag in kept.chain([&mut shape.looks.now]) {
                if let Some(known) = known(tag.id) {
                    tag.clone_from(known);
                }
            }
        }
        if let Some(part) = widget.first() {
            self.group_with(*part, new);
        }
        self.forget_walks(new);
        let all: Vec<_> = widget.iter().chain(new).copied().collect();
        self.show_state(&all, now);
    }

    /// Gives other numbers to the states of a widget, also in the pieces that
    /// go to one of them.
    pub(super) fn number_states(&mut self, ids: &[ObjectId], new: impl Fn(u32) -> u32) {
        for id in ids {
            if let Some(shape) = self.shapes.get_mut(*id) {
                let kept = shape.looks.kept.iter_mut().map(|look| &mut look.tag);
                kept.chain([&mut shape.looks.now]).for_each(|tag| tag.id = new(tag.id));
            }
        }
        let goes_there = |kind: &BlockKind| {
            let goes = matches!(kind, BlockKind::Do { effect: Effect::GoTo { .. }, .. });
            goes && kind.objects().iter().any(|object| ids.contains(object))
        };
        let mut is_there = false;
        for script in self.scripts() {
            script.visit(&mut |block| is_there |= goes_there(&block.kind));
        }
        if is_there {
            self.change_blocks(|kind| {
                if goes_there(kind)
                    && let BlockKind::Do { effect: Effect::GoTo { state, .. }, .. } = kind
                {
                    *state = new(*state);
                }
            });
        }
        self.change_lines(ids, |away| away.iter_mut().for_each(|state| *state = new(*state)));
    }

    /// The lines are seen in a new state as they were in another one. Without a
    /// new one, zero, that state is forgotten.
    pub(super) fn copy_lines(&mut self, ids: &[ObjectId], from: u32, to: u32) {
        self.change_lines(ids, |away| {
            if to == 0 {
                away.retain(|state| *state != from);
            } else if away.contains(&from) {
                away.push(to);
            }
        });
    }

    /// The states where each line of a widget is not seen.
    fn change_lines(&mut self, ids: &[ObjectId], change: impl Fn(&mut Vec<u32>)) {
        let lines = self.connectors().iter();
        let lines = lines.filter(|one| !one.look.away.is_empty() && ids.contains(&one.from));
        let lines: Vec<_> = lines.map(|one| one.id).collect();
        for id in lines {
            if let Some(one) = self.connector_mut(id) {
                change(&mut one.look.away);
            }
        }
    }
}
