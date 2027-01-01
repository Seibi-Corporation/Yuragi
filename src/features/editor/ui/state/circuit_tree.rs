use std::collections::BTreeSet;

use super::super::super::data::models::CircuitGroup;

/// What is seen of the tree of circuits.
#[derive(Debug, Clone)]
pub struct CircuitTree {
    pub search: String,
    open: BTreeSet<CircuitGroup>,
}

impl Default for CircuitTree {
    /// One branch is open, so the person sees what there is.
    fn default() -> Self {
        Self { search: String::new(), open: BTreeSet::from([CircuitGroup::Gates]) }
    }
}

impl CircuitTree {
    /// While something is looked for, all the branches are open.
    #[must_use]
    pub fn is_open(&self, group: CircuitGroup) -> bool {
        !self.search.trim().is_empty() || self.open.contains(&group)
    }

    pub fn turn(&mut self, group: CircuitGroup) {
        if !self.open.remove(&group) {
            self.open.insert(group);
        }
    }
}
