use egui::{Key, KeyboardShortcut, Modifiers};

/// The keys of every action. `COMMAND` is Ctrl, or ⌘ on a Mac.
pub struct YuragiShortcuts;

impl YuragiShortcuts {
    pub const NEW: KeyboardShortcut = command(Key::N);
    pub const OPEN: KeyboardShortcut = command(Key::O);
    pub const SAVE: KeyboardShortcut = command(Key::S);
    pub const SAVE_AS: KeyboardShortcut = command_shift(Key::S);
    /// Starts and stops using the diagram.
    pub const TEST: KeyboardShortcut = plain(Key::F5);
    pub const FULL_SCREEN: KeyboardShortcut = plain(Key::F11);
    /// The panel where a person makes animations.
    pub const ANIMATIONS: KeyboardShortcut = command(Key::M);
    pub const UNDO: KeyboardShortcut = command(Key::Z);
    pub const REDO: KeyboardShortcut = command_shift(Key::Z);
    /// The other one that people try.
    pub const REDO_ALTERNATE: KeyboardShortcut = command(Key::Y);
    pub const GROUP: KeyboardShortcut = command(Key::G);
    pub const UNGROUP: KeyboardShortcut = command_shift(Key::G);
    pub const DUPLICATE: KeyboardShortcut = command(Key::D);
    pub const SELECT_ALL: KeyboardShortcut = command(Key::A);
    pub const CONNECT: KeyboardShortcut = command(Key::L);
    pub const FRONT: KeyboardShortcut = command(Key::CloseBracket);
    pub const SEND_BACK: KeyboardShortcut = command(Key::OpenBracket);
    pub const DELETE: KeyboardShortcut = plain(Key::Delete);
    pub const DELETE_ALTERNATE: KeyboardShortcut = plain(Key::Backspace);
    pub const ZOOM_IN: KeyboardShortcut = command(Key::Plus);
    /// Plus without Shift, on most keyboards.
    pub const ZOOM_IN_ALTERNATE: KeyboardShortcut = command(Key::Equals);
    pub const ZOOM_OUT: KeyboardShortcut = command(Key::Minus);
    pub const ZOOM_RESET: KeyboardShortcut = command(Key::Num0);
    pub const FIT: KeyboardShortcut = command(Key::Num1);
    pub const WRITE: KeyboardShortcut = plain(Key::F2);
    pub const CANCEL: KeyboardShortcut = plain(Key::Escape);
    pub const NEW_LINE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter);
}

const fn plain(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::NONE, key)
}

const fn command(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, key)
}

const fn command_shift(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), key)
}
