use super::super::super::models::{ConnectorLook, LineStyle, Tip};
use super::marks::{self, QUOTE};

/// `A "1" <|-- "many" B : words`, as almost all of these languages say it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Relation {
    pub from: String,
    pub to: String,
    pub look: ConnectorLook,
}

impl Relation {
    pub fn read(line: &str) -> Option<Self> {
        let (start, end) = body(line)?;
        let (left, start_tip) = left_tip(&line[..start]);
        let (right, end_tip) = right_tip(&line[end..]);
        // The words go after two points, that can also be inside of quotes.
        let mut is_quoted = false;
        let colon = right.char_indices().find(|(_, letter)| {
            is_quoted ^= *letter == QUOTE;
            *letter == ':' && !is_quoted
        });
        let (right, words) = match colon {
            // `:name:` is an actor.
            Some((0, _)) => match right[1..].split_once(':') {
                Some((name, rest)) => (name, rest.trim_start_matches([' ', ':'])),
                None => (right, ""),
            },
            Some((place, _)) => (right[..place].trim(), &right[place + 1..]),
            None => (right, ""),
        };
        let (from, start_words) = last_quoted(left);
        let (to, end_words) = first_quoted(right);
        if from.is_empty() || to.is_empty() {
            return None;
        }
        let is_dotted = line[start..end].contains('.');
        let look = ConnectorLook {
            start: start_tip,
            end: Some(end_tip),
            line: if is_dotted { LineStyle::Dashed } else { LineStyle::Solid },
            words: marks::words(words),
            start_words: marks::words(start_words),
            end_words: marks::words(end_words),
            ..ConnectorLook::default()
        };
        Some(Self { from: from.to_owned(), to: to.to_owned(), look })
    }
}

/// Where the line of the arrow is: two strokes or more.
fn body(line: &str) -> Option<(usize, usize)> {
    let mut is_quoted = false;
    let mut before = None;
    for (place, letter) in line.char_indices() {
        is_quoted ^= letter == QUOTE;
        let is_stroke = matches!(letter, '-' | '.') && !is_quoted;
        if is_stroke && before == Some(letter) {
            let start = place - 1;
            let rest = &line[place..];
            let long = rest.find(|one: char| !matches!(one, '-' | '.')).unwrap_or(rest.len());
            return Some((start, place + long));
        }
        before = is_stroke.then_some(letter);
    }
    None
}

/// The end of an arrow on the left, and what is before it.
fn left_tip(text: &str) -> (&str, Tip) {
    let tips = [
        ("<|", Tip::Triangle),
        ("||", Tip::One),
        ("|o", Tip::ZeroOrOne),
        ("}|", Tip::OneOrMany),
        ("}o", Tip::ZeroOrMany),
        ("<<", Tip::Arrow),
        ("<", Tip::Open),
        ("*", Tip::FilledDiamond),
        ("()", Tip::Circle),
        ("o", Tip::Diamond),
        ("x", Tip::Cross),
        ("+", Tip::None),
        ("#", Tip::None),
    ];
    for (mark, tip) in tips {
        if let Some(rest) = text.strip_suffix(mark) {
            // An `o` that is the last letter of a name is no diamond.
            let is_letter = mark.chars().all(char::is_alphabetic);
            if !is_letter || rest.is_empty() || rest.ends_with(char::is_whitespace) {
                return (rest.trim(), tip);
            }
        }
    }
    (text.trim(), Tip::None)
}

fn right_tip(text: &str) -> (&str, Tip) {
    let tips = [
        ("|>", Tip::Triangle),
        ("||", Tip::One),
        ("o|", Tip::ZeroOrOne),
        ("|{", Tip::OneOrMany),
        ("o{", Tip::ZeroOrMany),
        (">>", Tip::Arrow),
        (">", Tip::Open),
        ("*", Tip::FilledDiamond),
        ("()", Tip::Circle),
        ("o", Tip::Diamond),
        ("x", Tip::Cross),
        ("+", Tip::None),
        ("#", Tip::None),
    ];
    for (mark, tip) in tips {
        if let Some(rest) = text.strip_prefix(mark) {
            let is_letter = mark.chars().all(char::is_alphabetic);
            if !is_letter || rest.starts_with(char::is_whitespace) {
                return (rest.trim(), tip);
            }
        }
    }
    (text.trim(), Tip::None)
}

/// `Name "1"`.
fn last_quoted(text: &str) -> (&str, &str) {
    let inside = text.strip_suffix(QUOTE).and_then(|text| text.rsplit_once(QUOTE));
    match inside {
        Some((name, words)) if !name.trim().is_empty() => (name.trim(), words),
        _ => (text.trim_matches(QUOTE), ""),
    }
}

/// `"1" Name`.
fn first_quoted(text: &str) -> (&str, &str) {
    let inside = text.strip_prefix(QUOTE).and_then(|text| text.split_once(QUOTE));
    match inside {
        Some((words, name)) if !name.trim().is_empty() => (name.trim(), words),
        _ => (text.trim_matches(QUOTE), ""),
    }
}
