//! The textures of the blocks with energy, drawn point by point for the app.

mod brush;
mod lines;
mod machines;
mod sources;

use egui::ColorImage;

use super::super::models::{Cube, CubeKind, Way};
use brush::Brush;
pub use brush::{OFF, ON, Rgb, between};

/// Everything that changes how a cube looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CubeLook {
    pub kind: CubeKind,
    pub way: Way,
    /// From 0 to 15 in the dust. In the rest, only if it is on.
    pub level: u8,
    pub delay: u8,
    pub subtracts: bool,
    /// The sides where the dust goes on, one in each bit, as `Way::ALL`.
    pub links: u8,
}

impl CubeLook {
    #[must_use]
    pub const fn of(cube: Cube, level: u8, links: u8) -> Self {
        let is_dust = matches!(cube.kind, CubeKind::Dust);
        let is_slow = matches!(cube.kind, CubeKind::Repeater);
        let is_scale = matches!(cube.kind, CubeKind::Comparator);
        Self {
            kind: cube.kind,
            way: if cube.kind.has_way() { cube.way } else { Way::Right },
            level: if is_dust {
                level
            } else if level > 0 {
                Cube::FULL
            } else {
                0
            },
            delay: if is_slow { cube.delay } else { 1 },
            subtracts: is_scale && cube.subtracts,
            links: if is_dust { links } else { 0 },
        }
    }

    const fn is_on(self) -> bool {
        self.level > 0
    }

    /// Where the lines of the dust go. Alone, it is a cross, and with one side
    /// it goes on to the other.
    #[must_use]
    pub const fn sides(self) -> u8 {
        match self.links {
            0 => 0b1111,
            0b0001 | 0b0100 => 0b0101,
            0b0010 | 0b1000 => 0b1010,
            links => links,
        }
    }

    #[must_use]
    pub const fn is_straight(self) -> bool {
        matches!(self.sides(), 0b0101 | 0b1010)
    }

    /// Its points, 16 at each side.
    #[must_use]
    pub fn pixels(self) -> ColorImage {
        let mut brush = Brush::default();
        match self.kind {
            CubeKind::Stone | CubeKind::Planks | CubeKind::Glass | CubeKind::Obsidian => {
                lines::plain(&mut brush, self.kind);
            }
            CubeKind::Dust => lines::dust(&mut brush, self),
            CubeKind::Repeater => lines::repeater(&mut brush, self.is_on(), self.delay),
            CubeKind::Comparator => lines::comparator(&mut brush, self.is_on(), self.subtracts),
            CubeKind::Lever => sources::lever(&mut brush, self.is_on()),
            CubeKind::StoneButton | CubeKind::WoodButton => {
                sources::button(&mut brush, self.kind == CubeKind::WoodButton, self.is_on());
            }
            CubeKind::Plate => sources::plate(&mut brush, self.is_on()),
            CubeKind::Core => sources::core(&mut brush),
            CubeKind::Torch => sources::torch(&mut brush, self.is_on()),
            CubeKind::Observer => sources::observer(&mut brush, self.is_on()),
            CubeKind::Lamp => machines::lamp(&mut brush, self.is_on()),
            CubeKind::Piston | CubeKind::StickyPiston => {
                let is_sticky = self.kind == CubeKind::StickyPiston;
                machines::piston(&mut brush, self.is_on(), is_sticky);
            }
            CubeKind::Note => machines::note(&mut brush, self.is_on()),
            CubeKind::Door => machines::door(&mut brush, self.is_on()),
            CubeKind::Bomb => machines::bomb(&mut brush, self.is_on()),
        }
        brush.image(self.way)
    }

    /// What a piston puts in the cell in front of it.
    #[must_use]
    pub fn arm(self) -> ColorImage {
        let mut brush = Brush::default();
        machines::arm(&mut brush, self.kind == CubeKind::StickyPiston);
        brush.image(self.way)
    }
}
