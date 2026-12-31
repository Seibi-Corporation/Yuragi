use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use egui::{Rect, Vec2};

use super::{
    Animation, Background, Connector, ObjectId, OwnAnimation, OwnId, Script, Shape, ShapeKind,
    Shapes,
};
use crate::core::theme::YuragiSwatch;

/// Everything a person has drawn. The last shape is the one on top.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Diagram {
    pub(super) shapes: Shapes,
    connectors: Arc<Vec<Connector>>,
    pub(super) scripts: Arc<Vec<Script>>,
    /// The animations of the person that something here uses.
    pub(super) animations: Arc<BTreeMap<OwnId, OwnAnimation>>,
    last_id: u32,
    pub background: Background,
}

impl Diagram {
    #[must_use]
    pub fn shapes(&self) -> &[Arc<Shape>] {
        self.shapes.as_slice()
    }

    #[must_use]
    pub fn connectors(&self) -> &[Connector] {
        &self.connectors
    }

    #[must_use]
    pub fn shape(&self, id: ObjectId) -> Option<&Shape> {
        self.shapes.get(id)
    }

    pub fn shape_mut(&mut self, id: ObjectId) -> Option<&mut Shape> {
        self.shapes.get_mut(id)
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
        animations: BTreeMap<OwnId, OwnAnimation>,
        shapes: Vec<Shape>,
        connectors: Vec<Connector>,
        scripts: Vec<Script>,
        background: Background,
    ) -> Option<Self> {
        let places: HashSet<_> = shapes.iter().map(|one| one.id).collect();
        let ids = shapes.iter().map(|one| one.id);
        let ids = ids.chain(connectors.iter().map(|one| one.id));
        let mut ids: Vec<_> = ids.collect();
        for script in &scripts {
            ids.push(script.id);
            script.visit(&mut |block| ids.push(block.id));
        }
        let unique: HashSet<_> = ids.iter().collect();
        let last_id = ids.iter().map(|id| id.0).max().unwrap_or_default();
        let is_shape = |id| places.contains(&id);
        let are_joined = connectors
            .iter()
            .all(|one| one.from != one.to && is_shape(one.from) && is_shape(one.to));
        let is_known =
            |animation: &Animation| animation.own().is_none_or(|own| animations.contains_key(&own));
        let mut have_objects = true;
        for script in &scripts {
            have_objects &= is_shape(script.source) && script.is_right();
            script.visit(&mut |block| {
                have_objects &= block.kind.objects().into_iter().all(is_shape);
                have_objects &= block.kind.animation().is_none_or(is_known);
            });
        }
        let are_known = shapes.iter().filter_map(|shape| shape.entrance.as_ref()).all(is_known)
            && animations.values().all(OwnAnimation::is_right);
        let fits = are_known
            && unique.len() == ids.len()
            && are_joined
            && have_objects
            && last_id < u32::MAX;
        fits.then(|| Self {
            shapes: shapes.into_iter().collect(),
            connectors: Arc::new(connectors),
            scripts: Arc::new(scripts),
            animations: Arc::new(animations),
            last_id,
            background,
        })
    }

    /// The box around every shape, or `None` when there are none.
    #[must_use]
    pub fn bounds(&self) -> Option<Rect> {
        self.shapes.iter().map(|shape| shape.frame).reduce(Rect::union)
    }

    pub fn add(&mut self, kind: ShapeKind, frame: Rect, swatch: YuragiSwatch) -> ObjectId {
        let id = self.next_id();
        self.shapes.push(Shape {
            id,
            kind,
            frame,
            text: String::new(),
            swatch,
            group: None,
            level: 0.0,
            entrance: None,
            picture: None,
        });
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
        Arc::make_mut(&mut self.connectors).push(Connector { id, from, to });
        Some(id)
    }

    /// Takes objects out, and the connectors and rules that would be left
    /// loose.
    pub fn remove(&mut self, ids: &[ObjectId]) {
        let ids: HashSet<_> = ids.iter().copied().collect();
        self.shapes.retain(|shape| !ids.contains(&shape.id));
        Arc::make_mut(&mut self.connectors)
            .retain(|one| ![one.id, one.from, one.to].iter().any(|id| ids.contains(id)));
        Arc::make_mut(&mut self.scripts)
            .retain_mut(|script| script.without(|id| ids.contains(&id)));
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
        for id in ids {
            if let Some(shape) = self.shapes.get_mut(*id) {
                shape.group = group;
            }
        }
    }

    /// Adds a copy of a shape in its same place.
    pub fn copy_of(&mut self, shape: &Shape) -> ObjectId {
        let id = self.next_id();
        self.shapes.push(Shape { id, ..shape.clone() });
        id
    }

    /// Adds a copy of everything another diagram has, moved. Returns the new
    /// shapes; its groups are kept, apart from the ones that are here.
    pub fn insert(&mut self, other: &Self, by: Vec2) -> Vec<ObjectId> {
        let last = self.shapes.iter().filter_map(|shape| shape.group).max().unwrap_or_default();
        let mut own = HashMap::new();
        for (id, animation) in other.animations.iter() {
            own.insert(*id, self.own_like(animation));
        }
        let new_own = |id: OwnId| own.get(&id).copied().unwrap_or(id);
        let mut new_ids = HashMap::new();
        for shape in other.shapes.iter() {
            let id = self.next_id();
            new_ids.insert(shape.id, id);
            self.shapes.push(Shape {
                id,
                frame: shape.frame.translate(by),
                group: shape.group.map(|group| group + last),
                entrance: shape.entrance.map(|entrance| entrance.renumbered(new_own)),
                ..shape.clone()
            });
        }
        for one in other.connectors.iter() {
            if let (Some(from), Some(to)) = (new_ids.get(&one.from), new_ids.get(&one.to)) {
                // They were right there, so they are right here.
                let id = self.next_id();
                let connector = Connector { id, from: *from, to: *to };
                Arc::make_mut(&mut self.connectors).push(connector);
            }
        }
        for script in other.scripts.iter() {
            let find = |id| new_ids.get(&id).copied();
            let moved = script.moved(find, new_own, || self.next_id());
            Arc::make_mut(&mut self.scripts).extend(moved);
        }
        other.shapes.iter().filter_map(|shape| new_ids.get(&shape.id).copied()).collect()
    }

    /// Only these objects, and the connectors between them.
    #[must_use]
    pub fn only(&self, ids: &[ObjectId]) -> Self {
        let mut part = self.clone();
        let ids: HashSet<_> = ids.iter().collect();
        let all = self.shapes.iter().map(|shape| shape.id);
        let rest: Vec<_> = all.filter(|id| !ids.contains(id)).collect();
        part.remove(&rest);
        part.forget_unused();
        part
    }

    pub fn bring_to_front(&mut self, ids: &[ObjectId]) {
        let ids: HashSet<_> = ids.iter().collect();
        // The sort keeps the order among those that move, and among the rest.
        self.shapes.sort_by_key(|shape| ids.contains(&shape.id));
    }

    pub fn send_to_back(&mut self, ids: &[ObjectId]) {
        let ids: HashSet<_> = ids.iter().collect();
        self.shapes.sort_by_key(|shape| !ids.contains(&shape.id));
    }

    pub(super) const fn next_id(&mut self) -> ObjectId {
        self.last_id += 1;
        ObjectId(self.last_id)
    }
}
