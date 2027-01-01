use super::{Connector, Diagram, ObjectId};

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

    /// Puts shapes beside another one, in its group or in a new one.
    pub fn group_with(&mut self, id: ObjectId, others: &[ObjectId]) {
        if let Some(group) = self.shape(id).and_then(|shape| shape.group) {
            self.set_group(others, Some(group));
        } else {
            self.group(&[&[id], others].concat());
        }
    }

    pub fn ungroup(&mut self, ids: &[ObjectId]) {
        self.set_group(ids, None);
    }

    /// A copy of some parts of a widget is one more of its parts, with the same
    /// lines to the others. `new` are the copies, in the order of `copied`.
    pub fn join_widget(&mut self, copied: &Self, new: &[ObjectId]) {
        let was: Vec<_> = copied.shapes().iter().map(|shape| shape.id).collect();
        let here = |id: &ObjectId| self.shape(*id).and_then(|shape| shape.group);
        let Some(group) = was.first().and_then(here) else { return };
        let is_part = was.iter().all(|id| here(id) == Some(group));
        let all = was.first().map(|id| self.group_of(*id)).unwrap_or_default();
        // A whole widget is another one.
        if !is_part || all.len() <= was.len() {
            return;
        }
        self.set_group(new, Some(group));
        self.forget_walks(new);
        let copy = |id| was.iter().position(|one| *one == id).and_then(|at| new.get(at)).copied();
        let lines: Vec<_> = self
            .connectors()
            .iter()
            .filter_map(|one| {
                let (from, to) = match (copy(one.from), copy(one.to)) {
                    (Some(from), None) if all.contains(&one.to) => (from, one.to),
                    (None, Some(to)) if all.contains(&one.from) => (one.from, to),
                    _ => return None,
                };
                Some(Connector { from, to, ..one.clone() })
            })
            .collect();
        for line in lines {
            self.join(line);
        }
    }

    fn set_group(&mut self, ids: &[ObjectId], group: Option<u32>) {
        for id in ids {
            if let Some(shape) = self.shapes.get_mut(*id) {
                shape.group = group;
            }
        }
    }
}
