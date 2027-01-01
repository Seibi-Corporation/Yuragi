use std::fs;
use std::path::{Path, PathBuf};

use super::super::models::{Diagram, WorkDraft};
use super::super::services::DiagramFile;
use super::DiagramRepository;
use crate::core::errors::Failure;
use crate::core::storage::JsonFile;

/// Diagrams in files of the computer.
pub struct FileDiagramRepository {
    draft: Option<PathBuf>,
    recents: Option<PathBuf>,
}

impl FileDiagramRepository {
    /// `draft` is the file of the unsaved work. Without it there is none.
    #[must_use]
    pub const fn new(draft: Option<PathBuf>) -> Self {
        Self { draft, recents: None }
    }

    /// The file with the list of the last ones.
    #[must_use]
    pub fn with_recents(mut self, recents: Option<PathBuf>) -> Self {
        self.recents = recents;
        self
    }
}

impl DiagramRepository for FileDiagramRepository {
    fn open(&self, path: &Path) -> Result<Diagram, Failure> {
        let file: DiagramFile = JsonFile::read(path)?.ok_or(Failure::Storage)?;
        file.into_draft().map(|draft| draft.diagram)
    }

    fn save(&self, path: &Path, diagram: &Diagram) -> Result<(), Failure> {
        JsonFile::write(path, &DiagramFile::from_diagram(diagram))
    }

    fn draft(&self) -> Option<WorkDraft> {
        let file: DiagramFile = JsonFile::read(self.draft.as_deref()?).ok()??;
        file.into_draft().ok()
    }

    fn keep_draft(&self, draft: &WorkDraft) -> Result<(), Failure> {
        let path = self.draft.as_deref().ok_or(Failure::Storage)?;
        JsonFile::write(path, &DiagramFile::from_draft(draft))
    }

    fn forget_draft(&self) {
        if let Some(path) = &self.draft {
            // It fails when there is none, which is what we want.
            let _ = fs::remove_file(path);
        }
    }

    fn recents(&self) -> Vec<PathBuf> {
        let read = self.recents.as_deref().and_then(|path| JsonFile::read(path).ok().flatten());
        read.unwrap_or_default()
    }

    fn keep_recents(&self, paths: &[PathBuf]) {
        if let Some(path) = &self.recents {
            // Without the list the files are still there.
            let _ = JsonFile::write(path, &paths);
        }
    }
}
