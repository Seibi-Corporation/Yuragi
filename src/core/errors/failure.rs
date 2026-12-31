use crate::core::l10n::YuragiTexts;

/// What a repository returns when something goes wrong. It holds no text for
/// people: `message` gives it in their language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The disk refused to read or write.
    Storage,
}

impl Failure {
    #[must_use]
    pub const fn message(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Storage => texts.error_storage,
        }
    }
}
