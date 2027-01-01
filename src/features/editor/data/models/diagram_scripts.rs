use std::sync::Arc;

use super::{Block, BlockKind, Diagram, Event, ObjectId, Rule, Script, Slot};

/// What the objects do.
impl Diagram {
    #[must_use]
    pub fn scripts(&self) -> &[Script] {
        &self.scripts
    }

    /// The scripts an object starts.
    pub fn scripts_of(&self, source: ObjectId) -> impl Iterator<Item = &Script> {
        self.scripts.iter().filter(move |script| script.source == source)
    }

    /// Adds what a rule says, with a number of its own.
    pub fn add_rule(&mut self, rule: &Rule) -> ObjectId {
        let id = self.next_id();
        let script = Script::from_rule(&Rule { id, ..rule.clone() }, || self.next_id());
        Arc::make_mut(&mut self.scripts).push(script);
        id
    }

    /// Adds an event with nothing under it.
    pub fn add_script(&mut self, source: ObjectId, when: Event) -> ObjectId {
        let id = self.next_id();
        Arc::make_mut(&mut self.scripts).push(Script { id, source, when, blocks: Vec::new() });
        id
    }

    pub fn set_event(&mut self, id: ObjectId, when: Event) {
        let scripts = Arc::make_mut(&mut self.scripts);
        if let Some(script) = scripts.iter_mut().find(|script| script.id == id) {
            script.when = when;
        }
    }

    pub fn remove_script(&mut self, id: ObjectId) {
        Arc::make_mut(&mut self.scripts).retain(|script| script.id != id);
    }

    pub fn block_mut(&mut self, id: ObjectId) -> Option<&mut Block> {
        Arc::make_mut(&mut self.scripts).iter_mut().find_map(|script| script.find_mut(id))
    }

    #[must_use]
    pub fn block(&self, id: ObjectId) -> Option<&Block> {
        self.scripts.iter().find_map(|script| script.find(id))
    }

    /// Changes what has to be changed in all the pieces.
    pub(super) fn change_blocks(&mut self, change: impl Fn(&mut BlockKind)) {
        for script in Arc::make_mut(&mut self.scripts) {
            script.visit_mut(&mut |block| change(&mut block.kind));
        }
    }

    /// Changes a piece. The ones inside are part of its kind.
    pub fn set_block(&mut self, id: ObjectId, kind: BlockKind) {
        let mut scripts = Arc::make_mut(&mut self.scripts).iter_mut();
        if let Some(block) = scripts.find_map(|script| script.find_mut(id)) {
            block.kind = kind;
        }
    }

    pub fn take_block(&mut self, id: ObjectId) -> Option<Block> {
        Arc::make_mut(&mut self.scripts).iter_mut().find_map(|script| script.take(id))
    }

    /// Adds a new piece. `None` when it does not fit there.
    pub fn add_block(&mut self, slot: Slot, kind: BlockKind) -> Option<ObjectId> {
        let mut block = Block { id: self.next_id(), kind };
        block.visit_mut(&mut |block| block.id = self.next_id());
        let id = block.id;
        self.put_block(slot, block).then_some(id)
    }

    /// Takes a piece to another place. The place is one of now, with the piece
    /// still where it was.
    pub fn move_block(&mut self, id: ObjectId, mut slot: Slot) -> bool {
        let mut goes_in_itself = false;
        if let (Some(block), Some((holder, _))) = (self.block(id), slot.within) {
            block.visit(&mut |inside| goes_in_itself |= inside.id == holder);
        }
        if goes_in_itself {
            return false;
        }
        let before = self.scripts.iter().find(|script| script.id == slot.script);
        let list = before.and_then(|script| script.list(slot));
        let own = list.and_then(|list| list.iter().position(|block| block.id == id));
        if own.is_some_and(|own| own < slot.index) {
            slot.index -= 1;
        }
        let kept = Arc::clone(&self.scripts);
        let Some(block) = self.take_block(id) else { return false };
        let is_put = self.put_block(slot, block);
        if !is_put {
            self.scripts = kept;
        }
        is_put
    }

    fn put_block(&mut self, slot: Slot, block: Block) -> bool {
        let kept = Arc::clone(&self.scripts);
        let mut scripts = Arc::make_mut(&mut self.scripts).iter_mut();
        let is_put = scripts
            .find(|script| script.id == slot.script)
            .is_some_and(|script| script.put(slot, block).is_ok() && script.is_right());
        if !is_put {
            self.scripts = kept;
        }
        is_put
    }
}
