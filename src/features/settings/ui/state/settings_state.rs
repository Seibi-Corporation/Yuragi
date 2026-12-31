use super::super::super::data::models::{AppSettings, Appearance, Motion};
use super::super::super::data::repositories::SettingsRepository;
use crate::core::errors::Failure;
use crate::core::l10n::AppLanguage;
use crate::core::platform::system_language;

/// The settings while the app is open. A choice counts at once, even when it
/// cannot be stored; then `failure` says so.
pub struct SettingsState {
    repository: Box<dyn SettingsRepository>,
    settings: AppSettings,
    failure: Option<Failure>,
}

impl SettingsState {
    #[must_use]
    pub fn load(repository: Box<dyn SettingsRepository>) -> Self {
        // A file that cannot be read starts again with the defaults.
        let settings = repository.load().unwrap_or_default();
        Self { repository, settings, failure: None }
    }

    #[must_use]
    pub const fn appearance(&self) -> Appearance {
        self.settings.appearance
    }

    #[must_use]
    pub const fn motion(&self) -> Motion {
        self.settings.motion
    }

    #[must_use]
    pub fn language(&self) -> AppLanguage {
        self.settings.language.unwrap_or_else(system_language)
    }

    /// Why the last choice was not stored.
    #[must_use]
    pub const fn failure(&self) -> Option<Failure> {
        self.failure
    }

    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.settings.appearance = appearance;
        self.store();
    }

    pub fn set_motion(&mut self, motion: Motion) {
        self.settings.motion = motion;
        self.store();
    }

    pub fn set_language(&mut self, language: AppLanguage) {
        self.settings.language = Some(language);
        self.store();
    }

    fn store(&mut self) {
        self.failure = self.repository.save(&self.settings).err();
    }
}
