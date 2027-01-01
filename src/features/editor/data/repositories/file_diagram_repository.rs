use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::super::models::{Diagram, WorkDraft};
use super::super::services::{DiagramFile, Drawio};
use super::{DiagramRepository, FileVersions};
use crate::core::constants::FileNames;
use crate::core::errors::Failure;
use crate::core::storage::JsonFile;

/// Diagrams in files of the computer.
pub struct FileDiagramRepository {
    draft: Option<PathBuf>,
    recents: Option<PathBuf>,
    versions: Option<FileVersions>,
}

impl FileDiagramRepository {
    /// `draft` is the file of the unsaved work. Without it there is none.
    #[must_use]
    pub const fn new(draft: Option<PathBuf>) -> Self {
        Self { draft, recents: None, versions: None }
    }

    /// The folder where each version of a file stays.
    #[must_use]
    pub fn with_versions(mut self, folder: Option<PathBuf>) -> Self {
        self.versions = folder.map(FileVersions::new);
        self
    }

    /// It is a file of the app, and not the one of another tool.
    #[must_use]
    pub fn is_own(path: &Path) -> bool {
        let others = &FileNames::OTHERS[1..];
        let ending = path.extension().and_then(|ending| ending.to_str()).map(str::to_lowercase);
        let stem = path.file_stem().and_then(|stem| Path::new(stem).extension());
        let is_other = |one: &str| others.contains(&one);
        !ending.as_deref().is_some_and(is_other)
            && !stem.and_then(|stem| stem.to_str()).is_some_and(is_other)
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
        if !Self::is_own(path) {
            return Drawio::read(&fs::read(path).map_err(|_| Failure::Storage)?);
        }
        let file: DiagramFile = JsonFile::read(path)?.ok_or(Failure::Storage)?;
        file.into_draft().map(|draft| draft.diagram)
    }

    fn save(&self, path: &Path, diagram: &Diagram) -> Result<(), Failure> {
        if let Some(versions) = &self.versions
            && versions.of(path).is_empty()
            && let Ok(was) = fs::metadata(path).and_then(|file| file.modified())
        {
            // How it was before the app kept versions of it.
            let _ = versions.keep(path, was);
        }
        JsonFile::write(path, &DiagramFile::from_diagram(diagram))?;
        if let Some(versions) = &self.versions {
            // The file is saved, which is what the person asked for.
            let _ = versions.keep(path, SystemTime::now());
        }
        Ok(())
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

    fn versions(&self, path: &Path) -> Vec<SystemTime> {
        self.versions.as_ref().map(|versions| versions.of(path)).unwrap_or_default()
    }

    fn version(&self, path: &Path, when: SystemTime) -> Result<Diagram, Failure> {
        let versions = self.versions.as_ref().ok_or(Failure::Storage)?;
        self.open(&versions.file(path, when))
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
