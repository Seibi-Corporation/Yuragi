//! Diagrams from texts of other tools: what each one says, as shapes.

mod class_reader;
mod entity_reader;
mod flow_reader;
mod list_reader;
mod marks;
mod plant_reader;
mod relation;
mod sequence;
mod sequence_reader;
mod sheet_reader;
mod sketch;
mod sql_reader;
mod state_reader;

pub use sheet_reader::rows;

use super::super::models::Diagram;

/// What kind of text it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextKind {
    /// The ones of Mermaid.
    Flow,
    Class,
    Sequence,
    State,
    Entity,
    /// Any of the ones of `PlantUML`.
    Plant,
    Sql,
    /// A table with commas.
    Sheet,
    /// Lines with more or less room before them.
    List,
}

/// Why a text cannot be read, and in which line, from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextProblem {
    pub line: usize,
    pub kind: TextProblemKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextProblemKind {
    /// It has nothing to draw.
    Empty,
    /// This is not understood.
    Unknown(String),
    /// Something that was opened is not closed.
    NotClosed,
    /// More things than a person can look at.
    TooMany,
}

/// The most things that a text can bring.
const MOST: usize = 2000;

type Read<T> = Result<T, TextProblem>;

fn unknown(line: usize, words: &str) -> TextProblem {
    TextProblem { line, kind: TextProblemKind::Unknown(words.trim().to_owned()) }
}

impl TextKind {
    pub const ALL: [Self; 9] = [
        Self::Flow,
        Self::Class,
        Self::Sequence,
        Self::State,
        Self::Entity,
        Self::Plant,
        Self::Sql,
        Self::Sheet,
        Self::List,
    ];

    /// The kind of a text by how it starts. A list and a table can be so many
    /// things that they are only said when they clearly are.
    #[must_use]
    pub fn of(text: &str) -> Option<Self> {
        let first = marks::lines(text).find(|(_, line)| !line.is_empty())?.1.to_lowercase();
        let word = first.split([' ', '-', ':', ';']).next().unwrap_or_default();
        match word {
            "graph" | "flowchart" => return Some(Self::Flow),
            "classdiagram" => return Some(Self::Class),
            "sequencediagram" => return Some(Self::Sequence),
            "statediagram" => return Some(Self::State),
            "erdiagram" => return Some(Self::Entity),
            _ if word.starts_with(marks::PLANT) => return Some(Self::Plant),
            _ => {}
        }
        if sql_reader::is_sql(text) {
            return Some(Self::Sql);
        }
        if sheet_reader::is_sheet(text) {
            return Some(Self::Sheet);
        }
        list_reader::is_list(text).then_some(Self::List)
    }

    /// The diagram that a text of this kind says.
    pub fn read(self, text: &str) -> Read<Diagram> {
        let diagram = match self {
            Self::Flow => flow_reader::read(text)?.build(),
            Self::Class => class_reader::read(text)?.build(),
            Self::State => state_reader::read(text)?.build(),
            Self::Entity => entity_reader::read(text)?.build(),
            Self::Sequence => sequence_reader::read(text)?.build(),
            Self::Plant => plant_reader::read(text)?,
            Self::Sql => sql_reader::read(text)?.build(),
            Self::Sheet => sheet_reader::read(text)?.build(),
            Self::List => list_reader::read(text)?.build(),
        };
        let kind = match diagram.shapes().len() {
            0 => TextProblemKind::Empty,
            count if count > MOST => TextProblemKind::TooMany,
            _ => return Ok(diagram),
        };
        Err(TextProblem { line: 1, kind })
    }
}
