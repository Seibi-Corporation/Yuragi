use std::collections::{BTreeSet, HashMap};

use egui::{Rect, Vec2};

use super::{Background, Connector, ObjectId, Shape, ShapeKind};
use crate::core::theme::YuragiSwatch;

/// Everything a person has drawn. The last shape is the one on top.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Diagram {
    shapes: Vec<Shape>,
    connectors: Vec<Connector>,
    last_id: u32,
    pub background: Background,
}

impl Diagram {
    #[must_use]
    pub fn shapes(&self) -> &[Shape] {
        &self.shapes
    }

    #[must_use]
    pub fn connectors(&self) -> &[Connector] {
        &self.connectors
    }

    #[must_use]
    pub fn shape(&self, id: ObjectId) -> Option<&Shape> {
        self.shapes.iter().find(|shape| shape.id == id)
    }

    pub fn shape_mut(&mut self, id: ObjectId) -> Option<&mut Shape> {
        self.shapes.iter_mut().find(|shape| shape.id == id)
    }

    #[must_use]
    pub fn connector(&self, id: ObjectId) -> Option<&Connector> {
        self.connectors.iter().find(|connector| connector.id == id)
    }

    #[must_use]
    pub fn contains(&self, id: ObjectId) -> bool {
        self.shape(id).is_some() || self.connector(id).is_some()
    }

    /// Puts together what a file has. `None` when it does not fit: a repeated
    /// number, or a connector with a missing end.
    #[must_use]
    pub fn from_parts(
        shapes: Vec<Shape>,
        connectors: Vec<Connector>,
        background: Background,
    ) -> Option<Self> {
        let ids: Vec<_> =
            shapes.iter().map(|one| one.id).chain(connectors.iter().map(|one| one.id)).collect();
        let unique: BTreeSet<_> = ids.iter().collect();
        let last_id = ids.iter().map(|id| id.0).max().unwrap_or_default();
        let is_shape = |id| shapes.iter().any(|shape| shape.id == id);
        let are_joined = connectors
            .iter()
            .all(|one| one.from != one.to && is_shape(one.from) && is_shape(one.to));
        let fits = unique.len() == ids.len() && are_joined && last_id < u32::MAX;
        fits.then_some(Self { shapes, connectors, last_id, background })
    }

    /// The box around every shape, or `None` when there are none.
    #[must_use]
    pub fn bounds(&self) -> Option<Rect> {
        self.shapes.iter().map(|shape| shape.frame).reduce(Rect::union)
    }

    pub fn add(&mut self, kind: ShapeKind, frame: Rect, swatch: YuragiSwatch) -> ObjectId {
        let id = self.next_id();
        self.shapes.push(Shape { id, kind, frame, text: String::new(), swatch, group: None });
        id
    }

    /// `None` when it would join a shape with itself, repeat a connector or
    /// touch a shape that is not here.
    pub fn connect(&mut self, from: ObjectId, to: ObjectId) -> Option<ObjectId> {
        let repeated = self.connectors.iter().any(|one| one.from == from && one.to == to);
        let both_exist = self.shape(from).is_some() && self.shape(to).is_some();
        if from == to || repeated || !both_exist {
            return None;
        }
        let id = self.next_id();
        self.connectors.push(Connector { id, from, to });
        Some(id)
    }

    /// Takes objects out, and the connectors that would be left loose.
    pub fn remove(&mut self, ids: &[ObjectId]) {
        self.shapes.retain(|shape| !ids.contains(&shape.id));
        self.connectors.retain(|one| ![one.id, one.from, one.to].iter().any(|id| ids.contains(id)));
    }

    /// The shapes that move with this one, and itself.
    #[must_use]
    pub fn group_of(&self, id: ObjectId) -> Vec<ObjectId> {
        let group = self.shape(id).and_then(|shape| shape.group);
        if group.is_none() {
            return vec![id];
        }
        let same = self.shapes.iter().filter(|shape| shape.group == group);
        same.map(|shape| shape.id).collect()
    }

    /// Makes them move as one, out of any group they were in.
    pub fn group(&mut self, ids: &[ObjectId]) {
        let last = self.shapes.iter().filter_map(|shape| shape.group).max();
        self.set_group(ids, Some(last.unwrap_or_default() + 1));
    }

    pub fn ungroup(&mut self, ids: &[ObjectId]) {
        self.set_group(ids, None);
    }

    fn set_group(&mut self, ids: &[ObjectId], group: Option<u32>) {
        for shape in &mut self.shapes {
            if ids.contains(&shape.id) {
                shape.group = group;
            }
        }
    }

    /// Adds a copy of everything another diagram has, moved. Returns the new
    /// shapes; its groups are kept, apart from the ones that are here.
    pub fn insert(&mut self, other: &Self, by: Vec2) -> Vec<ObjectId> {
        let last = self.shapes.iter().filter_map(|shape| shape.group).max().unwrap_or_default();
        let mut new_ids = HashMap::new();
        for shape in &other.shapes {
            let id = self.next_id();
            new_ids.insert(shape.id, id);
            self.shapes.push(Shape {
                id,
                frame: shape.frame.translate(by),
                group: shape.group.map(|group| group + last),
                ..shape.clone()
            });
        }
        for one in &other.connectors {
            if let (Some(from), Some(to)) = (new_ids.get(&one.from), new_ids.get(&one.to)) {
                self.connect(*from, *to);
            }
        }
        other.shapes.iter().filter_map(|shape| new_ids.get(&shape.id).copied()).collect()
    }

    /// Only these objects, and the connectors between them.
    #[must_use]
    pub fn only(&self, ids: &[ObjectId]) -> Self {
        let mut part = self.clone();
        let rest: Vec<_> =
            self.shapes.iter().map(|shape| shape.id).filter(|id| !ids.contains(id)).collect();
        part.remove(&rest);
        part
    }

    pub fn bring_to_front(&mut self, ids: &[ObjectId]) {
        // The sort keeps the order among those that move, and among the rest.
        self.shapes.sort_by_key(|shape| ids.contains(&shape.id));
    }

    pub fn send_to_back(&mut self, ids: &[ObjectId]) {
        self.shapes.sort_by_key(|shape| !ids.contains(&shape.id));
    }

    const fn next_id(&mut self) -> ObjectId {
        self.last_id += 1;
        ObjectId(self.last_id)
    }
}
