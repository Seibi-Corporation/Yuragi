//! What can be changed in a connector.

use super::super::super::data::models::{Connector, ConnectorLook, ObjectId};
use super::{Change, EditorState};

impl EditorState {
    /// The selected connector when only it is.
    #[must_use]
    pub fn single_connector(&self) -> Option<&Connector> {
        let id = self.selection.single()?;
        self.diagram.connectors().iter().find(|one| one.id == id)
    }

    /// Joins two shapes with a look, also when they are joined already.
    pub fn join(&mut self, one: Connector) -> Option<ObjectId> {
        self.change(None, |diagram| diagram.join(one))
    }

    pub fn set_look(&mut self, id: ObjectId, look: ConnectorLook) {
        self.change(Some(Change::Look(id)), |diagram| {
            if let Some(one) = diagram.connector_mut(id) {
                one.look = look;
            }
        });
    }

    /// It goes the other way, with what each end had.
    pub fn turn_connector(&mut self, id: ObjectId) {
        self.change(None, |diagram| {
            if let Some(one) = diagram.connector_mut(id) {
                let [_, end] = one.tips();
                // Without a look of its own, the usual arrow is on the other end.
                if !one.look.is_usual() {
                    one.look = one.look.turned(end);
                }
                std::mem::swap(&mut one.from, &mut one.to);
                std::mem::swap(&mut one.from_pin, &mut one.to_pin);
            }
        });
    }
}
