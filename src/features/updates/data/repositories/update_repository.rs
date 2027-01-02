use egui::Context;

use super::super::models::{News, Reminder};
use crate::core::errors::Failure;

/// Where the versions come from, and what is remembered of them.
pub trait UpdateRepository {
    /// Asks for the last version, apart from the window.
    fn look(&mut self, ctx: &Context);
    /// What it says and if it is mandatory, once.
    fn found(&mut self, ctx: &Context) -> Option<Result<(News, bool), Failure>>;
    /// Asks for the installer of a version.
    fn bring(&mut self, ctx: &Context);
    /// Once, when it is here and it is the one of these news.
    fn brought(&mut self, news: &News) -> Option<Result<(), Failure>>;
    /// The app was installed, so it can be changed by itself. If not, the
    /// person does it, from the page.
    fn can_install(&self) -> bool;
    /// Starts what was brought. The app has to be closing.
    fn install(&self) -> Result<(), Failure>;
    fn reminder(&self) -> Reminder;
    fn remember(&self, reminder: Reminder) -> Result<(), Failure>;
    /// Seconds since 1970.
    fn now(&self) -> u64;
}
