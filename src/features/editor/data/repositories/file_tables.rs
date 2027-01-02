use std::fs;
use std::path::Path;
use std::time::SystemTime;

use super::super::services::Table;
use crate::core::errors::Failure;

/// The tables of other programs, in the computer.
pub struct FileTables;

/// More than this would take all the memory.
const MOST_BYTES: u64 = 64 << 20;

impl FileTables {
    /// When it was written for the last time.
    #[must_use]
    pub fn stamp(path: &Path) -> Option<SystemTime> {
        fs::metadata(path).ok()?.modified().ok()
    }

    pub fn read(path: &Path, sheet: &str) -> Result<Table, Failure> {
        let about = fs::metadata(path).map_err(|_| Failure::Storage)?;
        if !about.is_file() || about.len() > MOST_BYTES {
            return Err(Failure::NoTable);
        }
        Table::read(&fs::read(path).map_err(|_| Failure::Storage)?, sheet)
    }
}
