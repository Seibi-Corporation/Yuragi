use super::super::super::models::{Label, TaleKind};
use crate::core::theme::YuragiSwatch;

/// How something stands out. The line of the scene always says it too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Rest,
    /// It is looked at now.
    Look,
    /// It changes now.
    Move,
    Done,
    Pick,
    /// It does not count any more.
    Faint,
}

impl Mood {
    /// The color of each one.
    #[must_use]
    pub const fn swatch(self) -> YuragiSwatch {
        match self {
            Self::Rest | Self::Faint => YuragiSwatch::Paper,
            Self::Look => YuragiSwatch::Amber,
            Self::Move => YuragiSwatch::Vermilion,
            Self::Done => YuragiSwatch::Green,
            Self::Pick => YuragiSwatch::Blue,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Figure {
    #[default]
    Box,
    Round,
    /// Only its words.
    Words,
    /// A place where others go.
    Frame,
    /// What goes from one place to another.
    Pill,
    /// The drawing of its label, and its name under it.
    Picture,
}

/// Something that is seen in a scene. In the next one, the same key is the same
/// thing, so it goes from one place to the other.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Token {
    pub key: u32,
    /// Its middle.
    pub place: [f32; 2],
    pub size: [f32; 2],
    pub words: String,
    /// Its name, in the place of its words.
    pub label: Option<Label>,
    pub tone: Mood,
    pub figure: Figure,
}

/// A line between two tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Link {
    pub from: u32,
    pub to: u32,
    pub tone: Mood,
    pub has_head: bool,
    /// What is written on it. Zero is nothing.
    pub cost: u8,
}

/// What happens, for who reads it. The words are in the language of the app.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Line {
    #[default]
    Start,
    Compare(String, String),
    Swap(String, String),
    InPlace(String),
    Take(String),
    Shift(String),
    PutIn(String),
    Smallest(String),
    Least(String),
    Waits(String),
    Pivot(String),
    Split,
    Sorted,
    NotThis(String),
    GoRight(String),
    GoLeft(String),
    Found(String),
    NotFound(String),
    Push(String),
    Pop(String),
    Enters(String),
    Leaves(String),
    Follow(String),
    NewNode(String),
    Joined(String),
    Bucket(String, String),
    Collision(String, String),
    Visit(String),
    AllSeen,
    Better(String, String),
    Path(String),
    Call(String),
    Returns(String, String),
    PointsTo(String),
    WritesThere(String),
    CopyOf(String),
    PacketGoes(String),
    PacketWaits(String),
    PacketsInOrder,
    Hit(String),
    Miss(String),
    PutOut(String, String),
    TakesLock(String),
    WaitsLock(String),
    WritesCount(String, String),
    FreesLock(String),
    Empty,
    Gap(String),
    Digit,
    Tens,
    Gathers,
    Prime(String),
    Crosses(String),
    Remainder(String, String, String),
    Divisor(String),
    Known(String),
    Sum(String, String, String),
    Disk(String),
    Queen(String),
    Attacked,
    GoBack(String),
    Solved,
    Fills(String),
    JoinsWay(String, String),
    SkipsWay(String, String),
    Row(String),
    Scanned(String),
    Jump(String),
    Pair(String, String),
    NoPair(String),
    Tale(TaleKind, u8),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scene {
    pub tokens: Vec<Token>,
    pub links: Vec<Link>,
    pub line: Line,
}

impl Token {
    pub fn new(key: u32, words: impl ToString, place: [f32; 2], size: [f32; 2]) -> Self {
        Self { key, place, size, words: words.to_string(), ..Self::default() }
    }

    pub fn round(key: u32, words: impl ToString, place: [f32; 2]) -> Self {
        Self { figure: Figure::Round, ..Self::new(key, words, place, [10.0; 2]) }
    }

    pub fn words(key: u32, words: impl ToString, place: [f32; 2]) -> Self {
        Self { figure: Figure::Words, ..Self::new(key, words, place, [16.0, 6.0]) }
    }

    pub fn frame(key: u32, words: impl ToString, place: [f32; 2], size: [f32; 2]) -> Self {
        Self { figure: Figure::Frame, ..Self::new(key, words, place, size) }
    }

    #[must_use]
    pub fn tone(self, tone: Mood) -> Self {
        Self { tone, ..self }
    }
}

impl Link {
    pub fn arrow(from: u32, to: u32) -> Self {
        Self { from, to, has_head: true, ..Self::default() }
    }
}
