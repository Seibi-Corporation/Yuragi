//! Mind maps while they are made.

use egui::{Pos2, Rect, Vec2, vec2};

use super::super::super::data::models::{
    ConnectorLook, Diagram, LineStyle, LineWay, ObjectId, ShapeKind, Side, Tip,
};
use super::super::super::data::services::{IdeaSide, Ideas};
use super::{Change, EditorState, TextDraft};
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

/// The colors of the branches of the first idea, one after another.
const BRANCHES: [YuragiSwatch; 5] = [
    YuragiSwatch::Vermilion,
    YuragiSwatch::Blue,
    YuragiSwatch::Green,
    YuragiSwatch::Amber,
    YuragiSwatch::Crimson,
];

impl EditorState {
    #[must_use]
    pub fn ideas(&self) -> Ideas {
        Ideas::of(&self.diagram)
    }

    /// The idea that is selected, alone.
    #[must_use]
    pub fn single_idea(&self) -> Option<ObjectId> {
        self.single_shape().filter(|shape| shape.is_idea).map(|shape| shape.id)
    }

    /// The first idea of a new map.
    pub fn add_map(&mut self, words: &str) -> ObjectId {
        let size = Vec2::from(YuragiCanvas::IDEA_FIRST);
        let frame = Rect::from_center_size(self.camera.center(), size);
        let frame = self.free_place(frame, None);
        let id = self.change(None, |diagram| {
            let id = diagram.add(ShapeKind::Rounded, frame, YuragiSwatch::Ink);
            if let Some(shape) = diagram.shape_mut(id) {
                shape.is_idea = true;
                words.clone_into(&mut shape.text);
            }
            id
        });
        self.select([id]);
        id
    }

    /// One more beside an idea, or from it, as its side says.
    pub(super) fn add_idea_on(&mut self, id: ObjectId, side: Side) -> Option<ObjectId> {
        match side {
            Side::Left => self.add_branch(id, Some(IdeaSide::Left)),
            Side::Right => self.add_branch(id, Some(IdeaSide::Right)),
            Side::Top => self.add_beside(id, true),
            Side::Bottom => self.add_beside(id, false),
        }
    }

    /// One more that comes from this one, last of all. It opens to be written.
    pub fn add_branch(&mut self, from: ObjectId, side: Option<IdeaSide>) -> Option<ObjectId> {
        let ideas = self.ideas();
        if !ideas.has(from) || self.diagram.is_locked(from) {
            return None;
        }
        let count = |side| ideas.children(from, Some(side)).len();
        let is_first = ideas.parent(from).is_none();
        // The first idea fills both sides evenly.
        let even = if count(IdeaSide::Left) < count(IdeaSide::Right) {
            IdeaSide::Left
        } else {
            IdeaSide::Right
        };
        let side = if is_first { side.unwrap_or(even) } else { ideas.side(from) };
        let last = ideas.children(from, Some(side)).last().copied();
        let above = self.diagram.shape(last.unwrap_or(from))?.frame;
        Some(self.add_idea(from, side, above.bottom() + YuragiCanvas::IDEA_BESIDE))
    }

    /// One more that comes from the same as this one, after it or before. The
    /// first idea has none beside it, so it gets a branch.
    pub fn add_beside(&mut self, id: ObjectId, is_before: bool) -> Option<ObjectId> {
        let ideas = self.ideas();
        let Some(parent) = ideas.parent(id) else { return self.add_branch(id, None) };
        if self.diagram.is_locked(parent) {
            return None;
        }
        let frame = self.diagram.shape(id)?.frame;
        // Just enough to be the next one: then the map makes room for it.
        let by = if is_before { -1.0 } else { 1.0 };
        let middle = frame.center().y + by;
        let top = middle - YuragiCanvas::IDEA[1] / 2.0;
        Some(self.add_idea(parent, ideas.side(id), top))
    }

    fn add_idea(&mut self, from: ObjectId, side: IdeaSide, top: f32) -> ObjectId {
        let ideas = self.ideas();
        let like = self.diagram.shape(from).map(|shape| (shape.frame, shape.swatch));
        let (frame, swatch) = like.unwrap_or((Rect::ZERO, YuragiSwatch::Ink));
        let is_main = ideas.parent(from).is_none();
        let swatch = if is_main { self.branch_color(&ideas, from) } else { swatch };
        let size = Vec2::from(YuragiCanvas::IDEA);
        let x = match side {
            IdeaSide::Left => frame.left() - YuragiCanvas::IDEA_ALONG - size.x,
            IdeaSide::Right => frame.right() + YuragiCanvas::IDEA_ALONG,
        };
        let place = Rect::from_min_size(Pos2::new(x, top), size);
        // The far ones are only words, so the map breathes.
        let kind = if is_main { ShapeKind::Rounded } else { ShapeKind::Text };
        self.history.close_step();
        let change = Some(Change::Idea);
        let id = self.change(change, |diagram| {
            let id = diagram.add(kind, place, swatch);
            if let Some(shape) = diagram.shape_mut(id) {
                shape.is_idea = true;
            }
            join(diagram, from, id, swatch, is_main);
            id
        });
        if let Some(shape) = self.diagram.shape(id) {
            let frame = shape.frame;
            self.camera.glide(|camera| camera.reveal(frame));
        }
        // Without a step between: it is born with its words.
        self.selection.set([id]);
        self.draft = Some(TextDraft { id, text: String::new(), is_new: true });
        id
    }

