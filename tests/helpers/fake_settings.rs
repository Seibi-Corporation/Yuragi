use std::cell::RefCell;
use std::rc::Rc;

use yuragi::core::errors::Failure;
use yuragi::features::settings::{AppSettings, SettingsRepository};

/// Settings that live in the test, and can refuse to be saved.
#[derive(Clone, Default)]
pub struct FakeSettings {
    pub stored: Rc<RefCell<AppSettings>>,
    pub saves: Rc<RefCell<u32>>,
    /// It can be read, but not written.
    pub broken: bool,
}

impl FakeSettings {
    pub fn with(settings: AppSettings) -> Self {
        Self { stored: Rc::new(RefCell::new(settings)), ..Self::default() }
    }
}

impl SettingsRepository for FakeSettings {
    fn load(&self) -> Result<AppSettings, Failure> {
        Ok(self.stored.borrow().clone())
    }

    fn save(&self, settings: &AppSettings) -> Result<(), Failure> {
        if self.broken {
            return Err(Failure::Storage);
        }
        *self.stored.borrow_mut() = settings.clone();
        *self.saves.borrow_mut() += 1;
        Ok(())
    }
}
