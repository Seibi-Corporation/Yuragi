use egui::Rect;

use super::{Connector, ObjectId, Shape, ShapeKind};
use crate::core::theme::YuragiSwatch;

/// Everything a person has drawn. The last shape is the one on top.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Diagram {
    shapes: Vec<Shape>,
    connectors: Vec<Connector>,
    last_id: u32,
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

    /// The box around every shape, or `None` when there are none.
    #[must_use]
    pub fn bounds(&self) -> Option<Rect> {
        self.shapes.iter().map(|shape| shape.frame).reduce(Rect::union)
    }

    pub fn add(&mut self, kind: ShapeKind, frame: Rect, swatch: YuragiSwatch) -> ObjectId {
        let id = self.next_id();
        self.shapes.push(Shape { id, kind, frame, text: String::new(), swatch });
        id
    }

    /// Adds a copy of a shape, on top and with its own number.
    pub fn add_copy(&mut self, shape: &Shape) -> ObjectId {
        let id = self.next_id();
        self.shapes.push(Shape { id, ..shape.clone() });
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
