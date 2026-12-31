use egui::Vec2;
use serde::{Deserialize, Serialize};

/// Where the front of a cube looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    Up,
    #[default]
    Right,
    Down,
    Left,
}

impl Way {
    /// Which point of a picture that looks to the right goes to a point of the
    /// one that looks here. `last` is the last row and column.
    #[must_use]
    pub const fn turned_point(self, x: usize, y: usize, last: usize) -> (usize, usize) {
        match self {
            Self::Right => (x, y),
            Self::Down => (y, last - x),
            Self::Left => (last - x, last - y),
            Self::Up => (last - y, x),
        }
    }

    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    #[must_use]
    pub const fn step(self) -> [i32; 2] {
        match self {
            Self::Up => [0, -1],
            Self::Right => [1, 0],
            Self::Down => [0, 1],
            Self::Left => [-1, 0],
        }
    }

    #[must_use]
    pub const fn back(self) -> Self {
        self.turned().turned()
    }

    /// To the right, as a clock.
    #[must_use]
    pub const fn turned(self) -> Self {
        match self {
            Self::Up => Self::Right,
            Self::Right => Self::Down,
            Self::Down => Self::Left,
            Self::Left => Self::Up,
        }
    }
}

/// What a cube does with the energy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CubeKind {
    /// It only takes the energy from one side to the others.
    Stone,
    Planks,
    /// No energy goes through it.
    Glass,
    /// Nothing moves it nor breaks it.
    Obsidian,
    Lever,
    StoneButton,
    WoodButton,
    /// It is on while something is over it.
    Plate,
    /// It is always on.
    Core,
    /// It is on while what holds it is off.
    Torch,
    /// It takes the energy, and loses one level in each cell.
    Dust,
    /// It gives all its strength again, a little later.
    Repeater,
    /// It compares what comes from behind with what comes from its sides.
    Comparator,
    /// It tells when what it looks at changes.
    Observer,
    Lamp,
    Piston,
    /// It also pulls.
    StickyPiston,
    /// It plays a note.
    Note,
    Door,
    /// It explodes.
    Bomb,
}

impl CubeKind {
    pub const SOURCES: [Self; 7] = [
        Self::Lever,
        Self::StoneButton,
        Self::WoodButton,
        Self::Plate,
        Self::Torch,
        Self::Core,
        Self::Observer,
    ];
    pub const LINES: [Self; 3] = [Self::Dust, Self::Repeater, Self::Comparator];
    pub const MACHINES: [Self; 6] =
        [Self::Lamp, Self::Piston, Self::StickyPiston, Self::Note, Self::Door, Self::Bomb];
    pub const PLAIN: [Self; 4] = [Self::Stone, Self::Planks, Self::Glass, Self::Obsidian];

    /// Every one, in the order of the panel.
    pub fn all() -> impl Iterator<Item = Self> {
        [&Self::SOURCES[..], &Self::LINES, &Self::MACHINES, &Self::PLAIN]
            .into_iter()
            .flatten()
            .copied()
    }

    /// Its front matters.
    #[must_use]
    pub const fn has_way(self) -> bool {
        matches!(
            self,
            Self::Torch
                | Self::Repeater
                | Self::Comparator
                | Self::Observer
                | Self::Piston
                | Self::StickyPiston
        )
    }

    /// The energy goes through it.
    #[must_use]
    pub const fn is_solid(self) -> bool {
        matches!(self, Self::Stone | Self::Planks | Self::Obsidian)
    }

    #[must_use]
    pub const fn is_piston(self) -> bool {
        matches!(self, Self::Piston | Self::StickyPiston)
    }

    /// A person can press it.
    #[must_use]
    pub const fn is_usable(self) -> bool {
        matches!(
            self,
            Self::Lever
                | Self::StoneButton
                | Self::WoodButton
                | Self::Plate
                | Self::Repeater
                | Self::Comparator
                | Self::Note
                | Self::Door
        )
    }
}

/// A block of the system with energy. All of them have the same size, and they
/// talk to the ones that touch them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cube {
    pub kind: CubeKind,
    #[serde(default)]
    pub way: Way,
    /// How many tenths of a second a repeater takes.
    #[serde(default = "one")]
    pub delay: u8,
    /// How high a note is, in half tones.
    #[serde(default)]
    pub note: u8,
    /// The comparator takes away what comes from its sides.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub subtracts: bool,
}

const fn one() -> u8 {
    1
}

impl Cube {
    /// The most energy there is.
    pub const FULL: u8 = 15;
    pub const SLOWEST: u8 = 4;
    pub const HIGHEST: u8 = 24;

    #[must_use]
    pub const fn new(kind: CubeKind) -> Self {
        // A torch stands on what is under it.
        let way = if matches!(kind, CubeKind::Torch) { Way::Up } else { Way::Right };
        Self { kind, way, delay: 1, note: 12, subtracts: false }
    }

    /// It is on by itself.
    #[must_use]
    pub const fn is_lit(self) -> bool {
        matches!(self.kind, CubeKind::Core | CubeKind::Torch)
    }

    #[must_use]
    pub const fn turned(self) -> Self {
        Self { way: self.way.turned(), ..self }
    }

    /// What a file says can be anything.
    #[must_use]
    pub const fn is_right(self) -> bool {
        self.delay >= 1 && self.delay <= Self::SLOWEST && self.note <= Self::HIGHEST
    }

    #[must_use]
    pub const fn size() -> Vec2 {
        Vec2::splat(crate::core::theme::YuragiCanvas::CUBE)
    }
}
