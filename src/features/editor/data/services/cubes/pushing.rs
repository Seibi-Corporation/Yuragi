use super::super::super::models::{Cube, CubeKind, ObjectId, Way};
use super::{Cell, CubeNews, World, beside};

/// The most cubes that a piston moves.
const STRENGTH: usize = 12;

impl World {
    /// The ones in front of it, in order, or nothing when they cannot move.
    fn line(&self, from: Cell, way: Way) -> Option<Vec<ObjectId>> {
        let mut line = Vec::new();
        let mut cell = beside(from, way);
        loop {
            if self.arms.contains_key(&cell) {
                return None;
            }
            let Some(id) = self.cells.get(&cell) else { return Some(line) };
            if !self.is_free(*id) || line.len() == STRENGTH {
                return None;
            }
            line.push(*id);
            cell = beside(cell, way);
        }
    }

    fn is_free(&self, id: ObjectId) -> bool {
        self.living.get(&id).is_some_and(|one| {
            let is_out = one.cube.kind.is_piston() && one.level > 0;
            one.cube.kind != CubeKind::Obsidian && !is_out
        })
    }

    pub(super) fn can_push(&self, id: ObjectId) -> bool {
        self.living.get(&id).is_some_and(|one| self.line(one.cell, one.cube.way).is_some())
    }

    /// A piston goes out, or comes back.
    pub(super) fn push(&mut self, id: ObjectId, is_out: bool) {
        let Some(one) = self.living.get(&id).copied() else { return };
        let (way, front) = (one.cube.way, beside(one.cell, one.cube.way));
        if is_out {
            // Something can have come in its way since.
            let Some(line) = self.line(one.cell, way) else { return };
            for other in line.into_iter().rev() {
                self.carry(other, way);
            }
            self.arms.insert(front, id);
        } else {
            self.arms.remove(&front);
            let pulled = self.cells.get(&beside(front, way)).copied();
            if one.cube.kind == CubeKind::StickyPiston
                && let Some(pulled) = pulled.filter(|other| self.is_free(*other))
            {
                self.carry(pulled, way.back());
            }
        }
        if let Some(one) = self.living.get_mut(&id) {
            one.level = if is_out { Cube::FULL } else { 0 };
        }
        self.news.push(CubeNews::Pushed);
    }

    fn carry(&mut self, id: ObjectId, way: Way) {
        let Some(one) = self.living.get_mut(&id) else { return };
        let was = one.cell;
        one.cell = beside(was, way);
        let now = one.cell;
        if self.cells.get(&was) == Some(&id) {
            self.cells.remove(&was);
        }
        self.cells.insert(now, id);
        self.news.push(CubeNews::Moved(id));
    }
}
