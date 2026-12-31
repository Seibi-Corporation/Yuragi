use super::super::models::{Formula, OwnAnimation, Pose, Step};
use super::formula_text::FormulaText;
use super::motion_words::{MotionWord, MotionWords};
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiCanvas;

/// What is wrong in a text, and in which line, from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotionProblem {
    pub line: usize,
    pub kind: MotionProblemKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotionProblemKind {
    /// The moment is missing.
    NoColon,
    /// With the word that it looks like, if there is one.
    Unknown(String, Option<String>),
    NoNumber(String),
    TooFar(String),
    Order,
    TooMany,
    Empty,
    /// Nobody has that name.
    NoObject(String),
    /// A movement before any name.
    Loose,
    /// In a formula.
    Unexpected(String),
    NotClosed,
    Unfinished,
    /// A function with other count of numbers.
    Takes(String, usize),
}

/// The short language of the animations. Each line is a moment, and says only
/// what changes: `30%: width 130%, height 80%, turn 5, curve soft`. It is read
/// in every language of the app, and written in the one of the person.
pub struct MotionText;

impl MotionText {
    #[must_use]
    pub fn write(animation: &OwnAnimation, texts: &YuragiTexts) -> String {
        let words = MotionWords::of(texts);
        let mut last = Pose::STILL;
        let mut text = String::new();
        if animation.repeats > 1 {
            text.push_str(&join(words.word(MotionWord::Repeat), &animation.repeats.to_string()));
            text.push('\n');
        }
        for step in &animation.steps {
            text.push_str(&number(step.at * YuragiCanvas::LEVEL_FULL));
            text.push('%');
            text.push(':');
            let mut parts = changes(last, step.pose, &words);
            if step.curve != Step::CURVE {
                parts.push(curve(step.curve, &words));
            }
            if parts.is_empty() {
                // Something has to be said, and this changes nothing.
                parts.push(value(words.word(MotionWord::Opacity), step.pose.opacity));
            }
            for (index, part) in parts.iter().enumerate() {
                if index > 0 {
                    text.push(',');
                }
                text.push(' ');
                text.push_str(part);
            }
            text.push('\n');
            last = step.pose;
        }
        for formula in &animation.formulas {
            text.push_str(&FormulaText::write(formula, &words));
            text.push('\n');
        }
        text
    }

    /// The animation has no name yet.
    pub fn read(text: &str) -> Result<OwnAnimation, Vec<MotionProblem>> {
        let mut animation = OwnAnimation::default();
        let mut problems = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            if let Err(kind) = add_line(line, &mut animation) {
                problems.push(MotionProblem { line: index + 1, kind });
            }
        }
        if animation.steps.is_empty() && animation.formulas.is_empty() && problems.is_empty() {
            problems.push(MotionProblem { line: 1, kind: MotionProblemKind::Empty });
        }
        if problems.is_empty() { Ok(animation) } else { Err(problems) }
    }
}

fn add_line(line: &str, animation: &mut OwnAnimation) -> Result<(), MotionProblemKind> {
    let mut words = line.split_whitespace();
    let first = words.next().unwrap_or_default();
    if MotionWords::find(first) == Some(MotionWord::Repeat) {
        let missing = || MotionProblemKind::NoNumber(first.to_owned());
        let repeats: u8 = words.next().and_then(|part| part.parse().ok()).ok_or_else(missing)?;
        if !(1..=OwnAnimation::MOST_REPEATS).contains(&repeats) {
            return Err(MotionProblemKind::TooFar(first.to_owned()));
        }
        animation.repeats = repeats;
        return Ok(());
    }
    // `always: y = 5`, or only `y = 5`.
    let formula = match line.split_once(':') {
        Some((word, rest)) if MotionWords::find(word.trim()) == Some(MotionWord::Always) => {
            Some(rest)
        }
        None if line.contains('=') => Some(line),
        _ => None,
    };
    if let Some(formula) = formula {
        let formula = FormulaText::read(formula, &animation.formulas)?;
        if animation.formulas.len() == Formula::MOST {
            return Err(MotionProblemKind::TooMany);
        }
        animation.formulas.push(formula);
        return Ok(());
    }
    let last = animation.steps.last();
    let step = read_line(line, last.map_or(Pose::STILL, |step| step.pose))?;
    if last.is_some_and(|last| last.at >= step.at) {
        return Err(MotionProblemKind::Order);
    }
    if animation.steps.len() == OwnAnimation::MOST_STEPS {
        return Err(MotionProblemKind::TooMany);
    }
    animation.steps.push(step);
    Ok(())
}

