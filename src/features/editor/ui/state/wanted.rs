use super::ExportKind;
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
    /// Where what is recorded goes.
    Recording,
    /// Where a picture of the drawing goes.
    Export(ExportKind),
    /// For the blocks.
    Textures,
    /// For the cards of technologies.
    Logos,
    /// Only one, from any picture.
    Logo,
    /// What some figures take their values from.
    Table,
}

impl Wanted {
    /// What the window of files shows, and if it is to write a new one.
    pub(super) const fn kind(self) -> (FileKind, bool) {
        match self {
            Self::Picture | Self::Logo => (FileKind::Picture, false),
            Self::Sound => (FileKind::Sound, false),
            Self::Textures => (FileKind::Textures, false),
            Self::Logos => (FileKind::Logos, false),
            Self::Table => (FileKind::Table, false),
            Self::BringWidgets => (FileKind::Library, false),
            Self::ShareWidgets => (FileKind::Library, true),
            Self::Video | Self::Recording => (FileKind::Video, true),
            Self::Export(kind) => (kind.file(), true),
        }
    }
}
