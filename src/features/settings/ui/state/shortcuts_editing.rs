use egui::{Event, Key, KeyboardShortcut, Modifiers, Ui};

use super::SettingsState;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};

/// The panel of the shortcuts while it is open.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShortcutsEditing {
    pub search: String,
    /// The action that waits for its new keys.
    pub waiting: Option<YuragiAction>,
    pub doubt: Option<Doubt>,
    /// It has to come into view once.
    pub is_new: bool,
}

/// Why the last keys were not taken.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Doubt {
    /// These keys are not for this.
    Refused { action: YuragiAction, keys: KeyboardShortcut },
    /// Another action has them.
    Taken { action: YuragiAction, keys: KeyboardShortcut, by: YuragiAction },
}

impl SettingsState {
    /// Gives an action the keys that the person presses now.
    pub fn listen(&mut self, ui: &Ui) {
        let Some(action) = self.shortcuts.as_ref().and_then(|open| open.waiting) else { return };
        let Some(keys) = ui.input_mut(|input| {
            let keys = input.events.iter().find_map(pressed);
            input.events.retain(|event| !matches!(event, Event::Key { .. }));
            keys
        }) else {
            return;
        };
        self.assign(action, keys);
    }

    pub fn assign(&mut self, action: YuragiAction, keys: KeyboardShortcut) {
        let doubt = if keys == KeyboardShortcut::new(Modifiers::NONE, Key::Escape) {
            None
        } else if !YuragiKeys::can_be_used(&keys) {
            Some(Doubt::Refused { action, keys })
        } else if let Some(by) = self.keys().user_of(action, &keys) {
            Some(Doubt::Taken { action, keys, by })
        } else {
            self.change_keys(|all| all.set(action, keys));
            None
        };
        if let Some(open) = &mut self.shortcuts {
            open.waiting = None;
            open.doubt = doubt;
            open.is_new = doubt.is_some();
        }
    }
}

/// The keys of an event. The computer tells of the ones that copy apart.
fn pressed(event: &Event) -> Option<KeyboardShortcut> {
    let command = |key| Some(KeyboardShortcut::new(Modifiers::COMMAND, key));
    match event {
        Event::Key { key, pressed: true, repeat: false, modifiers, .. } => {
            let has_command = modifiers.command || modifiers.ctrl;
            let help = if has_command { Modifiers::COMMAND } else { Modifiers::NONE };
            let modifiers = Modifiers { shift: modifiers.shift, alt: modifiers.alt, ..help };
            Some(KeyboardShortcut::new(modifiers, *key))
        }
        Event::Copy => command(Key::C),
        Event::Cut => command(Key::X),
        Event::Paste(_) => command(Key::V),
        _ => None,
    }
}
