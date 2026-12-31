use super::super::super::models::{ConnectorLook, LineStyle, ShapeKind, Tip};
use super::super::{Arrange, Toward};
use super::sketch::{Sketch, toward};
use super::{Read, TextProblem, TextProblemKind, marks, unknown};
use crate::core::theme::YuragiSwatch;

/// `flowchart TD` and what comes after it.
pub(super) fn read(text: &str) -> Read<Sketch> {
    let mut sketch = Sketch::new(Arrange::Flow(Toward::Down));
    let mut open: Vec<(usize, usize)> = Vec::new();
    for (number, line) in marks::lines(text) {
        for part in statements(line) {
            let (first, rest) = marks::first(part, &[' ', '\t']);
            match first.as_str() {
                "" | "style" | "classdef" | "class" | "click" | "linkstyle" | "acctitle:" => {}
                "graph" | "flowchart" => {
                    let way = part.split_whitespace().nth(1).map(str::to_lowercase);
                    if let Some(way) = way.as_deref().and_then(toward) {
                        sketch.arrange = Arrange::Flow(way);
                    }
                }
                "direction" => {}
                "subgraph" => {
                    let (name, title) = match rest.split_once('[') {
                        Some((name, title)) => (name.trim(), title.trim_end_matches(']')),
                        None => (rest, rest),
                    };
                    let inside = open.last().map(|(group, _)| *group);
                    open.push((sketch.group(name, marks::words(title), inside), number));
                }
                "end" => {
                    open.pop().ok_or_else(|| unknown(number, part))?;
                }
                _ => {
                    let group = open.last().map(|(group, _)| *group);
                    // It is of the first group that names it.
                    for node in chain(part, number, &mut sketch)? {
                        let node = &mut sketch.nodes[node];
                        node.group = node.group.or(group);
                    }
                }
            }
        }
    }
    match open.last() {
        Some((_, line)) => Err(TextProblem { line: *line, kind: TextProblemKind::NotClosed }),
        None => Ok(sketch),
    }
}

/// The parts between `;`, that can also be inside of quotes.
fn statements(line: &str) -> impl Iterator<Item = &str> {
    let mut is_quoted = false;
    line.split(move |letter| {
        is_quoted ^= letter == marks::QUOTE;
        letter == ';' && !is_quoted
    })
    .map(str::trim)
}

/// `A[One] --> B & C -- words --> D`. Gives the ones that it names.
fn chain(text: &str, number: usize, sketch: &mut Sketch) -> Read<Vec<usize>> {
    let mut rest = text;
    let mut before: Vec<usize> = Vec::new();
    let mut named = Vec::new();
    let mut look: Option<ConnectorLook> = None;
    loop {
        let mut now = Vec::new();
        loop {
            let (node, after) = node(rest, sketch).ok_or_else(|| unknown(number, rest))?;
            now.push(node);
            named.push(node);
            rest = after.trim_start();
            match rest.strip_prefix('&') {
                Some(more) => rest = more.trim_start(),
                None => break,
            }
        }
        if let Some(look) = look.take() {
            for from in &before {
                for to in &now {
                    sketch.link(*from, *to, look.clone());
                }
            }
        }
        if rest.is_empty() {
            return Ok(named);
        }
        let (arrow, after) = arrow(rest).ok_or_else(|| unknown(number, rest))?;
        look = Some(arrow);
        rest = after.trim_start();
        before = now;
    }
}

/// How the words of a node are closed, and its figure. The longest first.
const FIGURES: [(&str, &str, ShapeKind); 12] = [
    ("(((", ")))", ShapeKind::Ellipse),
    ("([", "])", ShapeKind::Rounded),
    ("((", "))", ShapeKind::Ellipse),
    ("[[", "]]", ShapeKind::Rectangle),
    ("[(", ")]", ShapeKind::Cylinder),
    ("[/", "]", ShapeKind::Parallelogram),
    ("[\\", "]", ShapeKind::Parallelogram),
    ("{{", "}}", ShapeKind::Hexagon),
    ("[", "]", ShapeKind::Rectangle),
    ("(", ")", ShapeKind::Rounded),
    ("{", "}", ShapeKind::Diamond),
    (">", "]", ShapeKind::Rectangle),
];

