use std::path::PathBuf;

use super::Diagram;

/// Work that is not saved: what comes back when the app closes by surprise.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkDraft {
    pub diagram: Diagram,
    /// The file it comes from, if it has one.
    pub path: Option<PathBuf>,
}
