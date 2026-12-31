//! What a person prefers: theme and language.

mod data;
mod ui;

pub use data::models::{AppSettings, Appearance, Motion};
pub use data::repositories::{FileSettingsRepository, SettingsRepository};
pub use ui::state::SettingsState;
pub use ui::widgets::SettingsControls;
