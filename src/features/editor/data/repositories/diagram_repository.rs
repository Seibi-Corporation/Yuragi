use std::path::{Path, PathBuf};

use super::super::models::{Diagram, WorkDraft};
use crate::core::errors::Failure;

/// Keeps diagrams in files, and a draft of the work that is not saved.
pub trait DiagramRepository {
    fn open(&self, path: &Path) -> Result<Diagram, Failure>;
    fn save(&self, path: &Path, diagram: &Diagram) -> Result<(), Failure>;
    /// The draft that was left, or `None` when the app closed well.
    fn draft(&self) -> Option<WorkDraft>;
    fn keep_draft(&self, draft: &WorkDraft) -> Result<(), Failure>;
    fn forget_draft(&self);
    /// The last ones that were open, the last one first.
    fn recents(&self) -> Vec<PathBuf>;
    fn keep_recents(&self, paths: &[PathBuf]);
}
