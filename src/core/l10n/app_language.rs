use serde::{Deserialize, Serialize};

use egui::{Context, Id};

use super::YuragiTexts;
use crate::core::theme::{YuragiFlag, YuragiFonts};

/// The ones of a window, for what is painted without anybody to hand them.
#[derive(Clone, Copy)]
struct Current(&'static YuragiTexts);

impl YuragiTexts {
    pub fn use_in(&'static self, ctx: &Context) {
        ctx.data_mut(|data| data.insert_temp(Id::unique("yuragi_texts"), Current(self)));
        YuragiFonts::use_in(ctx, self.export_language);
    }

    /// The ones that go in code for who reads these.
    #[must_use]
    pub fn in_code(&self) -> &'static Self {
        let mut all = AppLanguage::IN_CODE.into_iter();
        let own = all.find(|language| language.code() == self.export_language);
        own.map_or(&Self::EN, AppLanguage::texts)
    }

    #[must_use]
    pub fn of(ctx: &Context) -> &'static Self {
        let current = ctx.data(|data| data.get_temp::<Current>(Id::unique("yuragi_texts")));
        current.map_or(&Self::EN, |current| current.0)
    }
}

/// The languages of the app. Spanish is Mexican Spanish, and Portuguese is
/// Brazilian.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppLanguage {
    Spanish,
    English,
    Portuguese,
    French,
    Italian,
    German,
    Catalan,
    Dutch,
    Polish,
    Russian,
    Turkish,
    Indonesian,
    Japanese,
    Chinese,
    Korean,
}

impl AppLanguage {
    /// All of them are whole, and a test looks at it.
    pub const ALL: [Self; 15] = [
        Self::Spanish,
        Self::English,
        Self::Portuguese,
        Self::French,
        Self::Italian,
        Self::German,
        Self::Catalan,
        Self::Dutch,
        Self::Polish,
        Self::Russian,
        Self::Turkish,
        Self::Indonesian,
        Self::Japanese,
        Self::Chinese,
        Self::Korean,
    ];

    /// The ones whose words can be written in the code of a timeline. In the
    /// others it is written in English: there, the same word can be two things.
    pub const IN_CODE: [Self; 6] =
        [Self::Spanish, Self::English, Self::Portuguese, Self::French, Self::Italian, Self::German];

    /// The one of the computer, or English when it is not ours.
    #[must_use]
    pub fn from_locale(locale: &str) -> Self {
        let code = locale.split(['-', '_', '.']).next().unwrap_or_default();
        let is_it = |one: &Self| one.code().eq_ignore_ascii_case(code);
        Self::ALL.into_iter().find(is_it).unwrap_or(Self::English)
    }

    /// The short name that computers use.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Spanish => "es",
            Self::English => "en",
            Self::Portuguese => "pt",
            Self::French => "fr",
            Self::Italian => "it",
            Self::German => "de",
            Self::Catalan => "ca",
            Self::Dutch => "nl",
            Self::Polish => "pl",
            Self::Russian => "ru",
            Self::Turkish => "tr",
            Self::Indonesian => "id",
            Self::Japanese => "ja",
            Self::Chinese => "zh",
            Self::Korean => "ko",
        }
    }

    #[must_use]
    pub const fn texts(self) -> &'static YuragiTexts {
        match self {
            Self::Spanish => &YuragiTexts::ES,
            Self::English => &YuragiTexts::EN,
            Self::Portuguese => &YuragiTexts::PT,
            Self::French => &YuragiTexts::FR,
            Self::Italian => &YuragiTexts::IT,
            Self::German => &YuragiTexts::DE,
            Self::Catalan => &YuragiTexts::CA,
            Self::Dutch => &YuragiTexts::NL,
            Self::Polish => &YuragiTexts::PL,
            Self::Russian => &YuragiTexts::RU,
            Self::Turkish => &YuragiTexts::TR,
            Self::Indonesian => &YuragiTexts::ID,
            Self::Japanese => &YuragiTexts::JA,
            Self::Chinese => &YuragiTexts::ZH,
            Self::Korean => &YuragiTexts::KO,
        }
    }

    /// Its name as its own people write it: who does not read the one in use
    /// still finds it.
    #[must_use]
    pub const fn own_name(self) -> &'static str {
        let texts = self.texts();
        match self {
            Self::Spanish => texts.settings_language_spanish,
            Self::English => texts.settings_language_english,
            Self::Portuguese => texts.settings_language_portuguese,
            Self::French => texts.settings_language_french,
            Self::Italian => texts.settings_language_italian,
            Self::German => texts.settings_language_german,
            Self::Catalan => texts.settings_language_catalan,
            Self::Dutch => texts.settings_language_dutch,
            Self::Polish => texts.settings_language_polish,
            Self::Russian => texts.settings_language_russian,
            Self::Turkish => texts.settings_language_turkish,
            Self::Indonesian => texts.settings_language_indonesian,
            Self::Japanese => texts.settings_language_japanese,
            Self::Chinese => texts.settings_language_chinese,
            Self::Korean => texts.settings_language_korean,
        }
    }

    /// Its name in another language.
    #[must_use]
    pub const fn name_in(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Spanish => texts.settings_language_in_spanish,
            Self::English => texts.settings_language_in_english,
            Self::Portuguese => texts.settings_language_in_portuguese,
            Self::French => texts.settings_language_in_french,
            Self::Italian => texts.settings_language_in_italian,
            Self::German => texts.settings_language_in_german,
            Self::Catalan => texts.settings_language_in_catalan,
            Self::Dutch => texts.settings_language_in_dutch,
            Self::Polish => texts.settings_language_in_polish,
            Self::Russian => texts.settings_language_in_russian,
            Self::Turkish => texts.settings_language_in_turkish,
            Self::Indonesian => texts.settings_language_in_indonesian,
            Self::Japanese => texts.settings_language_in_japanese,
            Self::Chinese => texts.settings_language_in_chinese,
            Self::Korean => texts.settings_language_in_korean,
        }
    }

    #[must_use]
    pub const fn flag(self) -> YuragiFlag {
        match self {
            Self::Spanish => YuragiFlag::MEXICO,
            Self::English => YuragiFlag::UNITED_STATES,
            Self::Portuguese => YuragiFlag::BRAZIL,
            Self::French => YuragiFlag::FRANCE,
            Self::Italian => YuragiFlag::ITALY,
            Self::German => YuragiFlag::GERMANY,
            Self::Catalan => YuragiFlag::CATALONIA,
            Self::Dutch => YuragiFlag::NETHERLANDS,
            Self::Polish => YuragiFlag::POLAND,
            Self::Russian => YuragiFlag::RUSSIA,
            Self::Turkish => YuragiFlag::TURKEY,
            Self::Indonesian => YuragiFlag::INDONESIA,
            Self::Japanese => YuragiFlag::JAPAN,
            Self::Chinese => YuragiFlag::CHINA,
            Self::Korean => YuragiFlag::KOREA,
        }
    }
}
