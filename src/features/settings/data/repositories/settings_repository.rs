use super::super::models::AppSettings;
use crate::core::errors::Failure;

/// Keeps the settings between one use and the next.
pub trait SettingsRepository {
    /// The stored settings, or the defaults the first time.
    fn load(&self) -> Result<AppSettings, Failure>;
    fn save(&self, settings: &AppSettings) -> Result<(), Failure>;
}
