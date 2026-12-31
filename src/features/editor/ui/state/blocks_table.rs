use egui::Vec2;

use super::super::super::data::models::{BlockKind, Event, ObjectId, Slot};
use super::EditorState;

/// The panel where the pieces are put together.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BlocksTable {
    pub is_open: bool,
    /// The piece or the event that the next one goes after.
    pub chosen: Option<ObjectId>,
    /// The chosen one is new, and has to come into view.
    pub is_new: bool,
    pub dragged: Option<Dragged>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dragged {
    pub piece: Piece,
    /// From its corner to the pointer.
    pub grab: Vec2,
}

/// What can be dragged.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    Event(Event),
    New(BlockKind),
    /// One that is already in a script.
    Placed(ObjectId),
}

impl EditorState {
    #[must_use]
    pub const fn blocks(&self) -> &BlocksTable {
        &self.blocks
    }

    pub const fn blocks_mut(&mut self) -> &mut BlocksTable {
        &mut self.blocks
    }

    pub fn toggle_blocks(&mut self) {
        self.blocks = BlocksTable { is_open: !self.blocks.is_open, ..BlocksTable::default() };
    }

    /// Puts a piece in its place. Without one it goes after the chosen one.
    pub fn place(&mut self, source: ObjectId, piece: Piece, slot: Option<Slot>) {
        let placed = match piece {
            Piece::Event(event) => Some(self.add_script(source, event)),
            Piece::New(kind) => {
                let slot = slot.unwrap_or_else(|| self.last_slot(source));
                self.add_block(slot, kind)
            }
            Piece::Placed(id) => slot.filter(|slot| self.move_block(id, *slot)).map(|_| id),
        };
        if placed.is_some() {
            self.blocks.chosen = placed;
            self.blocks.is_new = true;
        }
    }

    /// After the chosen piece, or at the end of the last event. An object with
    /// no event gets the first one there is.
    fn last_slot(&mut self, source: ObjectId) -> Slot {
        let chosen = self.blocks.chosen;
        for script in self.diagram.scripts_of(source) {
            if chosen == Some(script.id) {
                return Slot { script: script.id, within: None, index: 0 };
            }
            let after = script.slots().into_iter().find(|slot| {
                let before = slot.index.checked_sub(1);
                let list = script.list(*slot);
                let block = before.and_then(|index| list.and_then(|list| list.get(index)));
                block.is_some_and(|block| Some(block.id) == chosen)
            });
            if let Some(slot) = after {
                return slot;
            }
        }
        let last = self.diagram.scripts_of(source).last();
        let last = last.map(|script| (script.id, script.blocks.len()));
        let (script, index) = last.unwrap_or_else(|| (self.add_script(source, Event::Pressed), 0));
        Slot { script, within: None, index }
    }

    /// Takes a piece to the place before or after, going into the pieces that
    /// hold others and out of them.
    pub fn step_block(&mut self, id: ObjectId, is_down: bool) {
        let scripts = self.diagram.scripts();
        let Some(script) = scripts.iter().find(|script| script.find(id).is_some()) else { return };
        let slots = script.slots();
        // Its own two places leave it where it is.
        let own: Vec<_> = slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| {
                script.list(**slot).is_some_and(|list| {
                    let is_it = |index: Option<usize>| {
                        index.and_then(|index| list.get(index)).is_some_and(|one| one.id == id)
                    };
                    is_it(Some(slot.index)) || is_it(slot.index.checked_sub(1))
                })
            })
            .map(|(place, _)| place)
            .collect();
        let (Some(first), Some(last)) = (own.first(), own.last()) else { return };
        let next = if is_down { last.checked_add(1) } else { first.checked_sub(1) };
        if let Some(slot) = next.and_then(|next| slots.get(next)).copied() {
            self.move_block(id, slot);
        }
    }

    pub fn copy_block(&mut self, id: ObjectId) {
        let Some(kind) = self.diagram.block(id).map(|block| block.kind.clone()) else { return };
        self.blocks.chosen = Some(id);
        let scripts = self.diagram.scripts();
        let source = scripts.iter().find(|script| script.find(id).is_some());
        if let Some(source) = source.map(|script| script.source) {
            self.place(source, Piece::New(kind), None);
        }
    }
}
