use super::super::models::{FilmProperty, Recipe};
use super::motion_words::{MotionWord, MotionWords, distance, plain};
use crate::core::l10n::{AppLanguage, YuragiTexts};
use crate::core::theme::YuragiSwatch;

/// What a word of the language of the timeline means.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FilmWord {
    Film,
    Stop,
    Sound,
    From,
    To,
    At,
    Leaves,
    Lasts,
    Volume,
    Skips,
    Comes,
    Goes,
    Muted,
    Curve,
    Property(FilmProperty),
    Recipe(Recipe),
}

impl FilmWord {
    const PLAIN: [Self; 14] = [
        Self::Film,
        Self::Stop,
        Self::Sound,
        Self::From,
        Self::To,
        Self::At,
        Self::Leaves,
        Self::Lasts,
        Self::Volume,
        Self::Skips,
        Self::Comes,
        Self::Goes,
        Self::Muted,
        Self::Curve,
    ];

    fn all() -> impl Iterator<Item = Self> {
        let words = Self::PLAIN.into_iter();
        let words = words.chain(FilmProperty::ALL.map(Self::Property));
        words.chain(Recipe::ALL.map(Self::Recipe)).chain([Self::Recipe(Recipe::Use)])
    }

    #[must_use]
    pub const fn name(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Film => texts.motion_film_word,
            Self::Stop => texts.motion_stop_word,
            Self::Sound => texts.motion_sound_word,
            Self::From => texts.motion_from_word,
            Self::To => texts.motion_to_word,
            Self::At => texts.motion_at_word,
            Self::Leaves => texts.motion_leaves_word,
            Self::Lasts => texts.motion_lasts_word,
            Self::Volume => texts.motion_volume_word,
            Self::Skips => texts.motion_skips_word,
            Self::Comes => texts.motion_comes_word,
            Self::Goes => texts.motion_goes_word,
            Self::Muted => texts.motion_muted_word,
            Self::Curve => texts.motion_curve,
            Self::Property(property) => match property {
                FilmProperty::Opacity => texts.motion_opacity,
                FilmProperty::Size => texts.motion_size,
                FilmProperty::X => MotionWords::of(texts).word(MotionWord::X),
                FilmProperty::Y => MotionWords::of(texts).word(MotionWord::Y),
                FilmProperty::Turn => texts.motion_turn_word,
                FilmProperty::Color => texts.motion_color_word,
            },
            Self::Recipe(recipe) => recipe.name(texts),
        }
    }

    /// The meaning of a word in any language of the app.
    #[must_use]
    pub fn find(word: &str) -> Option<Self> {
        let word = plain(word);
        let found = every_word().find(|(_, name)| plain(name) == word);
        // The language of the animations says it with a verb.
        let turns = || MotionWords::find(&word) == Some(MotionWord::Turn);
        let turn = Self::Property(FilmProperty::Turn);
        found.map(|(meaning, _)| meaning).or_else(|| turns().then_some(turn))
    }

    /// The word it was meant to be, when it is one or two letters away.
    #[must_use]
    pub fn nearest(word: &str) -> Option<String> {
        let word = plain(word);
        let near = every_word()
            .map(|(_, name)| (distance(&word, &plain(name)), name))
            .filter(|(far, name)| *far <= 2 && *far < name.chars().count().div_ceil(2));
        near.min_by_key(|(far, _)| *far).map(|(_, name)| name.to_owned())
    }

    /// The color with that name, by its place in the palette.
    #[must_use]
    pub fn color(word: &str) -> Option<f32> {
        let word = plain(word);
        let places = AppLanguage::IN_CODE.into_iter().find_map(|language| {
            let texts = language.texts();
            YuragiSwatch::ALL.iter().position(|swatch| plain(swatch.name(texts)) == word)
        });
        places.and_then(|place| u8::try_from(place).ok()).map(f32::from)
    }
}

fn every_word() -> impl Iterator<Item = (FilmWord, &'static str)> {
    AppLanguage::IN_CODE
        .into_iter()
        .flat_map(|language| FilmWord::all().map(move |word| (word, word.name(language.texts()))))
}
