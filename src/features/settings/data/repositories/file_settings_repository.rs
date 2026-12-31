use std::path::PathBuf;

use super::super::models::AppSettings;
use super::SettingsRepository;
use crate::core::errors::Failure;
use crate::core::storage::JsonFile;

/// Settings in a file of the computer.
pub struct FileSettingsRepository {
    path: Option<PathBuf>,
}

impl FileSettingsRepository {
    /// With no path every save fails, and the app says so.
    #[must_use]
    pub const fn new(path: Option<PathBuf>) -> Self {
        Self { path }
    }
}

impl SettingsRepository for FileSettingsRepository {
    fn load(&self) -> Result<AppSettings, Failure> {
        let path = self.path.as_deref().ok_or(Failure::Storage)?;
        Ok(JsonFile::read(path)?.unwrap_or_default())
    }

    fn save(&self, settings: &AppSettings) -> Result<(), Failure> {
        let path = self.path.as_deref().ok_or(Failure::Storage)?;
        JsonFile::write(path, settings)
    }
}
