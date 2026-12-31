use super::{Diagram, ObjectId};

/// The shapes that move as one.
impl Diagram {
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
}
