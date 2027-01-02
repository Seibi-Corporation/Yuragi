//! Tables of other programs, and what they say of the figures.

mod dress;
mod workbook;

pub use dress::Dressed;

use super::reading::rows;
use crate::core::errors::Failure;

/// Rows of cells, with the names of the columns.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// The sheets of the file, when it has them.
    pub sheets: Vec<String>,
    pub sheet: String,
}

/// More than this is not a table that somebody drew by hand.
const MOST_ROWS: usize = 20_000;
const MOST_COLUMNS: usize = 500;
/// How every zip begins.
const PACKED: &[u8] = &[0x50, 0x4B];

impl Table {
    /// A table with commas, or a workbook. `sheet` is the one that is wanted:
    /// without it, or if it is not there, it is the first one.
    pub fn read(bytes: &[u8], sheet: &str) -> Result<Self, Failure> {
        if bytes.starts_with(PACKED) {
            return workbook::read(bytes, sheet).ok_or(Failure::NoTable);
        }
        // The old programs of this continent write one byte for each letter.
        let text = std::str::from_utf8(bytes).map_or_else(
            |_| bytes.iter().map(|byte| char::from(*byte)).collect(),
            ToOwned::to_owned,
        );
        let text = text.trim_start_matches('\u{feff}');
        Self::of(rows(text), Vec::new(), String::new()).ok_or(Failure::NoTable)
    }

    /// The first row has the names.
    fn of(mut rows: Vec<Vec<String>>, sheets: Vec<String>, sheet: String) -> Option<Self> {
        rows.truncate(MOST_ROWS);
        let mut rows = rows.into_iter();
        let columns: Vec<_> =
            rows.next()?.iter().take(MOST_COLUMNS).map(|one| one.trim().to_owned()).collect();
        columns.iter().any(|one| !one.is_empty()).then(|| Self {
            columns,
            rows: rows.collect(),
            sheets,
            sheet,
        })
    }

    fn column(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|one| one == name)
    }

    fn cell<'a>(&self, row: &'a [String], column: usize) -> &'a str {
        row.get(column).map_or("", |cell| cell.trim())
    }
}
