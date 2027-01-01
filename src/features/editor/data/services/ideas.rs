//! Mind maps. The ideas are shapes, and a connector says which one comes from
//! which. Where each one is says its side and its order, so to drag it is
//! enough to change them: after any step, the map puts itself in its place.

use std::collections::{HashMap, HashSet};

use egui::{Rect, Vec2, pos2};

use super::super::models::{Diagram, ObjectId};
use crate::core::theme::YuragiCanvas;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdeaSide {
    Left,
    Right,
}

#[derive(Debug, Clone)]
struct Idea {
    parent: Option<ObjectId>,
    /// From top to bottom.
    children: Vec<ObjectId>,
    depth: usize,
    side: IdeaSide,
    frame: Rect,
}

/// The mind maps of a diagram.
#[derive(Debug, Clone, Default)]
pub struct Ideas {
    all: HashMap<ObjectId, Idea>,
    /// Each one after the one that it comes from.
    order: Vec<ObjectId>,
}

impl Ideas {
    #[must_use]
    pub fn of(diagram: &Diagram) -> Self {
        let ideas = diagram.shapes().iter().filter(|shape| shape.is_idea);
        let mut all: HashMap<_, _> = ideas
            .map(|shape| {
                let (children, side) = (Vec::new(), IdeaSide::Right);
                (shape.id, Idea { parent: None, children, depth: 0, side, frame: shape.frame })
            })
            .collect();
        if all.is_empty() {
            return Self::default();
        }
        for one in diagram.connectors().iter().filter(|one| one.from != one.to) {
            // The first one that arrives is the one that counts.
            let is_branch = all.contains_key(&one.from);
            if let Some(idea) =
                all.get_mut(&one.to).filter(|idea| is_branch && idea.parent.is_none())
            {
                idea.parent = Some(one.from);
                if let Some(parent) = all.get_mut(&one.from) {
                    parent.children.push(one.to);
                }
            }
        }
        let mut order: Vec<_> = diagram.shapes().iter().map(|shape| shape.id).collect();
        order.retain(|id| all.get(id).is_some_and(|idea| idea.parent.is_none()));
        let mut next = 0;
        while let Some(id) = order.get(next).copied() {
            next += 1;
            let Some(idea) = all.get(&id) else { continue };
            let (depth, side, middle) = (idea.depth + 1, idea.side, idea.frame.center().x);
            let mut children = idea.children.clone();
            let height = |id: &ObjectId| all.get(id).map_or(0.0, |idea| idea.frame.center().y);
            children.sort_by(|one, other| height(one).total_cmp(&height(other)));
            for child in &children {
                if let Some(idea) = all.get_mut(child) {
                    idea.depth = depth;
                    let is_left = idea.frame.center().x < middle;
                    let own = if is_left { IdeaSide::Left } else { IdeaSide::Right };
                    idea.side = if depth == 1 { own } else { side };
                }
            }
            order.extend(&children);
            if let Some(idea) = all.get_mut(&id) {
                idea.children = children;
            }
        }
        // Some that go in a circle have no first one: they are only shapes.
        let known: HashSet<_> = order.iter().copied().collect();
        all.retain(|id, _| known.contains(id));
        Self { all, order }
    }

    #[must_use]
    pub fn has(&self, id: ObjectId) -> bool {
        self.all.contains_key(&id)
    }

    #[must_use]
    pub fn parent(&self, id: ObjectId) -> Option<ObjectId> {
        self.all.get(&id)?.parent
    }

    #[must_use]
    pub fn depth(&self, id: ObjectId) -> usize {
        self.all.get(&id).map_or(0, |idea| idea.depth)
    }

    #[must_use]
    pub fn side(&self, id: ObjectId) -> IdeaSide {
        self.all.get(&id).map_or(IdeaSide::Right, |idea| idea.side)
    }

    /// The ones that come from it, from top to bottom. Of the first idea, only
    /// the ones of a side if one is asked for.
    #[must_use]
    pub fn children(&self, id: ObjectId, side: Option<IdeaSide>) -> Vec<ObjectId> {
        let Some(idea) = self.all.get(&id) else { return Vec::new() };
        let is_there = |child: &ObjectId| side.is_none_or(|side| self.side(*child) == side);
        idea.children.iter().copied().filter(is_there).collect()
    }

