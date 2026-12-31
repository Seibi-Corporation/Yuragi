use super::super::models::{MotionFunction, MotionProperty};
use crate::core::l10n::{AppLanguage, YuragiTexts};
use crate::core::motion::YuragiCurve;

/// What a word of the language of animations means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionWord {
    X,
    Y,
    Width,
    Height,
    Size,
    Turn,
    Opacity,
    Curve,
    Constant,
    In,
    Out,
    Soft,
    Past,
    Windup,
    Repeat,
    Always,
}

impl MotionWord {
    const ALL: [Self; 16] = [
        Self::X,
        Self::Y,
        Self::Width,
        Self::Height,
        Self::Size,
        Self::Turn,
        Self::Opacity,
        Self::Curve,
        Self::Constant,
        Self::In,
        Self::Out,
        Self::Soft,
        Self::Past,
        Self::Windup,
        Self::Repeat,
        Self::Always,
    ];
    pub const CURVES: [Self; 6] =
        [Self::Constant, Self::In, Self::Out, Self::Soft, Self::Past, Self::Windup];

    #[must_use]
    pub const fn property(self) -> Option<MotionProperty> {
        Some(match self {
            Self::X => MotionProperty::X,
            Self::Y => MotionProperty::Y,
            Self::Width => MotionProperty::Width,
            Self::Height => MotionProperty::Height,
            Self::Size => MotionProperty::Size,
            Self::Turn => MotionProperty::Turn,
            Self::Opacity => MotionProperty::Opacity,
            _ => return None,
        })
    }

    #[must_use]
    pub const fn curve(self) -> Option<YuragiCurve> {
        Some(match self {
            Self::Constant => YuragiCurve::LINEAR,
            Self::In => YuragiCurve::EASE_IN,
            Self::Out => YuragiCurve::EASE_OUT,
            Self::Soft => YuragiCurve::EASE_IN_OUT,
            Self::Past => YuragiCurve::OVERSHOOT,
            Self::Windup => YuragiCurve::ANTICIPATE,
            _ => return None,
        })
    }
}

/// The words of one language.
pub struct MotionWords<'a>(&'a YuragiTexts);

impl<'a> MotionWords<'a> {
    #[must_use]
    pub const fn of(texts: &'a YuragiTexts) -> Self {
        Self(texts)
    }

    #[must_use]
    pub const fn word(&self, word: MotionWord) -> &'static str {
        let texts = self.0;
        match word {
            MotionWord::X => "x",
            MotionWord::Y => "y",
            MotionWord::Width => texts.motion_width,
            MotionWord::Height => texts.motion_height,
            MotionWord::Size => texts.motion_size,
            MotionWord::Turn => texts.motion_turn,
            MotionWord::Opacity => texts.motion_opacity,
            MotionWord::Curve => texts.motion_curve,
            MotionWord::Constant => texts.motion_constant,
            MotionWord::In => texts.motion_in,
            MotionWord::Out => texts.motion_out,
            MotionWord::Soft => texts.motion_soft,
            MotionWord::Past => texts.motion_past,
            MotionWord::Windup => texts.motion_windup,
            MotionWord::Repeat => texts.motion_repeat,
            MotionWord::Always => texts.motion_always,
        }
    }

    #[must_use]
    pub const fn property(&self, property: MotionProperty) -> &'static str {
        self.word(match property {
            MotionProperty::X => MotionWord::X,
            MotionProperty::Y => MotionWord::Y,
            MotionProperty::Width => MotionWord::Width,
            MotionProperty::Height => MotionWord::Height,
            MotionProperty::Size => MotionWord::Size,
            MotionProperty::Turn => MotionWord::Turn,
            MotionProperty::Opacity => MotionWord::Opacity,
        })
    }

    /// The ones of mathematics are the same in every language.
    #[must_use]
    pub const fn function(&self, function: MotionFunction) -> &'static str {
        let texts = self.0;
        match function {
            MotionFunction::Sin => "sin",
            MotionFunction::Cos => "cos",
            MotionFunction::Abs => "abs",
            MotionFunction::Min => "min",
            MotionFunction::Max => "max",
            MotionFunction::Sqrt => texts.motion_sqrt,
            MotionFunction::Floor => texts.motion_floor,
            MotionFunction::Noise => texts.motion_noise,
            MotionFunction::Rest => texts.motion_rest,
            MotionFunction::Clamp => texts.motion_clamp,
            MotionFunction::If => texts.motion_if,
        }
    }

    #[must_use]
    pub fn find_function(word: &str) -> Option<MotionFunction> {
        let word = plain(word);
        AppLanguage::ALL.into_iter().find_map(|language| {
            let words = MotionWords::of(language.texts());
            MotionFunction::ALL.into_iter().find(|one| plain(words.function(*one)) == word)
        })
    }

    /// The meaning of a word in any language, without minding capitals and
    /// accents.
    #[must_use]
    pub fn find(word: &str) -> Option<MotionWord> {
        let word = plain(word);
        every_word().find(|(_, name)| plain(name) == word).map(|(meaning, _)| meaning)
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
}

fn every_word() -> impl Iterator<Item = (MotionWord, &'static str)> {
    AppLanguage::ALL.into_iter().flat_map(|language| {
        let words = MotionWords::of(language.texts());
        MotionWord::ALL.map(|word| (word, words.word(word)))
    })
}

pub fn plain(word: &str) -> String {
    let accents = [('á', 'a'), ('é', 'e'), ('í', 'i'), ('ó', 'o'), ('ú', 'u'), ('ñ', 'n')];
    let letters = word.to_lowercase();
    let letters = letters.chars().map(|letter| {
        accents.iter().find(|(from, _)| *from == letter).map_or(letter, |(_, to)| *to)
    });
    letters.collect()
}

/// How many letters have to change, come in or go out to make one the other.
pub(super) fn distance(one: &str, other: &str) -> usize {
    let other: Vec<char> = other.chars().collect();
    let mut row: Vec<usize> = (0..=other.len()).collect();
    for (index, letter) in one.chars().enumerate() {
        let mut corner = row[0];
        row[0] = index + 1;
        for (place, wanted) in other.iter().enumerate() {
            let change = corner + usize::from(letter != *wanted);
            corner = row[place + 1];
            row[place + 1] = change.min(corner + 1).min(row[place] + 1);
        }
    }
    row[other.len()]
}