    /// The one that the branches use the least.
    fn branch_color(&self, ideas: &Ideas, from: ObjectId) -> YuragiSwatch {
        let children = ideas.children(from, None);
        let used: Vec<_> = children
            .iter()
            .filter_map(|id| self.diagram.shape(*id).map(|shape| shape.swatch))
            .collect();
        let count = |swatch: &YuragiSwatch| used.iter().filter(|one| *one == swatch).count();
        BRANCHES.into_iter().min_by_key(count).unwrap_or_default()
    }

    /// Goes to the next idea on a side.
    pub fn walk_ideas(&mut self, id: ObjectId, side: Side) -> Option<ObjectId> {
        let ideas = self.ideas();
        let is_first = ideas.parent(id).is_none();
        let inward = |way: IdeaSide| !is_first && ideas.side(id) != way;
        let along = |way: IdeaSide| {
            if inward(way) {
                return ideas.parent(id);
            }
            let children = ideas.children(id, Some(way));
            children.get(children.len().saturating_sub(1) / 2).copied()
        };
        let next = match side {
            Side::Left => along(IdeaSide::Left),
            Side::Right => along(IdeaSide::Right),
            Side::Top => ideas.beside(id, -1),
            Side::Bottom => ideas.beside(id, 1),
        }?;
        self.select([next]);
        Some(next)
    }

    /// Goes before the one above, or after the one below.
    pub fn reorder_idea(&mut self, id: ObjectId, is_up: bool) {
        let ideas = self.ideas();
        let Some(parent) = ideas.parent(id) else { return };
        let all = ideas.children(parent, Some(ideas.side(id)));
        let Some(place) = all.iter().position(|one| *one == id) else { return };
        let other = if is_up { place.checked_sub(1) } else { place.checked_add(1) };
        let Some(other) = other.and_then(|place| all.get(place)) else { return };
        let Some(goal) = self.diagram.shape(*other).map(|shape| shape.frame.center().y) else {
            return;
        };
        let by = if is_up { -1.0 } else { 1.0 };
        self.change(None, |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.translate(vec2(0.0, goal + by - shape.frame.center().y));
            }
        });
    }

    /// An idea that was dropped over another one comes from it now. Says if it
    /// happened.
    pub(super) fn drop_idea(&mut self, pointer: Pos2) {
        let ideas = self.ideas();
        let dragged: Vec<_> =
            self.selection.ids().iter().copied().filter(|id| ideas.has(*id)).collect();
        if dragged.is_empty() {
            return;
        }
        let moving = ideas.with_branches(&dragged);
        let is_goal = |id: &ObjectId| ideas.has(*id) && !moving.contains(id);
        let under = self.diagram.shapes().iter().rev().filter(|shape| is_goal(&shape.id));
        let goal = under.into_iter().find(|shape| shape.frame.contains(pointer));
        let Some(goal) = goal.map(|shape| shape.id) else { return };
        // Only the first one of each branch: the rest come with it.
        for id in dragged.iter().filter(|id| {
            ideas.parent(**id).is_none_or(|parent| !moving.contains(&parent) && parent != goal)
        }) {
            let old = ideas.parent(*id);
            let lines = self.diagram.connectors().iter();
            let lines = lines.filter(|one| one.to == *id && Some(one.from) == old);
            let lines: Vec<_> = lines.map(|one| one.id).collect();
            let is_main = ideas.parent(goal).is_none();
            let swatch = self.diagram.shape(goal).map(|shape| shape.swatch);
            let swatch =
                if is_main { self.branch_color(&ideas, goal) } else { swatch.unwrap_or_default() };
            let branch = ideas.with_branches(&[*id]);
            self.diagram.remove(&lines);
            join(&mut self.diagram, goal, *id, swatch, is_main);
            for one in &branch {
                if let Some(shape) = self.diagram.shape_mut(*one) {
                    shape.swatch = swatch;
                }
            }
            let inside: Vec<_> = self.diagram.connectors().iter().map(|one| one.id).collect();
            for line in inside {
                if let Some(one) = self.diagram.connector_mut(line)
                    && branch.contains(&one.from)
                    && branch.contains(&one.to)
                {
                    one.look.color = Some(swatch);
                }
            }
        }
    }

    /// Keeps the words of an idea, which is as large as they need. An empty one
    /// that comes from another goes away.
    pub fn finish_idea(&mut self, size: Vec2) {
        let Some(draft) = self.draft.take() else { return };
        let (id, words) = (draft.id, draft.text.trim());
        let ideas = self.ideas();
        let parent = ideas.parent(id);
        if words.is_empty() && parent.is_some() && ideas.children(id, None).is_empty() {
            self.change(Some(Change::Idea), |diagram| diagram.remove(&[id]));
            self.select(parent);
            return;
        }
        let is_main = parent.is_some_and(|parent| ideas.parent(parent).is_none());
        let least = match (parent, is_main) {
            (None, _) => YuragiCanvas::IDEA_FIRST,
            (_, true) => YuragiCanvas::IDEA,
            // Only words: the line arrives beside them.
            _ => YuragiCanvas::IDEA_WORDS,
        };
        let size = size.max(least.into());
        self.change(Some(Change::Idea), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                words.clone_into(&mut shape.text);
                shape.frame = Rect::from_center_size(shape.frame.center(), size);
            }
        });
        self.history.close_step();
    }
}

/// A curve of the color of its branch, thicker near the middle of the map.
fn join(diagram: &mut Diagram, from: ObjectId, to: ObjectId, swatch: YuragiSwatch, is_main: bool) {
    let line = if is_main { LineStyle::Thick } else { LineStyle::Solid };
    let look = ConnectorLook {
        end: Some(Tip::None),
        way: LineWay::Curved,
        color: Some(swatch),
        line,
        ..ConnectorLook::default()
    };
    if let Some(one) = diagram.connect(from, to).and_then(|id| diagram.connector_mut(id)) {
        one.look = look;
    }
}
