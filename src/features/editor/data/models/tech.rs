use serde::{Deserialize, Serialize};

use super::Label;

/// What a technology is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TechKind {
    Language,
    Framework,
    Database,
    Server,
    Cloud,
    Container,
    Message,
    Mobile,
    Ai,
    Tool,
    System,
}

impl TechKind {
    pub const ALL: [Self; 11] = [
        Self::Language,
        Self::Framework,
        Self::Database,
        Self::Server,
        Self::Cloud,
        Self::Container,
        Self::Message,
        Self::Mobile,
        Self::Ai,
        Self::Tool,
        Self::System,
    ];
}

/// How a card moves while the diagram is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TechMove {
    Float,
    Beat,
    Orbit,
    Waves,
    Bounce,
    Still,
}

impl TechMove {
    pub const ALL: [Self; 6] =
        [Self::Float, Self::Beat, Self::Orbit, Self::Waves, Self::Bounce, Self::Still];

    /// The one that goes well with each kind.
    #[must_use]
    pub const fn of(kind: TechKind) -> Self {
        match kind {
            TechKind::Language | TechKind::Cloud | TechKind::System => Self::Float,
            TechKind::Database | TechKind::Tool => Self::Beat,
            TechKind::Framework | TechKind::Ai => Self::Orbit,
            TechKind::Server | TechKind::Message => Self::Waves,
            TechKind::Container | TechKind::Mobile => Self::Bounce,
        }
    }
}

/// A technology in a diagram. Its logo is never here: it is looked for, by its
/// name, in the pack of who opens the diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tech {
    pub name: String,
    pub kind: TechKind,
    pub movement: TechMove,
    /// The drawing of the app that it has, when it is a thing and not a
    /// technology.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thing: Option<Label>,
    /// It is in a box. Without it, only its drawing and its name are seen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_card: bool,
}

impl Tech {
    /// No technology has a longer name.
    pub const LONGEST: usize = 40;

    #[must_use]
    pub fn new(name: &str, kind: TechKind) -> Self {
        Self {
            name: name.to_owned(),
            kind,
            movement: TechMove::of(kind),
            thing: None,
            has_card: false,
        }
    }

    /// A server, a phone: something that has its own drawing.
    #[must_use]
    pub fn thing(name: &str, thing: Label) -> Self {
        Self { thing: Some(thing), movement: TechMove::Float, ..Self::new(name, TechKind::Server) }
    }

    /// It can come from a file that somebody changed.
    #[must_use]
    pub fn is_right(&self) -> bool {
        self.name.chars().count() <= Self::LONGEST
    }
}
