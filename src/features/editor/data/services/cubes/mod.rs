//! The blocks with energy: a world of cells where each one talks to the four
//! that touch it. The time goes in tenths of a second.

mod blast;
mod power;
mod pushing;
mod ticking;

use std::collections::{BTreeMap, BTreeSet};

use egui::{Pos2, Rect};

use super::super::models::{Cube, Diagram, ObjectId, Shape, Way};
use crate::core::theme::YuragiCanvas;

pub type Cell = [i32; 2];

/// The cell on one side of another.
#[must_use]
pub const fn beside(cell: Cell, way: Way) -> Cell {
    let [x, y] = way.step();
    [cell[0] + x, cell[1] + y]
}

/// The cell where something is, by its corner.
#[must_use]
pub fn cell_at(corner: Pos2) -> Cell {
    [corner.x, corner.y].map(|place| (place / YuragiCanvas::CUBE).round() as i32)
}

/// Where a cell is in the diagram.
#[must_use]
pub fn corner_of(cell: Cell) -> Pos2 {
    let [x, y] = cell.map(|place| place as f32 * YuragiCanvas::CUBE);
    Pos2::new(x, y)
}

/// Puts each cube of a diagram in its cell again, with its own size.
pub fn to_cells(diagram: &mut Diagram) {
    let in_cell =
        |shape: &Shape| Rect::from_min_size(corner_of(cell_at(shape.frame.min)), Cube::size());
    let shapes = diagram.shapes().iter().filter(|shape| shape.cube.is_some());
    let moved = shapes.map(|shape| (shape.id, shape.frame, in_cell(shape)));
    let moved: Vec<_> = moved.filter(|(_, was, now)| was != now).collect();
    for (id, _, now) in moved {
        if let Some(shape) = diagram.shape_mut(id) {
            shape.frame = now;
        }
    }
}

/// A cube while it works.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Living {
    pub cube: Cube,
    pub cell: Cell,
    /// What it has now: from 0 to 15.
    pub level: u8,
    /// The energy of a block came from a source, and it also gives it to the
    /// dust.
    is_strong: bool,
    /// When it changes, and what it will have.
    wakes: Option<(u64, u8)>,
    /// It had energy the last time.
    was_fed: bool,
    /// What an observer saw the last time.
    seen: Option<(ObjectId, u8)>,
    /// Something is over it.
    pub is_held: bool,
}

/// What happened in the world, for who shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CubeNews {
    Moved(ObjectId),
    Note(u8),
    /// A piston goes out or comes back.
    Pushed,
    Clicked,
    /// It starts to burn.
    Lit,
    Exploded(ObjectId),
    /// It was near.
    Broken(ObjectId),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct World {
    pub living: BTreeMap<ObjectId, Living>,
    cells: BTreeMap<Cell, ObjectId>,
    /// The cells of the pistons that are out.
    arms: BTreeMap<Cell, ObjectId>,
    /// What comes from the rest of the diagram.
    outside: BTreeSet<ObjectId>,
    now: u64,
    news: Vec<CubeNews>,
}

impl World {
    /// Nothing when the diagram has none.
    #[must_use]
    pub fn of(diagram: &Diagram) -> Option<Self> {
        let mut world = Self::default();
        for shape in diagram.shapes() {
            let Some(cube) = shape.cube else { continue };
            let cell = cell_at(shape.frame.min);
            let level = if shape.is_on() { Cube::FULL } else { 0 };
            world.living.insert(
                shape.id,
                Living {
                    cube,
                    cell,
                    level: Self::first_level(cube, level),
                    is_strong: false,
                    wakes: None,
                    was_fed: false,
                    seen: None,
                    is_held: false,
                },
            );
            // The one on top is the one that is seen.
            world.cells.insert(cell, shape.id);
        }
        (!world.living.is_empty()).then(|| {
            world.settle();
            world.look();
            world
        })
    }

    #[must_use]
    pub fn get(&self, id: ObjectId) -> Option<&Living> {
        self.living.get(&id)
    }

    fn at(&self, cell: Cell) -> Option<&Living> {
        self.cells.get(&cell).and_then(|id| self.living.get(id))
    }

    pub fn take_news(&mut self) -> Vec<CubeNews> {
        std::mem::take(&mut self.news)
    }

    /// The ones that are joined to something that is on.
    pub fn set_outside(&mut self, outside: BTreeSet<ObjectId>) {
        if self.outside != outside {
            self.outside = outside;
            self.settle();
            self.plan();
        }
    }

    /// Something still has to happen.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        self.living.values().any(|one| one.wakes.is_some())
    }

    #[must_use]
    pub const fn now(&self) -> u64 {
        self.now
    }
}
