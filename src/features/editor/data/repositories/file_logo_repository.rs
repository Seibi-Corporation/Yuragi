use std::fs::{self, File};
use std::path::{Path, PathBuf};

use super::super::services::LogoPack;
use super::PackRepository;
use crate::core::errors::Failure;
use crate::core::storage::JsonFile;

/// The logos of a person, in a file of their computer.
pub struct FileLogoRepository {
    path: Option<PathBuf>,
}

impl FileLogoRepository {
    /// With no path they are used, and forgotten when the app closes.
    #[must_use]
    pub const fn new(path: Option<PathBuf>) -> Self {
        Self { path }
    }
}

impl PackRepository<LogoPack> for FileLogoRepository {
    fn load(&self) -> Option<LogoPack> {
        JsonFile::read(self.path.as_deref()?).ok()?
    }

    /// A pack is not written until the ones of the person are in it.
    fn bring(&self, path: &Path) -> Result<LogoPack, Failure> {
        LogoPack::read(File::open(path).map_err(|_| Failure::Storage)?)
    }

    fn keep(&self, pack: &LogoPack) -> Result<(), Failure> {
        match &self.path {
            Some(path) => JsonFile::write(path, pack),
            None => Ok(()),
        }
    }

    fn forget(&self) {
        if let Some(path) = &self.path {
            // It is not there when there was no pack.
            let _ = fs::remove_file(path);
        }
    }
}
