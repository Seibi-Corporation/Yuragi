use serde::{Deserialize, Serialize};

use crate::core::theme::YuragiMotion;

/// Something of computing that is told with movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoryKind {
    Bubble,
    Insertion,
    Selection,
    Merge,
    Quick,
    Linear,
    Binary,
    Stack,
    Queue,
    List,
    Hash,
    Heap,
    Tree,
    Breadth,
    Depth,
    Shortest,
    Calls,
    Pointers,
    Network,
    Cache,
    Threads,
}

impl StoryKind {
    pub const SORTING: [Self; 5] =
        [Self::Bubble, Self::Insertion, Self::Selection, Self::Merge, Self::Quick];
    pub const FINDING: [Self; 2] = [Self::Linear, Self::Binary];
    pub const KEEPING: [Self; 6] =
        [Self::Stack, Self::Queue, Self::List, Self::Hash, Self::Heap, Self::Tree];
    pub const WALKING: [Self; 3] = [Self::Breadth, Self::Depth, Self::Shortest];
    pub const WORKING: [Self; 5] =
        [Self::Calls, Self::Pointers, Self::Network, Self::Cache, Self::Threads];

    pub fn all() -> impl Iterator<Item = Self> {
        Self::SORTING
            .into_iter()
            .chain(Self::FINDING)
            .chain(Self::KEEPING)
            .chain(Self::WALKING)
            .chain(Self::WORKING)
    }

    /// It is told with the numbers of the person.
    #[must_use]
    pub const fn has_values(self) -> bool {
        matches!(
            self,
            Self::Bubble
                | Self::Insertion
                | Self::Selection
                | Self::Merge
                | Self::Quick
                | Self::Linear
                | Self::Binary
                | Self::Stack
                | Self::Queue
                | Self::List
                | Self::Hash
                | Self::Heap
                | Self::Tree
                | Self::Cache
        )
    }

    /// It has one number apart: the one that is looked for, or put in.
    #[must_use]
    pub const fn has_target(self) -> bool {
        matches!(self, Self::Linear | Self::Binary | Self::List | Self::Tree | Self::Calls)
    }
}

/// How something is told: with which numbers, and how fast.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Story {
    pub kind: StoryKind,
    #[serde(default)]
    pub values: Vec<u8>,
    #[serde(default)]
    pub target: u8,
    /// How many steps in a second.
    pub pace: f32,
    /// It starts by itself when the diagram is used, and it begins again.
    #[serde(default)]
    pub repeats: bool,
}

impl Story {
    /// More numbers would not be seen.
    pub const MOST: usize = 12;
    /// The largest number that fits.
    pub const LARGEST: u8 = 99;
    /// The largest number that calls itself.
    pub const MOST_CALLS: u8 = 6;
    pub const PACES: [f32; 2] = YuragiMotion::STORY_PACES;

    /// One with numbers that tell it well.
    #[must_use]
    pub fn new(kind: StoryKind) -> Self {
        let values: &[u8] = match kind {
            StoryKind::Stack | StoryKind::Queue => &[4, 8, 15, 16],
            StoryKind::List => &[3, 7, 12, 18],
            StoryKind::Hash => &[12, 7, 22, 30, 19, 4],
            StoryKind::Heap => &[9, 5, 14, 3, 8, 1],
            StoryKind::Tree => &[8, 3, 10, 1, 6, 14, 4],
            StoryKind::Cache => &[1, 2, 3, 1, 4, 2, 5, 1],
            StoryKind::Merge => &[6, 2, 9, 4, 7, 1, 8, 3],
            _ if kind.has_values() => &[7, 3, 9, 1, 6, 4],
            _ => &[],
        };
        let target = match kind {
            StoryKind::Calls => 4,
            StoryKind::List => 9,
            _ => 6,
        };
        Self { kind, values: values.to_vec(), target, pace: 1.0, repeats: false }
    }

    /// It can come from a file that somebody changed.
    #[must_use]
    pub fn is_right(&self) -> bool {
        self.values.len() <= Self::MOST
            && self.values.iter().chain([&self.target]).all(|value| *value <= Self::LARGEST)
            && (Self::PACES[0]..=Self::PACES[1]).contains(&self.pace)
            && (!self.kind.has_values() || !self.values.is_empty())
    }

    /// The numbers as a person writes them.
    #[must_use]
    pub fn write(values: &[u8]) -> String {
        values.iter().map(u8::to_string).collect::<Vec<_>>().join(", ")
    }

    /// Reads them back, or says the word that is not one of them.
    pub fn read(text: &str) -> Result<Vec<u8>, String> {
        let words = text.split([',', ' ', ';', '\n']).filter(|word| !word.is_empty());
        let mut values = Vec::new();
        for word in words {
            let value = word.parse().ok().filter(|value| *value <= Self::LARGEST);
            match value.filter(|_| values.len() < Self::MOST) {
                Some(value) => values.push(value),
                None => return Err(word.to_owned()),
            }
        }
        if values.is_empty() { Err(String::new()) } else { Ok(values) }
    }
}
