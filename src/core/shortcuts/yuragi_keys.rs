use std::collections::BTreeMap;

use egui::{Context, Event, Id, Key, KeyboardShortcut, Modifiers, Ui};
use serde::{Deserialize, Serialize};

use super::YuragiAction;

/// The keys of each action, with the ones that the person changed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct YuragiKeys(BTreeMap<YuragiAction, KeyboardShortcut>);

/// Some keys as they are written in a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeysEntry {
    key: String,
    #[serde(default)]
    command: bool,
    #[serde(default)]
    shift: bool,
    #[serde(default)]
    alt: bool,
}

impl YuragiKeys {
    /// Leaves out what this app does not know, or cannot be used.
    #[must_use]
    pub fn from_entries(entries: &BTreeMap<String, KeysEntry>) -> Self {
        let mut keys = Self::default();
        for action in YuragiAction::ALL {
            let Some(entry) = entries.get(&name(action)) else { continue };
            let Some(key) = Key::from_name(&entry.key) else { continue };
            let command = if entry.command { Modifiers::COMMAND } else { Modifiers::NONE };
            let modifiers = Modifiers { shift: entry.shift, alt: entry.alt, ..command };
            let chosen = KeyboardShortcut::new(modifiers, key);
            if Self::can_be_used(&chosen) && keys.user_of(action, &chosen).is_none() {
                keys.set(action, chosen);
            }
        }
        keys
    }

    #[must_use]
    pub fn entries(&self) -> BTreeMap<String, KeysEntry> {
        let entries = self.0.iter().map(|(action, keys)| {
            let KeyboardShortcut { modifiers, logical_key } = keys;
            let entry = KeysEntry {
                key: logical_key.name().to_owned(),
                command: modifiers.command,
                shift: modifiers.shift,
                alt: modifiers.alt,
            };
            (name(*action), entry)
        });
        entries.collect()
    }

    #[must_use]
    pub fn of(&self, action: YuragiAction) -> KeyboardShortcut {
        self.0.get(&action).copied().unwrap_or(action.first_keys())
    }

