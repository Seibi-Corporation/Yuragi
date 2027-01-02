use egui::{Key, KeyboardShortcut, Modifiers};
use serde::{Deserialize, Serialize};

use crate::core::l10n::YuragiTexts;

/// Everything that has keys of its own, which a person can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YuragiAction {
    Find,
    Menu,
    New,
    Open,
    Save,
    SaveAs,
    Versions,
    Test,
    FullScreen,
    Animations,
    Film,
    Studio,
    Present,
    Video,
    Export,
    Record,
    FromText,
    Formula,
    MindMap,
    Arrange,
    Blocks,
    Library,
    Learn,
    Shortcuts,
    Undo,
    Redo,
    Write,
    Points,
    SelectAll,
    Duplicate,
    Delete,
    Connect,
    Group,
    Ungroup,
    Front,
    SendBack,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Fit,
    NextPage,
    PageBefore,
    Layers,
    Map,
    Lock,
    Seek,
    Review,
    Table,
    AsText,
    CopyLook,
    PasteLook,
}

impl YuragiAction {
    pub const ALL: [Self; 51] = [
        Self::Find,
        Self::Menu,
        Self::New,
        Self::Open,
        Self::Save,
        Self::SaveAs,
        Self::Versions,
        Self::Test,
        Self::FullScreen,
        Self::Animations,
        Self::Film,
        Self::Studio,
        Self::Present,
        Self::Video,
        Self::Export,
        Self::Record,
        Self::FromText,
        Self::Formula,
        Self::MindMap,
        Self::Arrange,
        Self::Blocks,
        Self::Library,
        Self::Learn,
        Self::Shortcuts,
        Self::Undo,
        Self::Redo,
        Self::Write,
        Self::Points,
        Self::SelectAll,
        Self::Duplicate,
        Self::Delete,
        Self::Connect,
        Self::Group,
        Self::Ungroup,
        Self::Front,
        Self::SendBack,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomReset,
        Self::Fit,
        Self::NextPage,
        Self::PageBefore,
        Self::Layers,
        Self::Map,
        Self::Lock,
        Self::Seek,
        Self::Review,
        Self::Table,
        Self::AsText,
        Self::CopyLook,
        Self::PasteLook,
    ];

    /// The keys it has until the person chooses others. `COMMAND` is Ctrl, or
    /// ⌘ on a Mac.
    #[must_use]
    pub const fn first_keys(self) -> KeyboardShortcut {
        match self {
            Self::Find => command(Key::P),
            Self::Menu => KeyboardShortcut::new(Modifiers::SHIFT, Key::F10),
            Self::New => command(Key::N),
            Self::Open => command(Key::O),
            Self::Save => command(Key::S),
            Self::SaveAs => command_shift(Key::S),
            Self::Versions => command_shift(Key::H),
            Self::Test => plain(Key::F5),
            Self::FullScreen => plain(Key::F11),
            Self::Animations => command(Key::M),
            Self::Film => command(Key::T),
            Self::Studio => command_shift(Key::T),
            Self::Present => KeyboardShortcut::new(Modifiers::SHIFT, Key::F5),
            Self::Video => command(Key::E),
            Self::Export => command_shift(Key::E),
            Self::Record => command_shift(Key::R),
            Self::FromText => command_shift(Key::D),
            Self::Formula => command_shift(Key::M),
            Self::MindMap => command_shift(Key::I),
            Self::Arrange => command_shift(Key::A),
            Self::Blocks => command(Key::B),
            Self::Library => command_shift(Key::L),
            Self::Learn => KeyboardShortcut::new(Modifiers::SHIFT, Key::F1),
            Self::Shortcuts => plain(Key::F1),
            Self::Undo => command(Key::Z),
            Self::Redo => command_shift(Key::Z),
            Self::Write => plain(Key::F2),
            Self::Points => plain(Key::F4),
            Self::SelectAll => command(Key::A),
            Self::Duplicate => command(Key::D),
            Self::Delete => plain(Key::Delete),
            Self::Connect => command(Key::L),
            Self::Group => command(Key::G),
            Self::Ungroup => command_shift(Key::G),
            Self::Front => command(Key::CloseBracket),
            Self::SendBack => command(Key::OpenBracket),
            Self::ZoomIn => command(Key::Plus),
            Self::ZoomOut => command(Key::Minus),
            Self::ZoomReset => command(Key::Num0),
            Self::Fit => command(Key::Num1),
            Self::NextPage => command(Key::PageDown),
            Self::PageBefore => command(Key::PageUp),
            Self::Layers => command(Key::K),
            Self::Map => command_shift(Key::N),
            Self::Lock => command_shift(Key::K),
            Self::Seek => command(Key::F),
            Self::Review => plain(Key::F7),
            Self::Table => command_shift(Key::B),
            Self::AsText => alt(Key::M),
            Self::CopyLook => alt(Key::C),
            Self::PasteLook => alt(Key::V),
        }
    }

