//! The layers of the page, and what cannot be changed.

use super::super::super::data::models::{Diagram, Layer, ObjectId};
use super::EditorState;

/// The name of a layer while it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerDraft {
    pub layer: u32,
    pub name: String,
    pub is_new: bool,
}

impl EditorState {
    /// Where what is new goes: the one that the person chose, while it is there.
    #[must_use]
    pub fn layer(&self) -> u32 {
        let layers = self.diagram.layers();
        let chosen = layers.iter().find(|layer| layer.id == self.layer);
        let chosen = chosen.or_else(|| layers.first());
        chosen.map_or(0, |layer| layer.id)
    }

    pub const fn use_layer(&mut self, layer: u32) {
        self.layer = layer;
    }

    /// A change of the layers, that locks nothing and moves nothing by itself.
    fn change_layers<R>(&mut self, edit: impl FnOnce(&mut Diagram) -> R) -> R {
        self.stop_acting();
        let before = self.diagram.clone();
        let result = edit(&mut self.diagram);
        if self.diagram != before {
            self.history.record(before, None);
            let diagram = &self.diagram;
            self.selection.retain(|id| {
                diagram
                    .shape(id)
                    .map_or_else(|| diagram.contains(id), |shape| !diagram.is_out_of_reach(shape))
            });
            (self.draft, self.points) = (None, None);
        }
        result
    }

    pub fn add_layer(&mut self) {
        self.layer = self.change_layers(Diagram::add_layer);
    }

    pub fn change_layer(&mut self, layer: u32, change: impl FnOnce(&mut Layer)) {
        self.change_layers(|diagram| diagram.change_layer(layer, change));
    }

    pub fn move_layer(&mut self, from: usize, to: usize) {
        self.change_layers(|diagram| diagram.move_layer(from, to));
    }

    pub fn remove_layer(&mut self, layer: u32) {
        self.change_layers(|diagram| diagram.remove_layer(layer));
    }

    /// The selection goes to a layer.
    pub fn take_to_layer(&mut self, layer: u32) {
        let ids = self.selection.ids().to_vec();
        self.change_layers(|diagram| {
            diagram.put_in_layer(&ids, layer);
            // It can be one that is hidden.
            diagram.set_layers(diagram.layers());
        });
    }

    /// Something selected is locked.
    #[must_use]
    pub fn has_locked(&self) -> bool {
        self.selected_shapes().any(|shape| shape.is_locked)
    }

    /// Locks the selection, or lets it go when something in it is locked.
    pub fn turn_lock(&mut self) {
        let is_locked = !self.has_locked();
        let ids = self.selection.ids().to_vec();
        self.change(None, |diagram| {
            for id in ids {
                if let Some(shape) = diagram.shape_mut(id) {
                    shape.is_locked = is_locked;
                }
            }
        });
    }

    /// The ones of these that can change.
    pub(super) fn free(&self, ids: &[ObjectId]) -> Vec<ObjectId> {
        ids.iter().copied().filter(|id| !self.diagram.is_locked(*id)).collect()
    }
}
