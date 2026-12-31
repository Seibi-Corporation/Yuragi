use yuragi::core::errors::Failure;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::{AppSettings, Appearance, Motion, SettingsState};

use crate::helpers::fake_settings::FakeSettings;

#[test]
fn a_choice_counts_at_once_and_is_stored() {
    let repository = FakeSettings::default();
    let mut state = SettingsState::load(Box::new(repository.clone()));
    state.set_appearance(Appearance::Dark);
    state.set_language(AppLanguage::Spanish);
    state.set_motion(Motion::Reduced);
    assert_eq!((state.appearance(), state.language()), (Appearance::Dark, AppLanguage::Spanish));
    assert_eq!(
        *repository.stored.borrow(),
        AppSettings {
            appearance: Appearance::Dark,
            language: Some(AppLanguage::Spanish),
            motion: Motion::Reduced,
            ..AppSettings::default()
        }
    );
    assert_eq!(*repository.saves.borrow(), 3);
}

#[test]
fn a_choice_that_cannot_be_stored_still_counts_and_says_so() {
    let repository = FakeSettings { broken: true, ..FakeSettings::default() };
    let mut state = SettingsState::load(Box::new(repository));
    assert_eq!(state.failure(), None);
    state.set_appearance(Appearance::Dark);
    assert_eq!(state.appearance(), Appearance::Dark);
    assert_eq!(state.failure(), Some(Failure::Storage));
}

#[test]
fn it_starts_as_it_was_left() {
    let stored = AppSettings { appearance: Appearance::HighContrast, ..AppSettings::default() };
    let state = SettingsState::load(Box::new(FakeSettings::with(stored)));
    assert_eq!(state.appearance(), Appearance::HighContrast);
}
