//! A new version of the app: it says so, brings it and puts it in place.

mod data;
mod ui;

pub use data::models::{News, Reminder, Version};
pub use data::repositories::{FileUpdateRepository, UpdateRepository};
pub use ui::state::{UpdateDesk, UpdateStage};
pub use ui::widgets::{UpdateAction, UpdateWindow};