fn node<'a>(text: &'a str, sketch: &mut Sketch) -> Option<(usize, &'a str)> {
    // A stroke is part of a name only when a letter comes after it.
    let letters: Vec<(usize, char)> = text.char_indices().collect();
    let end = letters.iter().enumerate().find(|(index, (_, letter))| {
        let next = letters.get(index + 1).map(|(_, next)| *next);
        let joins = matches!(letter, '-' | '.') && next.is_some_and(char::is_alphanumeric);
        !(letter.is_alphanumeric() || *letter == '_' || joins)
    });
    let end = end.map_or(text.len(), |(_, (place, _))| *place);
    let (name, mut rest) = text.split_at(end);
    if name.is_empty() {
        return None;
    }
    let index = sketch.node(name, ShapeKind::Rectangle);
    for (open, close, kind) in FIGURES {
        let Some(inside) = rest.strip_prefix(open) else { continue };
        // The words between quotes can have anything.
        let quoted = inside.strip_prefix(marks::QUOTE).and_then(|text| text.find(marks::QUOTE));
        let from = quoted.map_or(0, |end| end + 2);
        let end = from + inside[from..].find(close)?;
        let node = &mut sketch.nodes[index];
        node.words = marks::words(inside[..end].trim_end_matches(['/', '\\']));
        node.kind = kind;
        node.swatch = match kind {
            ShapeKind::Diamond => YuragiSwatch::Amber,
            ShapeKind::Cylinder => YuragiSwatch::Green,
            ShapeKind::Rounded | ShapeKind::Ellipse => YuragiSwatch::Blue,
            _ => YuragiSwatch::Paper,
        };
        rest = &inside[end + close.len()..];
        break;
    }
    // `:::name` is a style of the other tool.
    if let Some(style) = rest.strip_prefix(STYLE) {
        let end = style.find(|one: char| !one.is_alphanumeric() && one != '_');
        rest = &style[end.unwrap_or(style.len())..];
    }
    Some((index, rest))
}

const STYLE: &str = ":::";

/// `-->`, `---`, `-.->`, `==>`, `--o`, `-- words -->` and `-->|words|`.
fn arrow(text: &str) -> Option<(ConnectorLook, &str)> {
    let is_stroke = |letter: char| matches!(letter, '-' | '=' | '.');
    let (start, text) = match text.chars().next()? {
        '<' => (Tip::Arrow, &text[1..]),
        'o' => (Tip::Circle, &text[1..]),
        'x' => (Tip::Cross, &text[1..]),
        _ => (Tip::None, text),
    };
    let run = text.find(|letter| !is_stroke(letter)).unwrap_or(text.len());
    let (body, rest) = text.split_at(run);
    if body.len() < 2 || body.starts_with('.') {
        return None;
    }
    let mut look = ConnectorLook { start, ..ConnectorLook::default() };
    look.line = match body {
        body if body.contains('.') => LineStyle::Dashed,
        body if body.contains('=') => LineStyle::Thick,
        _ => LineStyle::Solid,
    };
    let (mut end, mut rest) = arrow_end(rest);
    if end == Tip::None && body.len() == 2 {
        // `-- words -->`: the arrow goes on after the words.
        let close = [body, ".-"].into_iter().filter_map(|mark| rest.find(mark)).min()?;
        look.words = marks::words(&rest[..close]);
        let after = &rest[close..];
        let run = after.find(|letter| !is_stroke(letter)).unwrap_or(after.len());
        (end, rest) = arrow_end(&after[run..]);
    }
    look.end = Some(end);
    if let Some((words, after)) =
        rest.trim_start().strip_prefix('|').and_then(|rest| rest.split_once('|'))
    {
        look.words = marks::words(words);
        rest = after;
    }
    Some((look, rest))
}

fn arrow_end(rest: &str) -> (Tip, &str) {
    // `--o B` is a circle, and `--other` is a name.
    let is_apart = rest.chars().nth(1).is_some_and(|next| matches!(next, ' ' | '|'));
    match rest.chars().next() {
        Some('>') => (Tip::Arrow, &rest[1..]),
        Some('o') if is_apart => (Tip::Circle, &rest[1..]),
        Some('x') if is_apart => (Tip::Cross, &rest[1..]),
        _ => (Tip::None, rest),
    }
}
