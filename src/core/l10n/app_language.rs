use serde::{Deserialize, Serialize};

use super::YuragiTexts;

/// The languages of the app. Spanish is Mexican Spanish.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppLanguage {
    English,
    Spanish,
}

impl AppLanguage {
    pub const ALL: [Self; 2] = [Self::Spanish, Self::English];

    /// Any Spanish of the computer is ours; everything else reads English.
    #[must_use]
    pub fn from_locale(locale: &str) -> Self {
        let language = locale.split(['-', '_']).next().unwrap_or_default();
        if language.eq_ignore_ascii_case("es") { Self::Spanish } else { Self::English }
    }

    #[must_use]
    pub const fn texts(self) -> &'static YuragiTexts {
        match self {
            Self::English => &YuragiTexts::EN,
            Self::Spanish => &YuragiTexts::ES,
        }
    }
}
