use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use yuragi::core::errors::Failure;
use yuragi::features::editor::{Library, WidgetRepository};

/// Widgets that live in the test.
#[derive(Clone, Default)]
pub struct FakeWidgets {
    pub stored: Rc<RefCell<Library>>,
    /// The files that people send to each other.
    pub shared: Rc<RefCell<BTreeMap<PathBuf, Library>>>,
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

    fn bring(&self, path: &Path) -> Result<Library, Failure> {
        self.shared.borrow().get(path).cloned().ok_or(Failure::Unreadable)
    }

    fn share(&self, path: &Path, library: &Library) -> Result<(), Failure> {
        self.shared.borrow_mut().insert(path.to_owned(), library.clone());
        Ok(())
    }
}
