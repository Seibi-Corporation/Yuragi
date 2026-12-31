use super::super::super::data::models::ObjectId;

/// What is selected, in the order it was chosen.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Selection(Vec<ObjectId>);

impl Selection {
    #[must_use]
    pub fn ids(&self) -> &[ObjectId] {
        &self.0
    }

    #[must_use]
    pub fn contains(&self, id: ObjectId) -> bool {
        self.0.contains(&id)
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The selected object when it is only one.
    #[must_use]
    pub fn single(&self) -> Option<ObjectId> {
        if let [id] = self.0.as_slice() { Some(*id) } else { None }
    }

    pub fn set(&mut self, ids: impl IntoIterator<Item = ObjectId>) {
        self.0 = ids.into_iter().collect();
    }

    pub fn toggle(&mut self, id: ObjectId) {
        if self.contains(id) {
            self.0.retain(|other| *other != id);
        } else {
            self.0.push(id);
        }
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn retain(&mut self, keep: impl Fn(ObjectId) -> bool) {
        self.0.retain(|id| keep(*id));
    }
}