    /// Some ideas, with everything that comes from them.
    #[must_use]
    pub fn with_branches(&self, ids: &[ObjectId]) -> Vec<ObjectId> {
        let mut found = ids.to_vec();
        let mut known: HashSet<_> = ids.iter().copied().collect();
        let mut next = 0;
        while let Some(id) = found.get(next) {
            next += 1;
            let children = self.all.get(id).map_or(&[][..], |idea| &idea.children);
            let new: Vec<_> = children.iter().copied().filter(|id| known.insert(*id)).collect();
            found.extend(new);
        }
        found
    }

    /// The one that is above or below, in the same column.
    #[must_use]
    pub fn beside(&self, id: ObjectId, by: i32) -> Option<ObjectId> {
        let (depth, side) = (self.depth(id), self.side(id));
        let root = self.first(id)?;
        let mut column: Vec<_> = self.with_branches(&[root]);
        column.retain(|one| self.depth(*one) == depth && self.side(*one) == side);
        column.sort_by(|one, other| self.height(*one).total_cmp(&self.height(*other)));
        let place = column.iter().position(|one| *one == id)?;
        column.get(place.checked_add_signed(by as isize)?).copied()
    }

    fn first(&self, mut id: ObjectId) -> Option<ObjectId> {
        for _ in 0..=self.depth(id) {
            match self.all.get(&id)?.parent {
                Some(parent) => id = parent,
                None => return Some(id),
            }
        }
        None
    }

    fn height(&self, id: ObjectId) -> f32 {
        self.all.get(&id).map_or(0.0, |idea| idea.frame.center().y)
    }

    /// Where each one goes. The first idea of each map stays where it is.
    #[must_use]
    pub fn places(&self) -> Vec<(ObjectId, Rect)> {
        let gap = YuragiCanvas::IDEA_BESIDE;
        // How tall each one is with its branches, from the last ones.
        let mut tall: HashMap<ObjectId, f32> = HashMap::new();
        let total = |tall: &HashMap<ObjectId, f32>, children: &[ObjectId]| {
            let all: f32 = children.iter().filter_map(|id| tall.get(id)).map(|one| one + gap).sum();
            (all - gap).max(0.0)
        };
        for id in self.order.iter().rev() {
            let branches = total(&tall, &self.children(*id, None));
            let own = self.all.get(id).map_or(0.0, |idea| idea.frame.height());
            tall.insert(*id, own.max(branches));
        }
        let mut places: HashMap<ObjectId, Rect> = HashMap::new();
        for id in &self.order {
            let Some(idea) = self.all.get(id) else { continue };
            let frame = *places.entry(*id).or_insert(idea.frame);
            for side in [IdeaSide::Left, IdeaSide::Right] {
                let children = self.children(*id, Some(side));
                let mut top = frame.center().y - total(&tall, &children) / 2.0;
                for child in children {
                    let size = self.all.get(&child).map_or(Vec2::ZERO, |idea| idea.frame.size());
                    let room = tall.get(&child).copied().unwrap_or(size.y);
                    let x = match side {
                        IdeaSide::Left => frame.left() - YuragiCanvas::IDEA_ALONG - size.x,
                        IdeaSide::Right => frame.right() + YuragiCanvas::IDEA_ALONG,
                    };
                    let corner = pos2(x, top + (room - size.y) / 2.0);
                    places.insert(child, Rect::from_min_size(corner, size));
                    top += room + gap;
                }
            }
        }
        self.order.iter().filter_map(|id| Some((*id, *places.get(id)?))).collect()
    }

    /// Puts every map in order.
    pub fn arrange(diagram: &mut Diagram) {
        for (id, place) in Self::of(diagram).places() {
            let Some(shape) = diagram.shape(id) else { continue };
            // The last decimals would be a change that nobody sees.
            if shape.frame.min.distance(place.min) > YuragiCanvas::SAME_PLACE
                && let Some(shape) = diagram.shape_mut(id)
            {
                shape.translate(place.min - shape.frame.min);
            }
        }
    }
}
