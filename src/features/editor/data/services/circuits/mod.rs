//! Circuits ready to open. Each one is written in a sheet of text: its parts,
//! with the column of each one, and its lines.

mod files;
mod parts;
mod sheet;

use super::super::models::{CircuitKind, Diagram};
use sheet::Sheet;

/// What a circuit is for: to be opened, or to be one part of another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Use {
    Open,
    Part,
}

/// A circuit in its pieces, ready to be used. `None` when its sheet has a
/// mistake, which a test never lets happen.
#[must_use]
pub fn circuit(kind: CircuitKind) -> Option<Diagram> {
    Sheet::read(files::of(kind).1, Use::Open)
}

/// The circuit that other sheets call by this name, as a part.
fn inside(name: &str) -> Option<Diagram> {
    let kind = CircuitKind::all().find(|kind| files::of(*kind).0 == name)?;
    Sheet::read(files::of(kind).1, Use::Part)
}
