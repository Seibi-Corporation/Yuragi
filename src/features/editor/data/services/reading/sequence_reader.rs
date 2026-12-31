use super::super::super::models::{ConnectorLook, LineStyle, Side, Tip};
use super::sequence::{Sequence, Step};
use super::{Read, marks, unknown};

/// `sequenceDiagram`, and the ones of `PlantUML`.
pub(super) fn read(text: &str) -> Read<Sequence> {
    let mut sequence = Sequence::default();
    // The words of a note that takes several lines.
    let mut note: Option<Vec<String>> = None;
    for (number, line) in marks::lines(text) {
        let low = line.to_lowercase();
        let (first, rest) = marks::first(line, &[' ', '\t', ':']);
        if let Some(words) = &mut note {
            if low.starts_with("end") {
                if let Some(Step::Note { words: all, .. }) = sequence.steps.last_mut() {
                    *all = words.join("\n");
                }
                note = None;
            } else {
                words.push(marks::words(line));
            }
            continue;
        }
        match first.as_str() {
            "" | "sequencediagram" | "autonumber" | "activate" | "deactivate" | "destroy"
            | "create" | "skinparam" | "title" | "hide" | "box" | "return" | "links" | "link" => {}
            _ if low.starts_with('@') || low.starts_with('\'') || low.starts_with("==") => {}
            "participant" | "actor" | "boundary" | "control" | "entity" | "database"
            | "collections" | "queue" => {
                let (short, long) = marks::alias(rest);
                let person = sequence.person(&short);
                sequence.people[person].words = long;
                sequence.people[person].is_actor = first == "actor";
            }
            "note" => {
                let (step, is_open) =
                    self::note(rest, &mut sequence).ok_or_else(|| unknown(number, line))?;
                sequence.steps.push(step);
                note = is_open.then(Vec::new);
            }
            "loop" | "alt" | "opt" | "par" | "critical" | "break" | "group" | "rect" => {
                let title = [&first, " ", &marks::words(rest)].concat();
                sequence.steps.push(Step::Open(title.trim().to_owned()));
            }
            "else" | "and" | "option" => {
                let words = if rest.is_empty() { &first } else { rest };
                sequence.steps.push(Step::Else(marks::words(words)));
            }
            "end" => sequence.steps.push(Step::Close),
            _ => {
                let step = message(line, &mut sequence).ok_or_else(|| unknown(number, line))?;
                sequence.steps.push(step);
            }
        }
    }
    // What nobody closed ends with everything.
    let open = sequence.steps.iter().filter(|step| matches!(step, Step::Open(_))).count();
    let closed = sequence.steps.iter().filter(|step| matches!(step, Step::Close)).count();
    let missing = open.saturating_sub(closed);
    sequence.steps.extend((0..missing).map(|_| Step::Close));
    Ok(sequence)
}

/// `right of A: words`, `over A,B: words`, and the ones that go on below.
fn note(text: &str, sequence: &mut Sequence) -> Option<(Step, bool)> {
    let (place, words) = match text.split_once(':') {
        Some((place, words)) => (place, Some(words)),
        None => (text, None),
    };
    let low = place.to_lowercase();
    let sides = [("left", Some(Side::Left)), ("right", Some(Side::Right)), ("over", None)];
    let (word, side) = sides.into_iter().find(|(word, _)| low.starts_with(word))?;
    let names = place[word.len()..].trim();
    let names = marks::after(names, "of").unwrap_or(names);
    let mut over: Vec<usize> = names
        .split(',')
        .filter(|name| !name.trim().is_empty())
        .map(|name| sequence.person(name))
        .collect();
    if over.is_empty() {
        // Beside the last one that said something.
        let last = sequence.steps.iter().rev().find_map(|step| match step {
            Step::Message { to, .. } => Some(*to),
            _ => None,
        });
        over.push(last?);
    }
    let is_open = words.is_none();
    let words = words.map(marks::words).unwrap_or_default();
    Some((Step::Note { over, side, words }, is_open))
}

/// The arrows, the longest first: how they start and end, and if they have
/// dashes.
const ARROWS: [(&str, Tip, Tip, bool); 18] = [
    ("<<-->>", Tip::Arrow, Tip::Arrow, true),
    ("<<->>", Tip::Arrow, Tip::Arrow, false),
    ("-->>", Tip::None, Tip::Arrow, true),
    ("<<--", Tip::Arrow, Tip::None, true),
    ("->>", Tip::None, Tip::Arrow, false),
    ("<<-", Tip::Arrow, Tip::None, false),
    ("<-->", Tip::Arrow, Tip::Arrow, true),
    ("<->", Tip::Arrow, Tip::Arrow, false),
    ("-->x", Tip::None, Tip::Cross, true),
    ("->x", Tip::None, Tip::Cross, false),
    ("--x", Tip::None, Tip::Cross, true),
    ("--)", Tip::None, Tip::Open, true),
    ("-->", Tip::None, Tip::Open, true),
    ("<--", Tip::Open, Tip::None, true),
    ("-x", Tip::None, Tip::Cross, false),
    ("-)", Tip::None, Tip::Open, false),
    ("->", Tip::None, Tip::Open, false),
    ("<-", Tip::Open, Tip::None, false),
];

fn message(line: &str, sequence: &mut Sequence) -> Option<Step> {
    let (ends, words) = line.split_once(':').unwrap_or((line, ""));
    // The first arrow, and the longest one in that place.
    let found = ARROWS.iter().filter_map(|arrow| ends.find(arrow.0).map(|place| (place, arrow)));
    let (place, arrow) = found.min_by_key(|(place, arrow)| (*place, usize::MAX - arrow.0.len()))?;
    let (mark, start, end, is_dashed) = *arrow;
    let name = |text: &str| {
        // `+` and `-` say who is busy.
        text.trim().trim_matches(['+', '-']).trim().trim_matches(marks::QUOTE).to_owned()
    };
    let (from, to) = (name(&ends[..place]), name(&ends[place + mark.len()..]));
    if from.is_empty() || to.is_empty() {
        return None;
    }
    let (from, to) = (sequence.person(&from), sequence.person(&to));
    let line = if is_dashed { LineStyle::Dashed } else { LineStyle::Solid };
    let words = marks::words(words);
    let look = ConnectorLook { start, end: Some(end), line, words, ..ConnectorLook::default() };
    Some(Step::Message { from, to, look })
}
