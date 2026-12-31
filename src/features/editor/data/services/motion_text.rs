use super::super::models::{OwnAnimation, Pose, Step};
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
}

/// The short language of the animations. Each line is a moment, and says only
/// what changes: `30%: width 130%, height 80%, turn 5, curve soft`. It is read
/// in every language of the app, and written in the one of the person.
pub struct MotionText;

impl MotionText {
    #[must_use]
    pub fn write(steps: &[Step], texts: &YuragiTexts) -> String {
        let words = MotionWords::of(texts);
        let mut last = Pose::STILL;
        let mut text = String::new();
        for step in steps {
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
        text
    }

    pub fn read(text: &str) -> Result<Vec<Step>, Vec<MotionProblem>> {
        let mut steps: Vec<Step> = Vec::new();
        let mut problems = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let last = steps.last().map_or(Pose::STILL, |step| step.pose);
            let kind = match read_line(line, last) {
                Ok(step) if steps.last().is_some_and(|last| last.at >= step.at) => {
                    MotionProblemKind::Order
                }
                Ok(_) if steps.len() == OwnAnimation::MOST_STEPS => MotionProblemKind::TooMany,
                Ok(step) => {
                    steps.push(step);
                    continue;
                }
                Err(kind) => kind,
            };
            problems.push(MotionProblem { line: index + 1, kind });
        }
        if steps.is_empty() && problems.is_empty() {
            problems.push(MotionProblem { line: 1, kind: MotionProblemKind::Empty });
        }
        if problems.is_empty() { Ok(steps) } else { Err(problems) }
    }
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
fn read_number(part: &str) -> Option<f32> {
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

fn join(word: &str, rest: &str) -> String {
    let mut text = word.to_owned();
    text.push(' ');
    text.push_str(rest);
    text
}

fn curve(curve: YuragiCurve, words: &MotionWords) -> String {
    let word = words.word(MotionWord::Curve);
    let known = MotionWord::CURVES.into_iter().find(|name| name.curve() == Some(curve));
    if let Some(known) = known {
        return join(word, words.word(known));
    }
    let numbers = curve.start.iter().chain(&curve.end).map(|part| number(*part));
    numbers.fold(word.to_owned(), |text, number| join(&text, &number))
}

/// At most two digits after the point, and none to spare.
fn number(value: f32) -> String {
    let hundred = YuragiCanvas::LEVEL_FULL;
    let rounded = (value * hundred).round() / hundred;
    // Zero has no sign for a person.
    (rounded + 0.0).to_string()
}
