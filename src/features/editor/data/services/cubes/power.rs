use std::collections::{BTreeMap, BinaryHeap};

use super::super::super::models::{Cube, CubeKind, ObjectId, Way};
use super::{Cell, Living, World, beside};

/// What a cube gives to the one on a side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Given {
    level: u8,
    /// It comes from a source, and a block that takes it feeds the dust too.
    is_strong: bool,
}

impl World {
    /// Takes the energy everywhere it goes at once: the blocks and the dust.
    pub(super) fn settle(&mut self) {
        // First the blocks that a source touches.
        let strong = self.blocks(|given| given.is_strong);
        self.put_blocks(&strong, true);
        self.spread();
        // Then the ones that only the dust touches.
        let all = self.blocks(|_| true);
        self.put_blocks(&all, false);
    }

    fn blocks(&self, counts: impl Fn(Given) -> bool) -> BTreeMap<ObjectId, u8> {
        let solid = self.living.iter().filter(|(_, one)| one.cube.kind.is_solid());
        solid
            .map(|(id, one)| {
                let given = Way::ALL.into_iter().filter_map(|way| self.given(one.cell, way));
                let given = given.filter(|given| counts(*given)).map(|given| given.level);
                let own = if self.outside.contains(id) { Cube::FULL } else { 0 };
                (*id, given.max().unwrap_or(0).max(own))
            })
            .collect()
    }

    fn put_blocks(&mut self, levels: &BTreeMap<ObjectId, u8>, is_strong: bool) {
        for (id, level) in levels {
            let Some(one) = self.living.get_mut(id) else { continue };
            if is_strong {
                (one.level, one.is_strong) = (*level, *level > 0);
            } else if !one.is_strong {
                one.level = *level;
            }
        }
    }

    /// The dust, from the strongest to the weakest: each cell only once.
    fn spread(&mut self) {
        let mut waiting = BinaryHeap::new();
        let dust = |one: &Living| one.cube.kind == CubeKind::Dust;
        let ids: Vec<_> = self
            .living
            .iter()
            .filter(|(_, one)| dust(one))
            .map(|(id, one)| (*id, one.cell))
            .collect();
        for (id, cell) in &ids {
            let given = Way::ALL.into_iter().filter_map(|way| self.given(*cell, way));
            let own = if self.outside.contains(id) { Cube::FULL } else { 0 };
            waiting.push((given.map(|given| given.level).max().unwrap_or(0).max(own), *cell));
        }
        for (id, _) in &ids {
            if let Some(one) = self.living.get_mut(id) {
                one.level = 0;
            }
        }
        while let Some((level, cell)) = waiting.pop() {
            let Some(id) = self.cells.get(&cell) else { continue };
            let Some(one) = self.living.get_mut(id).filter(|one| dust(one)) else { continue };
            if level <= one.level {
                continue;
            }
            one.level = level;
            waiting.extend(Way::ALL.map(|way| (level - 1, beside(cell, way))));
        }
    }

    /// What comes to a cell from the one on this side. The dust does not count
    /// for the dust, nor a block for a block.
    fn given(&self, cell: Cell, way: Way) -> Option<Given> {
        let one = self.at(cell)?;
        let from = self.at(beside(cell, way))?;
        let given = self.gives(from, way.back());
        let (taker, giver) = (one.cube.kind, from.cube.kind);
        let is_dust = taker == CubeKind::Dust;
        let is_same = (is_dust && giver == taker) || (taker.is_solid() && giver.is_solid());
        // A block that has its energy from the dust does not give it back.
        let is_back = is_dust && giver.is_solid() && !given.is_strong;
        (!is_same && !is_back).then_some(given)
    }

    /// What a cube gives to this side of it.
    fn gives(&self, one: &Living, side: Way) -> Given {
        let level = one.level;
        let strong = |level| Given { level, is_strong: true };
        match one.cube.kind {
            CubeKind::Lever | CubeKind::StoneButton | CubeKind::WoodButton | CubeKind::Plate => {
                strong(level)
            }
            // What holds it does not get its light.
            CubeKind::Torch if side != one.cube.way.back() => strong(level),
            CubeKind::Repeater | CubeKind::Comparator if side == one.cube.way => strong(level),
            CubeKind::Observer if side == one.cube.way.back() => strong(level),
            CubeKind::Core | CubeKind::Dust => Given { level, is_strong: false },
            kind if kind.is_solid() => Given { level, is_strong: one.is_strong },
            _ => Given::default(),
        }
    }

    /// What comes from one side of a cube.
    pub(super) fn given_by(&self, cell: Cell, way: Way) -> u8 {
        self.given(cell, way).map_or(0, |given| given.level)
    }

    /// The most that comes to it from any side but one.
    pub(super) fn fed(&self, id: ObjectId, except: Option<Way>) -> u8 {
        if self.outside.contains(&id) {
            return Cube::FULL;
        }
        let Some(one) = self.living.get(&id) else { return 0 };
        let sides = Way::ALL.into_iter().filter(|way| Some(*way) != except);
        sides.map(|way| self.given_by(one.cell, way)).max().unwrap_or(0)
    }
}
