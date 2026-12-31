use super::super::models::{Expression, Formula, FormulaTarget, Joint};
use super::MotionProblemKind;
use super::motion_text::{number, read_number};
use super::motion_words::{MotionWord, MotionWords, plain};

/// The moment, in every language.
const TIME: &str = "t";

/// Reads and writes `name = calculation`.
pub struct FormulaText;

impl FormulaText {
    /// `before` are the formulas over this one, whose names it can use.
    pub fn read(line: &str, before: &[Formula]) -> Result<Formula, MotionProblemKind> {
        let (name, value) = line.split_once('=').ok_or(MotionProblemKind::NoColon)?;
        let name = name.trim();
        let is_a_name = name.starts_with(char::is_alphabetic)
            && name.chars().all(|letter| letter.is_alphanumeric() || letter == '_');
        let has_other_use = plain(name) == TIME || MotionWords::find_function(name).is_some();
        if !is_a_name || has_other_use {
            return Err(MotionProblemKind::Unexpected(name.to_owned()));
        }
        let property = MotionWords::find(name).and_then(MotionWord::property);
        let target =
            property.map_or_else(|| FormulaTarget::Name(plain(name)), FormulaTarget::Property);
        let mut reader = Reader { parts: parts(value), next: 0, before, deep: 0 };
        let value = reader.sum(0)?;
        if let Some(left) = reader.peek() {
            return Err(MotionProblemKind::Unexpected(left.to_owned()));
        }
        Ok(Formula { target, value })
    }

    #[must_use]
    pub fn write(formula: &Formula, words: &MotionWords) -> String {
        let mut text = match &formula.target {
            FormulaTarget::Property(property) => words.property(*property).to_owned(),
            FormulaTarget::Name(name) => name.clone(),
        };
        text.extend([' ', '=', ' ']);
        write(&formula.value, 0, words, &mut text);
        text
    }
}

/// How strongly it ties: what ties more is calculated first.
const fn strength(joint: Joint) -> u8 {
    match joint {
        Joint::Less | Joint::Greater => 1,
        Joint::Add | Joint::Subtract => 2,
        Joint::Multiply | Joint::Divide => 3,
        Joint::Power => 5,
    }
}

/// A minus before a number ties more than a product, and less than a power.
const MINUS: u8 = 4;

const JOINTS: [(char, Joint); 7] = [
    ('<', Joint::Less),
    ('>', Joint::Greater),
    ('+', Joint::Add),
    ('-', Joint::Subtract),
    ('*', Joint::Multiply),
    ('/', Joint::Divide),
    ('^', Joint::Power),
];

/// Words, numbers and signs, each one apart.
fn parts(text: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut is_word = false;
    for letter in text.chars() {
        let goes_on = letter.is_alphanumeric() || matches!(letter, '.' | '_' | '%' | '°' | 'º');
        if letter.is_whitespace() {
            is_word = false;
        } else if let Some(last) = parts.last_mut().filter(|_| goes_on && is_word) {
            last.push(letter);
        } else {
            parts.push(letter.to_string());
            is_word = goes_on;
        }
    }
    parts
}

fn is_sign(part: &str, sign: char) -> bool {
    part.chars().eq([sign])
}

