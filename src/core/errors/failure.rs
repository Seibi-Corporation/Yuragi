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
}

impl Failure {
    #[must_use]
    pub const fn message(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Storage => texts.error_storage,
            Self::Unreadable => texts.error_unreadable,
            Self::TooNew => texts.error_too_new,
            Self::NotPicture => texts.error_not_picture,
        }
    }
}
