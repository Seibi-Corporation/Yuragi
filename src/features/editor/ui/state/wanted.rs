use crate::core::platform::FileKind;

/// A file that is for another part of the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    Picture,
    Sound,
    /// Widgets that somebody shared, and the ones to share.
    BringWidgets,
    ShareWidgets,
    /// Where the video goes.
    Video,
    /// For the blocks.
    Textures,
}

impl Wanted {
    /// What the window of files shows, and if it is to write a new one.
    pub(super) const fn kind(self) -> (FileKind, bool) {
        match self {
            Self::Picture => (FileKind::Picture, false),
            Self::Sound => (FileKind::Sound, false),
            Self::Textures => (FileKind::Textures, false),
            Self::BringWidgets => (FileKind::Library, false),
            Self::ShareWidgets => (FileKind::Library, true),
            Self::Video => (FileKind::Video, true),
        }
    }
}
