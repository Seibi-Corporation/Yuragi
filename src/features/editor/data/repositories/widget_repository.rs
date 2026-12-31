use super::super::models::Widget;
use crate::core::errors::Failure;

/// Keeps the widgets of a person, apart from any diagram.
pub trait WidgetRepository {
    /// None the first time.
    fn load(&self) -> Result<Vec<Widget>, Failure>;
    fn save(&self, widgets: &[Widget]) -> Result<(), Failure>;
}