    /// Other keys that people try. They answer while nothing else has them.
    #[must_use]
    pub const fn other_keys(self) -> Option<KeyboardShortcut> {
        match self {
            Self::Redo => Some(command(Key::Y)),
            Self::Delete => Some(plain(Key::Backspace)),
            // Plus without Shift, on most keyboards.
            Self::ZoomIn => Some(command(Key::Equals)),
            _ => None,
        }
    }

    #[must_use]
    pub const fn label(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Find => texts.finder_title,
            Self::Menu => texts.finder_menu,
            Self::New => texts.editor_new,
            Self::Open => texts.editor_open,
            Self::Save => texts.editor_save,
            Self::SaveAs => texts.editor_save_as,
            Self::Versions => texts.versions_title,
            Self::Test => texts.editor_test,
            Self::FullScreen => texts.editor_full_screen,
            Self::Animations => texts.motion_title,
            Self::Film => texts.motion_film,
            Self::Studio => texts.studio_title,
            Self::Present => texts.studio_present,
            Self::Video => texts.video_title,
            Self::Export => texts.export_title,
            Self::Record => texts.record_title,
            Self::FromText => texts.reading_title,
            Self::Formula => texts.math_title,
            Self::MindMap => texts.ideas_title,
            Self::Arrange => texts.reading_arrange,
            Self::Blocks => texts.blocks_title,
            Self::Library => texts.library_title,
            Self::Learn => texts.learn_title,
            Self::Shortcuts => texts.settings_shortcuts,
            Self::Undo => texts.editor_undo,
            Self::Redo => texts.editor_redo,
            Self::Write => texts.settings_write,
            Self::Points => texts.editor_points,
            Self::SelectAll => texts.settings_select_all,
            Self::Duplicate => texts.editor_duplicate,
            Self::Delete => texts.editor_delete,
            Self::Connect => texts.editor_connect,
            Self::Group => texts.editor_group,
            Self::Ungroup => texts.editor_ungroup,
            Self::Front => texts.editor_front,
            Self::SendBack => texts.editor_send_back,
            Self::ZoomIn => texts.editor_zoom_in,
            Self::ZoomOut => texts.editor_zoom_out,
            Self::ZoomReset => texts.editor_zoom_reset,
            Self::Fit => texts.editor_fit,
            Self::NextPage => texts.pages_next,
            Self::PageBefore => texts.pages_before,
            Self::Layers => texts.layers_title,
            Self::Map => texts.editor_map,
            Self::Lock => texts.layers_turn_lock,
            Self::Seek => texts.seek_title,
            Self::Review => texts.review_title,
            Self::Table => texts.live_title,
            Self::AsText => texts.reading_as_text,
            Self::CopyLook => texts.order_look_copy,
            Self::PasteLook => texts.order_look_paste,
        }
    }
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

const fn alt(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::ALT, key)
}
