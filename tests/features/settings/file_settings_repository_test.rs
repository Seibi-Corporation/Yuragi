use std::fs;

use yuragi::core::errors::Failure;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::{
    AppSettings, Appearance, FileSettingsRepository, Motion, SettingsRepository,
};

const CHOSEN: AppSettings = AppSettings {
    appearance: Appearance::HighContrast,
    language: Some(AppLanguage::Spanish),
    motion: Motion::Reduced,
    shortcuts: std::collections::BTreeMap::new(),
};

#[test]
fn what_is_saved_is_read_back() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("new").join("settings.json");
    let repository = FileSettingsRepository::new(Some(path.clone()));
    assert_eq!(repository.load(), Ok(AppSettings::default()), "the first time");
    assert_eq!(repository.save(&CHOSEN), Ok(()));
    assert_eq!(FileSettingsRepository::new(Some(path.clone())).load(), Ok(CHOSEN));
    let left: Vec<_> = fs::read_dir(path.parent().unwrap()).unwrap().collect();
    assert_eq!(left.len(), 1, "the copy is not left behind");
}

#[test]
fn a_broken_file_or_no_folder_is_a_failure_not_a_crash() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.json");
    fs::write(&path, "{ half").unwrap();
    assert_eq!(FileSettingsRepository::new(Some(path)).load(), Err(Failure::Unreadable));
    let nowhere = FileSettingsRepository::new(None);
    assert_eq!(nowhere.load(), Err(Failure::Storage));
    assert_eq!(nowhere.save(&CHOSEN), Err(Failure::Storage));
}