struct Reader<'a> {
    parts: Vec<String>,
    next: usize,
    before: &'a [Formula],
    deep: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<&str> {
        self.parts.get(self.next).map(String::as_str)
    }

    fn take(&mut self) -> Option<String> {
        let part = self.parts.get(self.next).cloned();
        self.next += 1;
        part
    }

    fn is_next(&self, sign: char) -> bool {
        self.peek().is_some_and(|part| is_sign(part, sign))
    }

    fn takes(&mut self, sign: char) -> bool {
        let is_it = self.is_next(sign);
        self.next += usize::from(is_it);
        is_it
    }

    fn joint(&self) -> Option<Joint> {
        let part = self.peek()?;
        JOINTS.into_iter().find(|(sign, _)| is_sign(part, *sign)).map(|(_, joint)| joint)
    }

    /// Everything that ties more than `least`.
    fn sum(&mut self, least: u8) -> Result<Expression, MotionProblemKind> {
        self.deep += 1;
        if self.deep > Formula::DEEPEST / 2 {
            return Err(MotionProblemKind::TooMany);
        }
        let mut value = self.one()?;
        let mut count = 0;
        while let Some(joint) = self.joint().filter(|joint| strength(*joint) > least) {
            self.next += 1;
            count += 1;
            // Each one goes inside the next one.
            if count > Formula::DEEPEST / 2 {
                return Err(MotionProblemKind::TooMany);
            }
            // A power of a power begins at the right.
            let least = strength(joint) - u8::from(joint == Joint::Power);
            let other = self.sum(least)?;
            value = Expression::Join(joint, Box::new(value), Box::new(other));
        }
        self.deep -= 1;
        Ok(value)
    }

    fn one(&mut self) -> Result<Expression, MotionProblemKind> {
        let part = self.take().ok_or(MotionProblemKind::Unfinished)?;
        if is_sign(&part, '-') {
            return Ok(Expression::Minus(Box::new(self.sum(MINUS)?)));
        }
        if is_sign(&part, '(') {
            let value = self.sum(0)?;
            return if self.takes(')') { Ok(value) } else { Err(self.not_closed()) };
        }
        if let Some(number) = read_number(&part) {
            return Ok(Expression::Number(number));
        }
        if !part.starts_with(char::is_alphabetic) {
            return Err(MotionProblemKind::Unexpected(part));
        }
        if self.is_next('(') {
            return self.call(&part);
        }
        self.name(part)
    }

    fn not_closed(&self) -> MotionProblemKind {
        let next = self.peek().map(str::to_owned);
        next.map_or(MotionProblemKind::NotClosed, MotionProblemKind::Unexpected)
    }

    fn call(&mut self, name: &str) -> Result<Expression, MotionProblemKind> {
        let Some(function) = MotionWords::find_function(name) else {
            return Err(MotionProblemKind::Unknown(name.to_owned(), None));
        };
        self.next += 1;
        let mut values = Vec::new();
        while !self.is_next(')') {
            values.push(self.sum(0)?);
            if !self.takes(',') {
                break;
            }
        }
        if !self.takes(')') {
            return Err(self.not_closed());
        }
        if values.len() != function.takes() {
            return Err(MotionProblemKind::Takes(name.to_owned(), function.takes()));
        }
        Ok(Expression::Call(function, values))
    }

    fn name(&self, part: String) -> Result<Expression, MotionProblemKind> {
        let name = plain(&part);
        if name == TIME {
            return Ok(Expression::Time);
        }
        if let Some(property) = MotionWords::find(&part).and_then(MotionWord::property) {
            return Ok(Expression::Property(property));
        }
        let is_known = |formula: &Formula| match &formula.target {
            FormulaTarget::Name(known) => *known == name,
            FormulaTarget::Property(_) => false,
        };
        if self.before.iter().any(is_known) {
            return Ok(Expression::Name(name));
        }
        let near = MotionWords::nearest(&part);
        Err(MotionProblemKind::Unknown(part, near))
    }
}

/// `around` is how strongly what is around ties.
fn write(value: &Expression, around: u8, words: &MotionWords, text: &mut String) {
    match value {
        Expression::Number(value) => text.push_str(&number(*value)),
        Expression::Time => text.push_str(TIME),
        Expression::Property(property) => text.push_str(words.property(*property)),
        Expression::Name(name) => text.push_str(name),
        Expression::Minus(value) => closed(around > MINUS, text, |text| {
            text.push('-');
            write(value, MINUS, words, text);
        }),
        Expression::Join(joint, one, other) => {
            let own = strength(*joint);
            let is_power = *joint == Joint::Power;
            closed(around > own, text, |text| {
                write(one, own + u8::from(is_power), words, text);
                let sign = JOINTS.into_iter().find(|(_, one)| one == joint);
                text.push(' ');
                text.extend(sign.map(|(sign, _)| sign));
                text.push(' ');
                write(other, own + u8::from(!is_power), words, text);
            });
        }
        Expression::Call(function, values) => {
            text.push_str(words.function(*function));
            text.push('(');
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    text.push(',');
                    text.push(' ');
                }
                write(value, 0, words, text);
            }
            text.push(')');
        }
    }
}

fn closed(is_closed: bool, text: &mut String, content: impl FnOnce(&mut String)) {
    if is_closed {
        text.push('(');
    }
    content(text);
    if is_closed {
        text.push(')');
    }
}
