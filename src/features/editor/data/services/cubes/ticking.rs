use super::super::super::models::{Cube, CubeKind, ObjectId, Way};
use super::{CubeNews, World, beside};

/// How long things take, in tenths of a second.
const STONE_BUTTON: u64 = 10;
const WOOD_BUTTON: u64 = 15;
const PLATE: u64 = 5;
const LAMP: u64 = 2;
const PULSE: u64 = 2;
const FUSE: u64 = 40;

impl World {
    /// What it has before anything happens.
    pub(super) const fn first_level(cube: Cube, level: u8) -> u8 {
        match cube.kind {
            CubeKind::Lever | CubeKind::Door => level,
            CubeKind::Core | CubeKind::Torch => Cube::FULL,
            _ => 0,
        }
    }

    /// Lets a tenth of a second go on.
    pub fn tick(&mut self) {
        self.now += 1;
        let due: Vec<_> = self
            .living
            .iter()
            .filter_map(|(id, one)| {
                one.wakes.filter(|(when, _)| *when <= self.now).map(|(_, level)| (*id, level))
            })
            .collect();
        for (id, level) in due {
            let Some(one) = self.living.get_mut(&id) else { continue };
            one.wakes = None;
            match one.cube.kind {
                CubeKind::Bomb => self.explode(id),
                kind if kind.is_piston() => self.push(id, level > 0),
                CubeKind::StoneButton | CubeKind::WoodButton => {
                    one.level = level;
                    self.news.push(CubeNews::Clicked);
                }
                _ => one.level = level,
            }
        }
        self.settle();
        self.plan();
        self.look();
    }

    /// Sees who has to change now or later.
    pub(super) fn plan(&mut self) {
        let ids: Vec<_> = self.living.keys().copied().collect();
        for id in ids {
            self.plan_one(id);
        }
        // What changed at once can feed others.
        self.settle();
    }

    fn plan_one(&mut self, id: ObjectId) {
        let Some(one) = self.living.get(&id).copied() else { return };
        let way = one.cube.way;
        let now = self.now;
        let later = |ticks: u64, level: u8| Some((now + ticks, level));
        let mut new = one;
        let on = |is_on: bool| if is_on { Cube::FULL } else { 0 };
        match one.cube.kind {
            CubeKind::Torch if one.wakes.is_none() => {
                let goal = on(self.given_by(one.cell, way.back()) == 0);
                new.wakes = (goal != one.level).then(|| later(1, goal)).flatten();
            }
            CubeKind::Repeater if one.wakes.is_none() && !self.is_locked(id) => {
                let goal = on(self.given_by(one.cell, way.back()) > 0);
                let delay = u64::from(one.cube.delay);
                new.wakes = (goal != one.level).then(|| later(delay, goal)).flatten();
            }
            CubeKind::Comparator if one.wakes.is_none() => {
                let goal = self.compared(id);
                new.wakes = (goal != one.level).then(|| later(1, goal)).flatten();
            }
            CubeKind::Lamp => {
                let fed = self.fed(id, None);
                if fed > 0 {
                    (new.level, new.wakes) = (Cube::FULL, None);
                } else if one.level > 0 && one.wakes.is_none() {
                    new.wakes = later(LAMP, 0);
                }
            }
            CubeKind::Door => {
                let is_fed = self.fed(id, None) > 0;
                if is_fed != one.was_fed {
                    (new.level, new.was_fed) = (on(is_fed), is_fed);
                    self.news.push(CubeNews::Clicked);
                }
            }
            CubeKind::Note => {
                let is_fed = self.fed(id, None) > 0;
                if is_fed && !one.was_fed {
                    self.news.push(CubeNews::Note(one.cube.note));
                }
                (new.level, new.was_fed) = (on(is_fed), is_fed);
            }
            CubeKind::Bomb => {
                let is_fed = self.fed(id, None) > 0;
                if is_fed && one.wakes.is_none() {
                    self.news.push(CubeNews::Lit);
                    new.wakes = later(FUSE, 0);
                }
                // It blinks while it burns.
                let is_lit = new.wakes.is_some_and(|(when, _)| (when - now) / 4 % 2 == 1);
                new.level = on(is_lit);
            }
            CubeKind::Piston | CubeKind::StickyPiston => {
                let is_fed = self.fed(id, Some(way)) > 0;
                let is_out = one.level > 0;
                if is_fed == is_out {
                    new.wakes = None;
                } else if one.wakes.is_none() && (is_out || self.can_push(id)) {
                    new.wakes = later(1, on(is_fed));
                }
            }
            CubeKind::Plate => {
                if one.is_held {
                    (new.level, new.wakes) = (Cube::FULL, None);
                } else if one.level > 0 && one.wakes.is_none() {
                    new.wakes = later(PLATE, 0);
                }
            }
            CubeKind::StoneButton if one.level > 0 && one.wakes.is_none() => {
                new.wakes = later(STONE_BUTTON, 0);
            }
            CubeKind::WoodButton if one.level > 0 && one.wakes.is_none() => {
                new.wakes = later(WOOD_BUTTON, 0);
            }
            CubeKind::Observer if one.level > 0 && one.wakes.is_none() => {
                new.wakes = later(PULSE, 0);
            }
            _ => {}
        }
        self.living.insert(id, new);
    }

