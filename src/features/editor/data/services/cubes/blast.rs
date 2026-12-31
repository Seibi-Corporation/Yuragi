use super::super::super::models::{CubeKind, ObjectId};
use super::{Cell, CubeNews, World, beside};

/// How far it reaches, in cells, by itself times itself.
const REACH: i32 = 5;
/// How long the ones that are near still take, in tenths of a second.
const SOON: u64 = 5;

impl World {
    /// It takes with it all that is near. The other ones that explode only
    /// start to burn faster.
    pub(super) fn explode(&mut self, id: ObjectId) {
        let Some(one) = self.living.get(&id).copied() else { return };
        self.news.push(CubeNews::Exploded(id));
        self.take_out(id);
        let is_near = |cell: Cell| {
            let [x, y] = [cell[0] - one.cell[0], cell[1] - one.cell[1]];
            x * x + y * y <= REACH
        };
        let near: Vec<_> = self
            .living
            .iter()
            .filter(|(_, other)| is_near(other.cell) && other.cube.kind != CubeKind::Obsidian)
            .map(|(id, other)| (*id, other.cube.kind))
            .collect();
        for (other, kind) in near {
            if kind == CubeKind::Bomb {
                let soon = self.now + SOON;
                if let Some(bomb) = self.living.get_mut(&other) {
                    let wakes = bomb.wakes.map_or(soon, |(when, _)| when.min(soon));
                    bomb.wakes = Some((wakes, 0));
                }
            } else {
                self.news.push(CubeNews::Broken(other));
                self.take_out(other);
            }
        }
    }

    fn take_out(&mut self, id: ObjectId) {
        let Some(one) = self.living.remove(&id) else { return };
        if self.cells.get(&one.cell) == Some(&id) {
            self.cells.remove(&one.cell);
        }
        if one.cube.kind.is_piston() && one.level > 0 {
            self.arms.remove(&beside(one.cell, one.cube.way));
        }
    }
}
