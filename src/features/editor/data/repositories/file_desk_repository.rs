use std::path::PathBuf;

use super::super::models::Desk;
use super::DeskRepository;
use crate::core::storage::JsonFile;

/// The desk in a file of the computer.
pub struct FileDeskRepository {
    path: Option<PathBuf>,
}

impl FileDeskRepository {
    #[must_use]
    pub const fn new(path: Option<PathBuf>) -> Self {
        Self { path }
    }
}

impl DeskRepository for FileDeskRepository {
    fn load(&self) -> Desk {
        let read = self.path.as_deref().and_then(|path| JsonFile::read(path).ok().flatten());
        read.filter(Desk::is_right).unwrap_or_default()
    }

    fn save(&self, desk: &Desk) {
        if let Some(path) = &self.path {
            // The next time it is as it came, and that is all.
            let _ = JsonFile::write(path, desk);
        }
    }
}
