use std::cell::RefCell;
use std::rc::Rc;

use yuragi::core::errors::Failure;
use yuragi::features::editor::{Widget, WidgetRepository};

/// Widgets that live in the test.
#[derive(Clone, Default)]
pub struct FakeWidgets {
    pub stored: Rc<RefCell<Vec<Widget>>>,
    /// The file is there and cannot be understood.
    pub unreadable: bool,
}

impl WidgetRepository for FakeWidgets {
    fn load(&self) -> Result<Vec<Widget>, Failure> {
        if self.unreadable { Err(Failure::Unreadable) } else { Ok(self.stored.borrow().clone()) }
    }

    fn save(&self, widgets: &[Widget]) -> Result<(), Failure> {
        *self.stored.borrow_mut() = widgets.to_vec();
        Ok(())
    }
}
