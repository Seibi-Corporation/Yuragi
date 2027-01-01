//! A small language that is easy to read, and what makes a program for the
//! processor from it: first its words, then their tree, and then the orders.

mod conditions;
mod expressions;
mod functions;
mod picture;
mod reader;
mod statements;
mod tree;
mod words;
mod writer;

use tree::Statement;
pub use words::{Word, WordKind};

use super::super::models::Diagram;
use reader::Reader;
use writer::Writer;

/// Why a program is not understood, and in what line, from one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileProblem {
    pub line: usize,
    pub kind: CompileProblemKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileProblemKind {
    /// This does not go here. Empty is the end of the program.
    Unexpected(String),
    /// A text, or a part between signs, never ends.
    NotClosed,
    /// Nobody said what this is before.
    UnknownName(String),
    /// A function needs another number of things.
    WrongCount(String),
    /// The list does not have that place.
    OutOfList(String),
    /// It does not fit in the memory of the processor.
    TooLong,
}

/// An order for the processor, and the line of the program that it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub line: usize,
    pub text: String,
}

/// Everything that came from a program, step by step.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Compiled {
    pub words: Vec<Word>,
    pub tree: Vec<Statement>,
    pub orders: Vec<Order>,
}

impl Compiled {
    /// For a processor whose numbers have so many bits.
    pub fn of(text: &str, bits: u8) -> Result<Self, CompileProblem> {
        let words = Word::all(text)?;
        let tree = Reader::read(&words)?;
        let orders = Writer::write(&tree, bits)?;
        Ok(Self { words, tree, orders })
    }

    /// The program as the assembler reads it.
    #[must_use]
    pub fn assembly(&self) -> String {
        self.orders.iter().flat_map(|order| [order.text.as_str(), "\n"]).collect()
    }

    /// Its tree, to put it in a diagram.
    #[must_use]
    pub fn picture(&self) -> Diagram {
        picture::draw(&self.tree, Word::language(&self.words))
    }
}