fn read_line(line: &str, last: Pose) -> Result<Step, MotionProblemKind> {
    let (moment, rest) = line.split_once(':').ok_or(MotionProblemKind::NoColon)?;
    let moment = moment.split_whitespace().last().unwrap_or_default();
    let at = read_number(moment).ok_or(MotionProblemKind::NoColon)? / YuragiCanvas::LEVEL_FULL;
    if !(0.0..=1.0).contains(&at) {
        return Err(MotionProblemKind::TooFar(moment.to_owned()));
    }
    let mut step = Step { at, pose: last, curve: Step::CURVE };
    let split =
        |letter: char| letter.is_whitespace() || matches!(letter, ',' | ';' | '(' | ')' | '=');
    let mut parts = rest.split(split).filter(|part| !part.is_empty()).peekable();
    while let Some(name) = parts.next() {
        let Some(word) = MotionWords::find(name) else {
            let near = MotionWords::nearest(name);
            return Err(MotionProblemKind::Unknown(name.to_owned(), near));
        };
        let missing = || MotionProblemKind::NoNumber(name.to_owned());
        if word == MotionWord::Curve {
            let first = parts.next().ok_or_else(missing)?;
            step.curve = if let Some(curve) = MotionWords::find(first).and_then(MotionWord::curve) {
                curve
            } else {
                let mut numbers = [0.0; 4];
                numbers[0] = read_number(first).ok_or_else(|| {
                    MotionProblemKind::Unknown(first.to_owned(), MotionWords::nearest(first))
                })?;
                for number in &mut numbers[1..] {
                    *number = parts.next().and_then(read_number).ok_or_else(missing)?;
                }
                let [x1, y1, x2, y2] = numbers;
                YuragiCurve::new([x1, y1], [x2, y2])
            };
            if step.curve != step.curve.within_limits() {
                return Err(MotionProblemKind::TooFar(name.to_owned()));
            }
            continue;
        }
        let number = parts.next().and_then(read_number).ok_or_else(missing)?;
        let part = number / YuragiCanvas::LEVEL_FULL;
        let pose = &mut step.pose;
        match word {
            MotionWord::X => pose.offset.x = part,
            MotionWord::Y => pose.offset.y = part,
            MotionWord::Width => pose.scale.x = part,
            MotionWord::Height => pose.scale.y = part,
            MotionWord::Size => pose.scale = egui::Vec2::splat(part),
            MotionWord::Opacity => pose.opacity = part,
            MotionWord::Turn => pose.turn = number.to_radians(),
            _ => return Err(MotionProblemKind::Unknown(name.to_owned(), None)),
        }
        if !pose.is_right() {
            return Err(MotionProblemKind::TooFar(name.to_owned()));
        }
    }
    Ok(step)
}

/// A number with or without its sign: `30%`, `5°`, `1.5`.
pub fn read_number(part: &str) -> Option<f32> {
    let number: f32 = part.trim_end_matches(['%', '°', 'º']).parse().ok()?;
    number.is_finite().then_some(number)
}

/// What a pose has that the last one did not.
fn changes(last: Pose, now: Pose, words: &MotionWords) -> Vec<String> {
    let mut parts = Vec::new();
    let mut add = |word, from: f32, to: f32| {
        if from.to_bits() != to.to_bits() {
            parts.push(value(words.word(word), to));
        }
    };
    add(MotionWord::X, last.offset.x, now.offset.x);
    add(MotionWord::Y, last.offset.y, now.offset.y);
    if now.scale.x.to_bits() == now.scale.y.to_bits() && now.scale != last.scale {
        add(MotionWord::Size, f32::NAN, now.scale.x);
    } else {
        add(MotionWord::Width, last.scale.x, now.scale.x);
        add(MotionWord::Height, last.scale.y, now.scale.y);
    }
    add(MotionWord::Opacity, last.opacity, now.opacity);
    if last.turn.to_bits() != now.turn.to_bits() {
        parts.push(join(words.word(MotionWord::Turn), &number(now.turn.to_degrees())));
    }
    parts
}

fn value(word: &str, part: f32) -> String {
    let mut text = join(word, &number(part * YuragiCanvas::LEVEL_FULL));
    text.push('%');
    text
}

pub(super) fn join(word: &str, rest: &str) -> String {
    let mut text = word.to_owned();
    text.push(' ');
    text.push_str(rest);
    text
}

pub(super) fn curve(curve: YuragiCurve, words: &MotionWords) -> String {
    let word = words.word(MotionWord::Curve);
    let known = MotionWord::CURVES.into_iter().find(|name| name.curve() == Some(curve));
    if let Some(known) = known {
        return join(word, words.word(known));
    }
    let numbers = curve.start.iter().chain(&curve.end).map(|part| number(*part));
    numbers.fold(word.to_owned(), |text, number| join(&text, &number))
}

/// At most two digits after the point, and none to spare.
pub fn number(value: f32) -> String {
    let hundred = YuragiCanvas::LEVEL_FULL;
    let rounded = (value * hundred).round() / hundred;
    // Zero has no sign for a person.
    (rounded + 0.0).to_string()
}
