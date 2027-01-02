use super::super::super::data::models::{Diagram, ObjectId};
use super::KnotId;

/// How many steps can be undone.
const STEPS: usize = 200;

/// A change that comes in many little parts and is undone as one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Nudge(Vec<ObjectId>),
    Frame(ObjectId),
    Level(ObjectId),
    Entrance(ObjectId),
    Block(ObjectId),
    Knot(ObjectId, KnotId),
    Name(ObjectId),
    Chip(ObjectId),
    /// Everything that a brush does without being lifted.
    Brush,
    Pin(ObjectId, u32),
    StateName(u32),
    Words(ObjectId),
    /// What comes from a table, each time that it changes.
    Table,
    Web(ObjectId),
    Look(ObjectId),
    Film,
    Texture,
    Paint,
    /// A new idea, and the words that it is born with.
    Idea,
}

/// The diagrams before and after the current one.
#[derive(Debug, Default)]
pub struct History {
    past: Vec<Diagram>,
    future: Vec<Diagram>,
    open: Option<Change>,
}

impl History {
    /// Keeps how the diagram was. Parts of the same `change` count as one step.
    pub fn record(&mut self, before: Diagram, change: Option<Change>) {
        self.future.clear();
        let is_same_step = change.is_some() && self.open == change;
        self.open = change;
        if is_same_step {
            return;
        }
        if self.past.len() == STEPS {
            self.past.remove(0);
        }
        self.past.push(before);
    }

    /// The next part starts a new step.
    pub fn close_step(&mut self) {
        self.open = None;
    }

    #[must_use]
    pub const fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    #[must_use]
    pub const fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    pub fn undo(&mut self, current: &mut Diagram) {
        self.close_step();
        if let Some(before) = self.past.pop() {
            self.future.push(std::mem::replace(current, before));
        }
    }

    pub fn redo(&mut self, current: &mut Diagram) {
        self.close_step();
        if let Some(after) = self.future.pop() {
            self.past.push(std::mem::replace(current, after));
        }
    }
}
