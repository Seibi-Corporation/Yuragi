use std::path::PathBuf;

use super::super::models::Widget;
use super::super::services::WidgetsFile;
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
    fn load(&self) -> Result<Vec<Widget>, Failure> {
        let path = self.path.as_deref().ok_or(Failure::Storage)?;
        let file: WidgetsFile = JsonFile::read(path)?.unwrap_or_default();
        file.into_widgets()
    }

    fn save(&self, widgets: &[Widget]) -> Result<(), Failure> {
        let path = self.path.as_deref().ok_or(Failure::Storage)?;
        JsonFile::write(path, &WidgetsFile::from_widgets(widgets))
    }
}
