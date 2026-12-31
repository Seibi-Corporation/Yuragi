use std::iter::Peekable;
use std::vec::IntoIter;

use super::super::models::Film;
use super::film_words::FilmWord;
use super::motion_text::{MotionProblemKind as Kind, read_number};
use super::motion_words::{MotionWord, MotionWords};
use crate::core::motion::YuragiCurve;

/// A piece of a line: a name between quotes, or a word or a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Part {
    Name(String),
    Word(String),
}

/// The one of any keyboard, and the two that some programs put instead.
const QUOTES: [char; 3] = ['\u{22}', '\u{201C}', '\u{201D}'];

/// The parts of a line. Commas, colons and equals are only for who reads it.
pub(super) fn parts(line: &str) -> Result<Vec<Part>, Kind> {
    let mut found = Vec::new();
    let mut word = String::new();
    let mut letters = line.chars();
    let end = |word: &mut String, found: &mut Vec<Part>| {
        if !word.is_empty() {
            found.push(Part::Word(std::mem::take(word)));
        }
    };
    while let Some(letter) = letters.next() {
        match letter {
            '#' => break,
            letter if QUOTES.contains(&letter) => {
                end(&mut word, &mut found);
                let name: String =
                    letters.by_ref().take_while(|one| !QUOTES.contains(one)).collect();
                if name.is_empty() {
                    return Err(Kind::NotClosed);
                }
                found.push(Part::Name(name));
            }
            ',' | ':' | ';' | '=' => end(&mut word, &mut found),
            letter if letter.is_whitespace() => end(&mut word, &mut found),
            letter => word.push(letter),
        }
    }
    end(&mut word, &mut found);
    Ok(found)
}

/// Goes along the parts of a line.
pub(super) struct Line {
    pub parts: Peekable<IntoIter<Part>>,
}

impl Line {
    /// The number that a word needs. Its unit is only for who reads it.
    pub fn number(&mut self, of: &str) -> Result<f32, Kind> {
        let next = self.parts.next_if(|part| number(part).is_some());
        next.as_ref().and_then(number).ok_or_else(|| Kind::NoNumber(of.to_owned()))
    }

    /// A number that has to be from one to another.
    pub fn within(&mut self, of: &str, [least, most]: [f32; 2]) -> Result<f32, Kind> {
        let number = self.number(of)?;
        let is_right = (least..=most).contains(&number);
        is_right.then_some(number).ok_or_else(|| Kind::TooFar(of.to_owned()))
    }

    pub fn time(&mut self, of: &str) -> Result<f32, Kind> {
        self.within(of, [0.0, Film::LONGEST]).map(Film::on_frame)
    }

    pub fn word(&mut self) -> Result<Option<(String, FilmWord)>, Kind> {
        match self.parts.next() {
            None => Ok(None),
            Some(Part::Name(name)) => Err(Kind::Unexpected(name)),
            Some(Part::Word(word)) => match FilmWord::find(&word) {
                Some(meaning) => Ok(Some((word, meaning))),
                None => Err(unknown(word)),
            },
        }
    }

    pub fn curve(&mut self, of: &str) -> Result<YuragiCurve, Kind> {
        if self.parts.peek().is_some_and(|part| number(part).is_some()) {
            let mut numbers = [0.0; 4];
            for one in &mut numbers {
                *one = self.number(of)?;
            }
            let [x1, y1, x2, y2] = numbers;
            let curve = YuragiCurve::new([x1, y1], [x2, y2]);
            let is_right = curve == curve.within_limits();
            return is_right.then_some(curve).ok_or_else(|| Kind::TooFar(of.to_owned()));
        }
        match self.parts.next() {
            Some(Part::Word(word)) => MotionWords::find(&word)
                .and_then(MotionWord::curve)
                .ok_or_else(|| Kind::Unknown(word.clone(), MotionWords::nearest(&word))),
            _ => Err(Kind::NoNumber(of.to_owned())),
        }
    }

    /// The curve that can come after, and nothing else.
    pub fn has_curve(&mut self) -> bool {
        let is_curve = |part: &Part| matches!(part, Part::Word(word) if FilmWord::find(word) == Some(FilmWord::Curve));
        self.parts.next_if(is_curve).is_some()
    }
}

pub(super) fn number(part: &Part) -> Option<f32> {
    match part {
        Part::Word(word) => read_number(word.strip_suffix('s').unwrap_or(word)),
        Part::Name(_) => None,
    }
}

pub(super) fn unknown(word: String) -> Kind {
    let near = FilmWord::nearest(&word);
    Kind::Unknown(word, near)
}
