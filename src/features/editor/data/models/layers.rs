//! The sheets of a page, one over the other. A hidden one takes its things out of
//! the diagram until it is seen again, so nobody has to ask if something is there.

use std::collections::HashSet;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::{Connector, Diagram, ObjectId, Script, Shape};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Layer {
    pub id: u32,
    /// Empty until the person gives it one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_hidden: bool,
    /// Its things are seen, and nothing touches them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_locked: bool,
}

/// What the hidden layers have.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stash {
    shapes: Vec<Shape>,
    connectors: Vec<Connector>,
    scripts: Vec<Script>,
}

impl Diagram {
    /// From the bottom to the top. There is always one.
    #[must_use]
    pub fn layers(&self) -> Vec<Layer> {
        if self.layers.is_empty() { vec![Layer::default()] } else { self.layers.to_vec() }
    }

    /// The place of the layer of a shape. One that is not known is the first.
    fn layer_place(&self, layer: u32) -> usize {
        self.layers.iter().position(|one| one.id == layer).unwrap_or_default()
    }

    fn layer_of(&self, shape: &Shape) -> Option<&Layer> {
        self.layers.get(self.layer_place(shape.layer))
    }

    /// Nobody can take it with the pointer: its whole layer is locked.
    #[must_use]
    pub fn is_out_of_reach(&self, shape: &Shape) -> bool {
        self.layer_of(shape).is_some_and(|layer| layer.is_locked)
    }

    /// It stays as it is, by itself or with its layer.
    #[must_use]
    pub fn is_locked(&self, id: ObjectId) -> bool {
        self.shape(id).is_some_and(|shape| shape.is_locked || self.is_out_of_reach(shape))
    }

    /// How many things are in a layer, seen or not.
    #[must_use]
    pub fn count_in(&self, layer: u32) -> usize {
        let place = self.layer_place(layer);
        let all = self.shapes.iter().chain(&self.hidden.shapes);
        all.filter(|shape| self.layer_place(shape.layer) == place).count()
    }

    /// The largest number of a group, also where it is not seen.
    pub(super) fn last_group(&self) -> Option<u32> {
        self.shapes.iter().chain(&self.hidden.shapes).filter_map(|shape| shape.group).max()
    }

    /// One more over the others. Returns its number.
    pub fn add_layer(&mut self) -> u32 {
        let mut layers = self.layers();
        let id = layers.iter().map(|layer| layer.id).max().unwrap_or_default() + 1;
        layers.push(Layer { id, ..Layer::default() });
        self.set_layers(layers);
        id
    }

    /// Changes the name of one, or if it is seen or locked.
    pub fn change_layer(&mut self, id: u32, change: impl FnOnce(&mut Layer)) {
        let mut layers = self.layers();
        if let Some(layer) = layers.iter_mut().find(|layer| layer.id == id) {
            change(layer);
        }
        self.set_layers(layers);
    }

    /// Takes a layer to another place.
    pub fn move_layer(&mut self, from: usize, to: usize) {
        let mut layers = self.layers();
        if from < layers.len() && to < layers.len() {
            let layer = layers.remove(from);
            layers.insert(to, layer);
            self.set_layers(layers);
        }
    }

    /// Takes a layer out. Its things go to the one under it, or over it.
    pub fn remove_layer(&mut self, id: u32) {
        let mut layers = self.layers();
        let Some(place) = layers.iter().position(|layer| layer.id == id) else { return };
        if layers.len() < 2 {
            return;
        }
        // All of them out, to find each one.
        self.bring_hidden();
        layers.remove(place);
        let Some(next) = layers.get(place.saturating_sub(1)).map(|layer| layer.id) else { return };
        let moved = self.shapes.iter().filter(|shape| self.layer_place(shape.layer) == place);
        let moved: Vec<_> = moved.map(|shape| shape.id).collect();
        self.put_in_layer(&moved, next);
        self.set_layers(layers);
    }

