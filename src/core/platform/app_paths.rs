use std::path::PathBuf;

use directories::ProjectDirs;

use crate::core::constants::FileNames;

/// Where the app keeps its files.
pub struct AppPaths;

impl AppPaths {
    /// `None` when the computer gives no folder for settings.
    #[must_use]
    pub fn settings_file() -> Option<PathBuf> {
        ProjectDirs::from("", "", FileNames::FOLDER)
            .map(|folders| folders.config_dir().join(FileNames::SETTINGS))
    }
}
