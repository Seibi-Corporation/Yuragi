//! New versions that come from nowhere.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use egui::Context;
use yuragi::core::errors::Failure;
use yuragi::features::updates::{News, Reminder, UpdateDesk, UpdateRepository};

use super::{AppHarness, Scene};

#[derive(Clone)]
pub struct FakeUpdates {
    pub version: Rc<RefCell<String>>,
    pub is_mandatory: Rc<Cell<bool>>,
    pub can_install: bool,
    pub now: Rc<Cell<u64>>,
    pub reminder: Rc<Cell<Reminder>>,
    /// What comes when the installer is asked for. Nothing, while it is on its way.
    pub comes: Rc<Cell<Option<Result<(), Failure>>>>,
    pub looks: Rc<Cell<u32>>,
    pub is_installed: Rc<Cell<bool>>,
    pub waits: Rc<Cell<bool>>,
}

impl Default for FakeUpdates {
    fn default() -> Self {
        Self {
            version: Rc::new(RefCell::new("99.0.1".to_owned())),
            is_mandatory: Rc::default(),
            can_install: true,
            now: Rc::new(Cell::new(1_000_000)),
            reminder: Rc::default(),
            comes: Rc::new(Cell::new(Some(Ok(())))),
            looks: Rc::default(),
            is_installed: Rc::default(),
            waits: Rc::default(),
        }
    }
}

impl UpdateRepository for FakeUpdates {
    fn look(&mut self, _: &Context) {
        self.looks.set(self.looks.get() + 1);
        self.waits.set(true);
    }

    fn found(&mut self, _: &Context) -> Option<Result<(News, bool), Failure>> {
        let version = self.version.borrow().clone();
        let news = News { version, ..News::default() };
        self.waits.take().then(|| Ok((news, self.is_mandatory.get())))
    }

    fn bring(&mut self, _: &Context) {}

    fn brought(&mut self, _: &News) -> Option<Result<(), Failure>> {
        self.comes.get()
    }

    fn can_install(&self) -> bool {
        self.can_install
    }

    fn install(&self) -> Result<(), Failure> {
        self.is_installed.set(true);
        Ok(())
    }

    fn reminder(&self) -> Reminder {
        self.reminder.get()
    }

    fn remember(&self, reminder: Reminder) -> Result<(), Failure> {
        self.reminder.set(reminder);
        Ok(())
    }

    fn now(&self) -> u64 {
        self.now.get()
    }
}

impl Scene {
    pub fn open_update(self) -> AppHarness {
        self.open_with_updates(FakeUpdates::default())
    }

    pub fn open_mandatory_update(self) -> AppHarness {
        let updates = FakeUpdates::default();
        updates.is_mandatory.set(true);
        self.open_with_updates(updates)
    }

    pub fn open_with_updates(self, updates: FakeUpdates) -> AppHarness {
        let mut harness = self.open();
        harness.state_mut().set_updates(UpdateDesk::new(Box::new(updates)));
        harness.run();
        harness
    }
}