    #[must_use]
    pub fn is_changed(&self, action: YuragiAction) -> bool {
        self.0.contains_key(&action)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn set(&mut self, action: YuragiAction, keys: KeyboardShortcut) {
        if keys == action.first_keys() {
            self.0.remove(&action);
        } else {
            self.0.insert(action, keys);
        }
    }

    /// The other action that has those keys.
    #[must_use]
    pub fn user_of(&self, action: YuragiAction, keys: &KeyboardShortcut) -> Option<YuragiAction> {
        let others = YuragiAction::ALL.into_iter().filter(|other| *other != action);
        others.into_iter().find(|other| self.of(*other) == *keys)
    }

    /// Two actions change their keys with each other, so none is left without.
    pub fn exchange(&mut self, action: YuragiAction, other: YuragiAction) {
        let (one, two) = (self.of(action), self.of(other));
        self.set(action, two);
        self.set(other, one);
    }

    /// Letters write, Tab and the arrows move, and Ctrl with C, X and V are
    /// for copies in every program.
    #[must_use]
    pub fn can_be_used(keys: &KeyboardShortcut) -> bool {
        let KeyboardShortcut { modifiers, logical_key: key } = keys;
        let moves = matches!(
            key,
            Key::Tab
                | Key::Escape
                | Key::Enter
                | Key::Space
                | Key::ArrowUp
                | Key::ArrowDown
                | Key::ArrowLeft
                | Key::ArrowRight
        );
        let copies = matches!(key, Key::C | Key::X | Key::V | Key::Copy | Key::Cut | Key::Paste);
        let is_function = is_function(*key);
        let has_help = modifiers.command || modifiers.alt;
        !moves && !(copies && modifiers.command) && (has_help || is_function)
    }

    /// Makes them the ones of the app. They are asked for at every frame.
    pub fn install(&self, ctx: &Context) {
        ctx.data_mut(|data| data.insert_temp(id(), self.clone()));
    }

    fn current(ctx: &Context) -> Self {
        ctx.data(|data| data.get_temp(id())).unwrap_or_default()
    }

    /// The keys of an action now.
    #[must_use]
    pub fn now(ctx: &Context, action: YuragiAction) -> KeyboardShortcut {
        Self::current(ctx).of(action)
    }

    /// Some keys as a person reads them: with the sign that is on the key.
    #[must_use]
    pub fn words(ctx: &Context, keys: &KeyboardShortcut) -> String {
        let written = ctx.format_shortcut(keys);
        let (name, sign) = (keys.logical_key.name(), keys.logical_key.symbol_or_name());
        match written.strip_suffix(name) {
            // The arrows and others like them are not in the fonts.
            Some(rest) if sign.is_ascii() => rest.to_owned() + sign,
            _ => written,
        }
    }

    /// Asks for an action as if its keys were pressed, from a menu. Who knows it
    /// answers in the next picture.
    pub fn ask(ctx: &Context, action: YuragiAction) {
        let now = ctx.cumulative_frame_nr();
        ctx.data_mut(|data| data.insert_temp(wish(), Some((action, now))));
        ctx.request_repaint();
    }

    /// Says it once. What nobody answered soon is forgotten.
    #[must_use]
    pub fn was_asked(ctx: &Context, action: YuragiAction) -> bool {
        let now = ctx.cumulative_frame_nr();
        ctx.data_mut(|data| {
            let wished: &mut Option<(YuragiAction, u64)> = data.get_temp_mut_or_default(wish());
            let is_it = wished.is_some_and(|(one, since)| one == action && now <= since + SOON);
            if is_it {
                *wished = None;
            }
            is_it
        })
    }

    /// Whether they were pressed in this frame. Nobody else will see them.
    #[must_use]
    pub fn pressed(ui: &Ui, action: YuragiAction) -> bool {
        if Self::was_asked(ui.ctx(), action) {
            return true;
        }
        let keys = Self::current(ui.ctx());
        let other = action.other_keys();
        let other = other.filter(|other| keys.user_of(action, other).is_none());
        let used = [Some(keys.of(action)), other];
        ui.input_mut(|input| {
            let before = input.events.len();
            input.events.retain(|event| {
                !used.iter().flatten().any(|keys| {
                    matches!(event, Event::Key {
                    key, pressed: true, modifiers, ..
                } if key == &keys.logical_key && are_same(*modifiers, keys))
                })
            });
            input.events.len() < before
        })
    }
}

/// The exact ones, or Ctrl and S would answer to Ctrl, Shift and S. A sign
/// can need Shift only to be written.
fn are_same(pressed: Modifiers, keys: &KeyboardShortcut) -> bool {
    let wanted = keys.modifiers;
    let name = keys.logical_key.name();
    let is_sign = !is_function(keys.logical_key) && name.len() > 1;
    (pressed.command || pressed.ctrl) == wanted.command
        && pressed.alt == wanted.alt
        && (pressed.shift == wanted.shift || is_sign)
}

const fn is_function(key: Key) -> bool {
    matches!(
        key,
        Key::F1
            | Key::F2
            | Key::F3
            | Key::F4
            | Key::F5
            | Key::F6
            | Key::F7
            | Key::F8
            | Key::F9
            | Key::F10
            | Key::F11
            | Key::F12
            | Key::Delete
            | Key::Backspace
            | Key::Insert
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown
    )
}

/// As it is written in a file.
fn name(action: YuragiAction) -> String {
    let written = serde_json::to_value(action).ok();
    written.and_then(|value| value.as_str().map(str::to_owned)).unwrap_or_default()
}

/// How many pictures an action waits for its answer.
const SOON: u64 = 4;

fn wish() -> Id {
    Id::unique("yuragi_wish")
}

fn id() -> Id {
    Id::unique("yuragi_keys")
}
