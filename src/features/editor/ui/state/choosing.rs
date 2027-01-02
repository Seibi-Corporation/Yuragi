//! What is selected, one by one or together.

use super::super::super::data::models::ObjectId;
use super::EditorState;

impl EditorState {
    /// Selects a shape and those of its group. Choosing again one of a group
    /// that is selected leaves only that one.
    pub fn choose(&mut self, id: ObjectId) {
        // The parts of a template are there to be changed, one by one.
        if self.diagram.is_open(id) {
            self.select([id]);
            return;
        }
        let group = self.diagram.group_of(id);
        let is_chosen = group.len() > 1
            && group.len() == self.selection.ids().len()
            && group.iter().all(|one| self.selection.contains(*one));
        if is_chosen { self.select([id]) } else { self.select(group) }
    }

    /// Adds a shape and its group to the selection, or takes them out.
    pub fn toggle_selected(&mut self, id: ObjectId) {
        self.history.close_step();
        let is_in = self.selection.contains(id);
        let is_open = self.diagram.is_open(id);
        let all = if is_open { vec![id] } else { self.diagram.group_of(id) };
        for one in all {
            if self.selection.contains(one) == is_in {
                self.selection.toggle(one);
            }
        }
    }

    pub fn select_all(&mut self) {
        let diagram = &self.diagram;
        let all = diagram.shapes().iter().filter(|shape| !diagram.is_out_of_reach(shape));
        let ids: Vec<_> = all.map(|shape| shape.id).collect();
        self.select(ids);
    }
}
