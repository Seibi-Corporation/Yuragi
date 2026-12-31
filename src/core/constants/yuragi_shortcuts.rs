use egui::{Key, KeyboardShortcut, Modifiers};

/// The keys that nobody can change, because every program has them.
pub struct YuragiShortcuts;

impl YuragiShortcuts {
    pub const CANCEL: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Escape);
    pub const NEW_LINE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter);
}
