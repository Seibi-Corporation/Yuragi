use std::path::{Path, PathBuf};

use super::super::models::Library;
use super::super::services::LibraryFile;
use super::WidgetRepository;
use crate::core::errors::Failure;
use crate::core::storage::JsonFile;

/// Widgets in a file of the computer.
pub struct FileWidgetRepository {
    path: Option<PathBuf>,
}

impl FileWidgetRepository {
    /// With no path every save fails, and the app says so.
    #[must_use]
    pub const fn new(path: Option<PathBuf>) -> Self {
        Self { path }
    }
}

impl WidgetRepository for FileWidgetRepository {
    fn load(&self) -> Result<Library, Failure> {
        let path = self.path.as_deref().ok_or(Failure::Storage)?;
        let file: LibraryFile = JsonFile::read(path)?.unwrap_or_default();
        file.into_library()
    }

    fn save(&self, library: &Library) -> Result<(), Failure> {
        let path = self.path.as_deref().ok_or(Failure::Storage)?;
        JsonFile::write(path, &LibraryFile::from_library(library))
    }

    fn bring(&self, path: &Path) -> Result<Library, Failure> {
        let file: LibraryFile = JsonFile::read(path)?.ok_or(Failure::Storage)?;
        file.into_library()
    }

    fn share(&self, path: &Path, library: &Library) -> Result<(), Failure> {
        JsonFile::write(path, &LibraryFile::from_library(library))
    }
}
