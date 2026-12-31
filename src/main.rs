//! Picks the implementations and opens the window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use yuragi::app::{self, YuragiApp};
use yuragi::core::config::AppEnvironment;
use yuragi::core::platform::AppPaths;
use yuragi::features::settings::{FileSettingsRepository, SettingsRepository, SettingsState};

fn main() -> eframe::Result {
    let repository: Box<dyn SettingsRepository> =
        Box::new(FileSettingsRepository::new(AppPaths::settings_file()));
    let settings = SettingsState::load(repository);
    app::run(|ctx| YuragiApp::new(ctx, settings, AppEnvironment::current()))
}