    /// Another repeater that looks at its side is on: it stays as it is.
    fn is_locked(&self, id: ObjectId) -> bool {
        let Some(one) = self.living.get(&id) else { return false };
        let sides = [one.cube.way.turned(), one.cube.way.turned().back()];
        sides.into_iter().any(|side| {
            self.at(beside(one.cell, side)).is_some_and(|other| {
                other.cube.kind == CubeKind::Repeater
                    && other.cube.way == side.back()
                    && other.level > 0
            })
        })
    }

    /// What a comparator gives.
    fn compared(&self, id: ObjectId) -> u8 {
        let Some(one) = self.living.get(&id) else { return 0 };
        let (way, cell) = (one.cube.way, one.cell);
        let back = self.given_by(cell, way.back());
        let sides = [way.turned(), way.turned().back()].map(|side| self.given_by(cell, side));
        let side = sides[0].max(sides[1]);
        match (one.cube.subtracts, back >= side) {
            (true, _) => back.saturating_sub(side),
            (false, true) => back,
            (false, false) => 0,
        }
    }

    /// The observers see what changed in front of them.
    pub(super) fn look(&mut self) {
        let eyes: Vec<_> = self
            .living
            .iter()
            .filter(|(_, one)| one.cube.kind == CubeKind::Observer)
            .map(|(id, one)| (*id, beside(one.cell, one.cube.way)))
            .collect();
        for (id, cell) in eyes {
            let now = self.cells.get(&cell).map(|id| (*id, self.living[id].level));
            let is_first = self.now == 0;
            let Some(one) = self.living.get_mut(&id) else { continue };
            if one.seen != now && !is_first && one.wakes.is_none() {
                one.wakes = Some((self.now + 1, Cube::FULL));
            }
            one.seen = now;
        }
    }

    /// The person uses it.
    pub fn press(&mut self, id: ObjectId) {
        let Some(one) = self.living.get_mut(&id) else { return };
        let turned = if one.level > 0 { 0 } else { Cube::FULL };
        match one.cube.kind {
            CubeKind::Lever | CubeKind::Door => {
                one.level = turned;
                self.news.push(CubeNews::Clicked);
            }
            CubeKind::StoneButton | CubeKind::WoodButton => {
                (one.level, one.wakes) = (Cube::FULL, None);
                self.news.push(CubeNews::Clicked);
            }
            CubeKind::Note => self.news.push(CubeNews::Note(one.cube.note)),
            CubeKind::Repeater => one.cube.delay = one.cube.delay % Cube::SLOWEST + 1,
            CubeKind::Comparator => one.cube.subtracts = !one.cube.subtracts,
            _ => return,
        }
        self.settle();
        self.plan();
        self.look();
    }

    /// Something is over it, or not any more.
    pub fn hold(&mut self, id: ObjectId, is_down: bool) {
        if let Some(one) = self.living.get_mut(&id).filter(|one| one.is_held != is_down) {
            one.is_held = is_down;
            self.plan();
            self.look();
        }
    }

    /// Where the front of something is, for who draws it.
    #[must_use]
    pub fn way_of(&self, id: ObjectId) -> Option<Way> {
        self.living.get(&id).map(|one| one.cube.way)
    }
}
