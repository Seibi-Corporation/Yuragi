use std::path::PathBuf;

use directories::ProjectDirs;

use crate::core::constants::FileNames;

/// Where the app keeps its files.
pub struct AppPaths;

impl AppPaths {
    /// `None` when the computer gives no folder for settings.
    #[must_use]
    pub fn settings_file() -> Option<PathBuf> {
        folders().map(|folders| folders.config_dir().join(FileNames::SETTINGS))
    }

    /// Where the panels are. `None` when the computer gives no folder.
    #[must_use]
    pub fn desk_file() -> Option<PathBuf> {
        folders().map(|folders| folders.config_dir().join(FileNames::DESK))
    }

    /// `None` when the computer gives no folder for data.
    #[must_use]
    pub fn widgets_file() -> Option<PathBuf> {
        folders().map(|folders| folders.data_dir().join(FileNames::WIDGETS))
    }

    /// `None` when the computer gives no folder for data.
    #[must_use]
    pub fn textures_folder() -> Option<PathBuf> {
        folders().map(|folders| folders.data_local_dir().join(FileNames::TEXTURES_FOLDER))
    }

    /// `None` when the computer gives no folder for data.
    #[must_use]
    pub fn logos_file() -> Option<PathBuf> {
        folders().map(|folders| folders.data_local_dir().join(FileNames::LOGOS_KEPT))
    }

    /// `None` when the computer gives no folder for data.
    #[must_use]
    pub fn draft_file() -> Option<PathBuf> {
        folders().map(|folders| folders.data_local_dir().join(FileNames::DRAFT))
    }

    /// Where a new version waits. `None` when there is no folder for data.
    #[must_use]
    pub fn updates_folder() -> Option<PathBuf> {
        folders().map(|folders| folders.data_local_dir().join(FileNames::UPDATES))
    }

    /// `None` when the computer gives no folder for data.
    #[must_use]
    pub fn crashes_file() -> Option<PathBuf> {
        folders().map(|folders| folders.data_local_dir().join(FileNames::CRASHES))
    }

    /// `None` when the computer gives no folder for data.
    #[must_use]
    pub fn recents_file() -> Option<PathBuf> {
        folders().map(|folders| folders.data_local_dir().join(FileNames::RECENTS))
    }

    /// `None` when the computer gives no folder for data.
    #[must_use]
    pub fn versions_folder() -> Option<PathBuf> {
        folders().map(|folders| folders.data_local_dir().join(FileNames::VERSIONS))
    }
}

fn folders() -> Option<ProjectDirs> {
    ProjectDirs::from("", "", FileNames::FOLDER)
}
