use serde::{Deserialize, Serialize};

use super::{Block, BlockKind, Effect, Event, ObjectId, OwnId, Rule};

/// What happens after an event: pieces that go one after the other.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Script {
    pub id: ObjectId,
    /// The object that starts it.
    pub source: ObjectId,
    pub when: Event,
    #[serde(default)]
    pub blocks: Vec<Block>,
}

/// A place between two pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub script: ObjectId,
    /// The piece it is inside of, and if it is in its other part.
    pub within: Option<(ObjectId, bool)>,
    pub index: usize,
}

/// Takes out the pieces that are not wanted, wherever they are. Says if some
/// went out.
fn sift(blocks: &mut Vec<Block>, keep: &mut impl FnMut(&mut Block) -> bool) -> bool {
    let before = blocks.len();
    blocks.retain_mut(|block| keep(block));
    let mut has_changed = blocks.len() < before;
    for block in blocks {
        for list in block.kind.lists_mut() {
            has_changed |= sift(list, keep);
        }
    }
    has_changed
}

fn find_in(blocks: &[Block], id: ObjectId) -> Option<&Block> {
    blocks.iter().find_map(|block| {
        if block.id == id {
            return Some(block);
        }
        block.kind.lists().find_map(|list| find_in(list, id))
    })
}

fn find_mut_in(blocks: &mut [Block], id: ObjectId) -> Option<&mut Block> {
    for block in blocks {
        if block.id == id {
            return Some(block);
        }
        for list in block.kind.lists_mut() {
            if let Some(found) = find_mut_in(list, id) {
                return Some(found);
            }
        }
    }
    None
}

fn take_from(blocks: &mut Vec<Block>, id: ObjectId) -> Option<Block> {
    if let Some(index) = blocks.iter().position(|block| block.id == id) {
        return Some(blocks.remove(index));
    }
    blocks.iter_mut().find_map(|block| block.kind.lists_mut().find_map(|list| take_from(list, id)))
}

impl Script {
    /// The way in which the first files wrote it. `next` gives new numbers.
    #[must_use]
    pub fn from_rule(rule: &Rule, mut next: impl FnMut() -> ObjectId) -> Self {
        let kind = BlockKind::Do { target: rule.target, effect: rule.then };
        let mut block = Block { id: next(), kind };
        if let Some(condition) = rule.only_if {
            let blocks = vec![block];
            let kind = BlockKind::If { condition, blocks, otherwise: None };
            block = Block { id: next(), kind };
        }
        Self { id: rule.id, source: rule.source, when: rule.when, blocks: vec![block] }
    }

    pub fn visit<'a>(&'a self, see: &mut impl FnMut(&'a Block)) {
        self.blocks.iter().for_each(|block| block.visit(see));
    }

    pub fn visit_mut(&mut self, change: &mut impl FnMut(&mut Block)) {
        self.blocks.iter_mut().for_each(|block| block.visit_mut(change));
    }

    #[must_use]
    pub fn find(&self, id: ObjectId) -> Option<&Block> {
        find_in(&self.blocks, id)
    }

    pub fn find_mut(&mut self, id: ObjectId) -> Option<&mut Block> {
        find_mut_in(&mut self.blocks, id)
    }

    pub fn take(&mut self, id: ObjectId) -> Option<Block> {
        take_from(&mut self.blocks, id)
    }

    /// The list of pieces of a place.
    #[must_use]
    pub fn list(&self, slot: Slot) -> Option<&Vec<Block>> {
        let Some((id, is_other)) = slot.within else { return Some(&self.blocks) };
        self.find(id)?.kind.lists().nth(usize::from(is_other))
    }

    /// Puts a piece in a place. Gives it back when there is no such place.
    pub fn put(&mut self, slot: Slot, block: Block) -> Result<(), Block> {
        let list = match slot.within {
            None => Some(&mut self.blocks),
            Some((id, is_other)) => find_mut_in(&mut self.blocks, id)
                .and_then(|holder| holder.kind.lists_mut().nth(usize::from(is_other))),
        };
        let Some(list) = list else { return Err(block) };
        list.insert(slot.index.min(list.len()), block);
        Ok(())
    }

    /// Every place, from the top to the bottom.
    #[must_use]
    pub fn slots(&self) -> Vec<Slot> {
        let mut slots = Vec::new();
        self.slots_of(&self.blocks, None, &mut slots);
        slots
    }

    fn slots_of(&self, list: &[Block], within: Option<(ObjectId, bool)>, slots: &mut Vec<Slot>) {
        slots.push(Slot { script: self.id, within, index: 0 });
        for (index, block) in list.iter().enumerate() {
            for (other, list) in block.kind.lists().enumerate() {
                self.slots_of(list, Some((block.id, other > 0)), slots);
            }
            slots.push(Slot { script: self.id, within, index: index + 1 });
        }
    }

    /// Takes out what speaks of objects that are gone. `false` when nothing is
    /// left of it.
    pub fn without(&mut self, is_gone: impl Fn(ObjectId) -> bool) -> bool {
        if is_gone(self.source) {
            return false;
        }
        let mut keep = |block: &mut Block| !block.kind.objects().into_iter().any(&is_gone);
        let has_lost = sift(&mut self.blocks, &mut keep);
        !(has_lost && self.blocks.is_empty())
    }

    /// The same about other objects, with new numbers. The pieces that speak
    /// of a missing one are left out.
    #[must_use]
    pub fn moved(
        &self,
        find: impl Fn(ObjectId) -> Option<ObjectId>,
        own: impl Fn(OwnId) -> OwnId,
        mut next: impl FnMut() -> ObjectId,
    ) -> Option<Self> {
        let source = find(self.source)?;
        let mut script = Self { id: next(), source, ..self.clone() };
        let has_lost = sift(&mut script.blocks, &mut |block| block.kind.rename(&find));
        script.visit_mut(&mut |block| {
            block.id = next();
            if let BlockKind::Do { effect: Effect::Animate(animation), .. } = &mut block.kind {
                *animation = animation.renumbered(&own);
            }
        });
        (!has_lost || !script.blocks.is_empty()).then_some(script)
    }

    #[must_use]
    pub fn is_right(&self) -> bool {
        let deepest = self.blocks.iter().map(Block::depth).max().unwrap_or_default();
        deepest <= Block::DEEPEST && self.blocks.iter().all(Block::is_right)
    }
}
