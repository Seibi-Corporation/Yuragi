use std::cell::RefCell;
use std::rc::Rc;

use yuragi::core::errors::Failure;
use yuragi::features::editor::{Library, WidgetRepository};

/// Widgets that live in the test.
#[derive(Clone, Default)]
pub struct FakeWidgets {
    pub stored: Rc<RefCell<Library>>,
    /// The file is there and cannot be understood.
    pub unreadable: bool,
}

impl WidgetRepository for FakeWidgets {
    fn load(&self) -> Result<Library, Failure> {
        if self.unreadable { Err(Failure::Unreadable) } else { Ok(self.stored.borrow().clone()) }
    }

    fn save(&self, library: &Library) -> Result<(), Failure> {
        *self.stored.borrow_mut() = library.clone();
        Ok(())
    }
}