    pub fn put_in_layer(&mut self, ids: &[ObjectId], layer: u32) {
        for id in ids {
            if let Some(shape) = self.shapes.get_mut(*id) {
                shape.layer = layer;
            }
        }
        self.sort_layers();
    }

    /// All of them at once, as a file has them.
    pub fn set_layers(&mut self, layers: Vec<Layer>) {
        self.bring_hidden();
        // Only one, as it came, says nothing.
        let is_plain = matches!(layers.as_slice(), [layer] if *layer == Layer::default());
        self.layers = if is_plain { Arc::default() } else { Arc::new(layers) };
        self.sort_layers();
        self.put_hidden_away();
    }

    /// What is in a layer never goes over what is in the next one. Inside of
    /// each, the order stays.
    pub fn sort_layers(&mut self) {
        if self.layers.len() < 2 {
            return;
        }
        let places: Vec<_> = self.layers.iter().map(|layer| layer.id).collect();
        let place = |shape: &Shape| {
            places.iter().position(|layer| *layer == shape.layer).unwrap_or_default()
        };
        if !self.shapes.iter().is_sorted_by_key(place) {
            self.shapes.sort_by_key(place);
        }
    }

    /// Everything, with what is hidden in its place: for a file.
    #[must_use]
    pub fn whole(&self) -> Self {
        let mut whole = self.clone();
        whole.bring_hidden();
        whole.sort_layers();
        whole
    }

    fn bring_hidden(&mut self) {
        if *self.hidden == Stash::default() {
            return;
        }
        let stash = std::mem::take(&mut self.hidden);
        stash.shapes.iter().for_each(|shape| self.shapes.push(shape.clone()));
        let connectors = Arc::make_mut(&mut self.connectors);
        connectors.extend(stash.connectors.iter().cloned());
        connectors.sort_by_key(|one| one.id);
        Arc::make_mut(&mut self.scripts).extend(stash.scripts.iter().cloned());
    }

    fn put_hidden_away(&mut self) {
        if !self.layers.iter().any(|layer| layer.is_hidden) {
            return;
        }
        let is_hidden = |shape: &&Shape| self.layer_of(shape).is_some_and(|layer| layer.is_hidden);
        let shapes: Vec<_> = self.shapes.iter().filter(is_hidden).cloned().collect();
        let ids: HashSet<_> = shapes.iter().map(|shape| shape.id).collect();
        self.shapes.retain(|shape| !ids.contains(&shape.id));
        let (connectors, seen) = self
            .connectors
            .iter()
            .cloned()
            .partition(|one| ids.contains(&one.from) || ids.contains(&one.to));
        self.connectors = Arc::new(seen);
        let (scripts, seen) =
            self.scripts.iter().cloned().partition(|script| ids.contains(&script.source));
        self.scripts = Arc::new(seen);
        self.hidden = Arc::new(Stash { shapes, connectors, scripts });
    }

    /// After a change: what is new goes to the layer in use, and what was locked
    /// before stays as it was.
    pub fn settle(&mut self, before: &Self, layer: u32) {
        if !self.layers.is_empty() {
            let new = |shape: &&Shape| shape.layer == 0 && before.shape(shape.id).is_none();
            let ids: Vec<_> = self.shapes.iter().filter(new).map(|shape| shape.id).collect();
            if layer != 0 && !ids.is_empty() {
                self.put_in_layer(&ids, layer);
            }
        }
        let locked = before.shapes.iter().filter(|shape| before.is_locked(shape.id));
        let locked: Vec<_> = locked.cloned().collect();
        for shape in locked {
            match self.shape(shape.id) {
                // One that was let go can change.
                Some(now) if *now == shape || !self.is_locked(shape.id) => {}
                Some(_) => {
                    if let Some(now) = self.shapes.get_mut(shape.id) {
                        *now = shape;
                    }
                }
                None => {
                    *self = before.clone();
                    return;
                }
            }
        }
        self.sort_layers();
    }
}
