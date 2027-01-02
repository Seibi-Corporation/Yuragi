//! A table of the computer that says how some figures are.

use serde::{Deserialize, Serialize};

/// Where the table is, and what each of its columns is for. A column is known
/// by its name, so that it can go to another place of the table.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Source {
    pub path: String,
    /// The sheet, when the file has several.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sheet: String,
    /// The one with the names of the figures.
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

impl Source {
    const LONGEST: usize = 4096;

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        let columns = [&self.level, &self.words, &self.color].into_iter().flatten();
        let all = [&self.path, &self.sheet, &self.name].into_iter().chain(columns);
        all.into_iter().all(|one| one.len() <= Self::LONGEST)
    }
}
