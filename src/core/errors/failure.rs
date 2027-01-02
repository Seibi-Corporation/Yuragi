use crate::core::l10n::YuragiTexts;

/// What a repository returns when something goes wrong. It holds no text for
/// people: `message` gives it in their language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The disk refused to read or write.
    Storage,
    /// The file is damaged, or is something else.
    Unreadable,
    /// The file comes from a later version of the app.
    TooNew,
    /// It is not a photo, or it is damaged.
    NotPicture,
    /// It is not a sound, or it is one that the app does not know.
    NotSound,
    SoundTooLong,
    NoSpeaker,
    /// There is none, or the system does not let the app use it.
    NoMicrophone,
    /// The video could not be made.
    VideoFailed,
    /// The drawing could not be written.
    ExportFailed,
    /// The file has no texture of the ones that the blocks use.
    NoTextures,
    /// The file has no drawing that can be a logo.
    NoLogos,
    /// A file without a table that can be read.
    NoTable,
    /// Nothing came from the internet.
    NoInternet,
}

impl Failure {
    #[must_use]
    pub const fn message(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Storage => texts.error_storage,
            Self::Unreadable => texts.error_unreadable,
            Self::TooNew => texts.error_too_new,
            Self::NotPicture => texts.error_not_picture,
            Self::NotSound => texts.error_not_sound,
            Self::SoundTooLong => texts.error_sound_too_long,
            Self::NoSpeaker => texts.error_no_speaker,
            Self::NoMicrophone => texts.error_no_microphone,
            Self::VideoFailed => texts.error_video_failed,
            Self::ExportFailed => texts.error_export_failed,
            Self::NoTextures => texts.cubes_no_textures,
            Self::NoLogos => texts.techs_no_logos,
            Self::NoTable => texts.live_no_table,
            Self::NoInternet => texts.techs_no_internet,
        }
    }
}
