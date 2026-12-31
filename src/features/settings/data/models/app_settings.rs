use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::core::l10n::AppLanguage;
use crate::core::shortcuts::KeysEntry;
use crate::core::theme::YuragiTheme;

/// The theme a person asks for. `System` follows the computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
    HighContrast,
}

impl Appearance {
    /// The theme to show, knowing if the computer is in dark mode.
    #[must_use]
    pub const fn theme(self, system_is_dark: bool) -> YuragiTheme {
        match self {
            Self::System if system_is_dark => YuragiTheme::Dark,
            Self::System | Self::Light => YuragiTheme::Light,
            Self::Dark => YuragiTheme::Dark,
            Self::HighContrast => YuragiTheme::HighContrast,
        }
    }
}

/// How much the app moves by itself. Some people get dizzy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Motion {
    #[default]
    Full,
    Reduced,
}

/// Everything a person has chosen. A missing field keeps its default, so an
/// old file still opens.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub appearance: Appearance,
    pub motion: Motion,
    /// `None` until it is chosen: the language of the computer.
    pub language: Option<AppLanguage>,
    /// Only the ones that are not as they came.
    pub shortcuts: BTreeMap<String, KeysEntry>,
}
