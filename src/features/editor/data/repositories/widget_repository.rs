use super::super::models::Library;
use crate::core::errors::Failure;

/// Keeps the widgets and curves of a person, apart from any diagram.
pub trait WidgetRepository {
    /// An empty one the first time.
    fn load(&self) -> Result<Library, Failure>;
    fn save(&self, library: &Library) -> Result<(), Failure>;
}
