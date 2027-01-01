//! Opens the diagrams of draw.io: each page with its figures, its groups and
//! its lines.

mod build;
mod cells;
mod markup;
mod style;
mod unpack;

use super::super::models::Diagram;
use crate::core::errors::Failure;

/// The files that draw.io makes.
pub struct Drawio;

impl Drawio {
    /// What a file has can be of draw.io, whatever its name is.
    #[must_use]
    pub fn is_its(bytes: &[u8]) -> bool {
        unpack::document(bytes).is_some()
    }

    /// Every page of the file.
    ///
    /// # Errors
    /// When it is not a file of draw.io, or it has nothing to draw.
    pub fn read(bytes: &[u8]) -> Result<Diagram, Failure> {
        let text = unpack::document(bytes).ok_or(Failure::Unreadable)?;
        let pages = unpack::pages(&text).ok_or(Failure::Unreadable)?;
        let mut read = Vec::new();
        for (index, (name, content)) in (0..).zip(pages) {
            let cells = cells::read(&content).ok_or(Failure::Unreadable)?;
            read.push((index, name, build::build(&cells)));
        }
        if read.iter().all(|(.., page)| page.shapes().is_empty()) {
            return Err(Failure::Unreadable);
        }
        Diagram::from_contents(read, 0).ok_or(Failure::Unreadable)
    }
}
