use std::collections::HashSet;

use super::super::super::data::models::ObjectId;

/// What is selected, in the order it was chosen.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Selection {
    order: Vec<ObjectId>,
    /// The same, to know soon if one is in.
    all: HashSet<ObjectId>,
}

impl Selection {
    #[must_use]
    pub fn ids(&self) -> &[ObjectId] {
        &self.order
    }

    #[must_use]
    pub fn contains(&self, id: ObjectId) -> bool {
        self.all.contains(&id)
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// The selected object when it is only one.
    #[must_use]
    pub fn single(&self) -> Option<ObjectId> {
        if let [id] = self.order.as_slice() { Some(*id) } else { None }
    }

    pub fn set(&mut self, ids: impl IntoIterator<Item = ObjectId>) {
        self.order = ids.into_iter().collect();
        self.all = self.order.iter().copied().collect();
    }

    pub fn toggle(&mut self, id: ObjectId) {
        if self.all.remove(&id) {
            self.order.retain(|other| *other != id);
        } else {
            self.order.push(id);
            self.all.insert(id);
        }
    }

    pub fn clear(&mut self) {
        self.order.clear();
        self.all.clear();
    }

    pub fn retain(&mut self, keep: impl Fn(ObjectId) -> bool) {
        self.order.retain(|id| keep(*id));
        self.all.retain(|id| keep(*id));
    }
}
