use super::super::super::models::{ConnectorLook, Diagram, ShapeKind, Tip};
use super::super::{Arrange, Toward};
use super::relation::Relation;
use super::sketch::Sketch;
use super::{
    Read, TextProblem, TextProblemKind, class_reader, marks, sequence_reader, state_reader, unknown,
};
use crate::core::theme::YuragiSwatch;

/// Any text of `PlantUML`: what it has inside says what it is.
pub(super) fn read(text: &str) -> Read<Diagram> {
    let text = &plain_arrows(text);
    let lines = || marks::lines(text).map(|(_, line)| line);
    let starts = |words: &[&str]| {
        lines().any(|line| {
            let first = line.split_whitespace().next().unwrap_or_default().to_lowercase();
            words.contains(&first.as_str())
        })
    };
    let has = |mark: &str| lines().any(|line| line.contains(mark));
    if has("[*]") || starts(&["state"]) {
        return state_reader::read(text).map(|sketch| sketch.build());
    }
    if starts(&["start"]) || lines().any(|line| line.starts_with(':') && line.ends_with(';')) {
        return activity(text).map(|sketch| sketch.build());
    }
    if starts(&["class", "interface", "abstract", "enum", "entity"]) || has("<|") || has("|>") {
        return class_reader::read(text).map(|sketch| sketch.build());
    }
    if starts(&["usecase"]) || lines().any(|line| line.contains('(') && !line.contains("->")) {
        return uses(text).map(|sketch| sketch.build());
    }
    if starts(&["actor"]) && lines().any(|line| line.contains("(")) && !starts(&["participant"]) {
        return uses(text).map(|sketch| sketch.build());
    }
    sequence_reader::read(text).map(|sequence| sequence.build())
}

/// `-up->`, `-[#red]->` and `-down-|>` say where or with what color: here they
/// are only arrows.
fn plain_arrows(text: &str) -> String {
    let mut plain = String::new();
    let mut rest = text;
    while let Some(place) = rest.find(['-', '.']) {
        plain.push_str(&rest[..=place]);
        rest = &rest[place + 1..];
        let end = rest.strip_prefix('[').and_then(|inside| inside.find(']')).map(|end| end + 2);
        let word = rest.find(|one: char| !one.is_ascii_alphabetic()).unwrap_or(rest.len());
        let ways = ["up", "down", "left", "right", "u", "d", "l", "r"];
        let is_way = ways.contains(&&rest[..word]) && rest[word..].starts_with(['-', '.']);
        let taken = end.or_else(|| is_way.then_some(word)).unwrap_or(0);
        rest = &rest[taken..];
    }
    plain.push_str(rest);
    plain
}

/// People and what they use.
fn uses(text: &str) -> Read<Sketch> {
    let mut sketch = Sketch::new(Arrange::Flow(Toward::Right));
    let mut open: Vec<(usize, usize)> = Vec::new();
    for (number, line) in marks::lines(text) {
        let low = line.to_lowercase();
        let (first, rest) = marks::first(line, &[' ', '\t']);
        let known = sketch.nodes.len();
        let group = open.last().map(|(group, _)| *group);
        match first.as_str() {
            "" | "left" | "top" | "skinparam" | "title" | "note" | "hide" => {}
            _ if low.starts_with('@') || low.starts_with('\'') => {}
            "actor" | "usecase" => {
                let (short, long) = marks::alias(rest);
                let kind = if first == "actor" { ShapeKind::Actor } else { ShapeKind::Ellipse };
                let (short, _) = bare(&short);
                let node = sketch.node(&short, kind);
                sketch.nodes[node].words = bare(&long).0;
                sketch.nodes[node].kind = kind;
            }
            "rectangle" | "package" | "system" => {
                let title = rest.trim_end_matches('{');
                let (name, title) = marks::alias(title);
                open.push((sketch.group(&name, title, group), number));
            }
            "}" => {
                open.pop().ok_or_else(|| unknown(number, line))?;
            }
            _ => {
                if let Some(relation) = Relation::read(&longer(line)) {
                    let ends = [&relation.from, &relation.to].map(|one| user(one, &mut sketch));
                    sketch.link(ends[0], ends[1], relation.look);
                } else {
                    let (short, long) = marks::alias(line);
                    let node = user(&short, &mut sketch);
                    if short != long {
                        sketch.nodes[node].words = bare(&long).0;
                        sketch.nodes[node].kind = bare(&long).1.unwrap_or(ShapeKind::Ellipse);
                    }
                }
            }
        }
        for node in &mut sketch.nodes[known..] {
            node.group = group;
            if node.kind == ShapeKind::Ellipse {
                node.swatch = YuragiSwatch::Amber;
            }
        }
    }
    Ok(sketch)
}

/// `A -> B` has one stroke, and every other reader wants two.
fn longer(line: &str) -> String {
    if line.contains("--") || line.contains("..") {
        line.to_owned()
    } else {
        line.replacen('-', "--", 1)
    }
}

/// `(Buy)` is something that is done, and `:Client:` is a person.
fn bare(name: &str) -> (String, Option<ShapeKind>) {
    let name = name.trim();
    let inside = |open: char, close: char| name.strip_prefix(open)?.strip_suffix(close);
    if let Some(name) = inside('(', ')') {
        return (marks::words(name), Some(ShapeKind::Ellipse));
    }
    if let Some(name) = inside(':', ':') {
        return (marks::words(name), Some(ShapeKind::Actor));
    }
    (marks::words(name), None)
}

fn user(name: &str, sketch: &mut Sketch) -> usize {
    let (name, kind) = bare(name);
    sketch.node(&name, kind.unwrap_or(ShapeKind::Actor))
}

/// Something that waits for its other way or for its end.
struct Choice {
    question: usize,
    /// The ends of the ways that are done.
    done: Vec<(usize, String)>,
    other: Option<String>,
    line: usize,
}

/// `start`, `:do this;`, `if (it rains?) then (yes)`, `else (no)`, `endif` and
/// `stop`.
fn activity(text: &str) -> Read<Sketch> {
    let mut sketch = Sketch::new(Arrange::Flow(Toward::Down));
    // From where the next step comes, with the words of its arrow.
    let mut last: Vec<(usize, String)> = Vec::new();
    let mut open: Vec<Choice> = Vec::new();
    for (number, line) in marks::lines(text) {
        let low = line.to_lowercase();
        let first = low.split([' ', '(']).next().unwrap_or_default();
        match first {
            "" | "title" | "skinparam" | "note" => {}
            _ if low.starts_with('@') || low.starts_with('\'') || low.starts_with('|') => {}
            "start" => {
                let node = sketch.add(ShapeKind::Start, String::new());
                last = vec![(node, String::new())];
            }
            "stop" | "end" => {
                let node = sketch.add(ShapeKind::Finish, String::new());
                arrive(&mut sketch, &mut last, node);
                last.clear();
            }
            "if" => {
                let mut inside = line.split(['(', ')']).skip(1).step_by(2);
                let question = marks::words(inside.next().unwrap_or_default());
                let yes = marks::words(inside.next().unwrap_or_default());
                let node = sketch.add(ShapeKind::Diamond, question);
                sketch.nodes[node].swatch = YuragiSwatch::Amber;
                arrive(&mut sketch, &mut last, node);
                last = vec![(node, yes)];
                open.push(Choice {
                    question: node,
                    done: Vec::new(),
                    other: Some(String::new()),
                    line: number,
                });
            }
            "else" | "elseif" => {
                let choice = open.last_mut().ok_or_else(|| unknown(number, line))?;
                let no = line.split(['(', ')']).nth(1).map(marks::words).unwrap_or_default();
                choice.done.append(&mut last);
                choice.other = None;
                last = vec![(choice.question, no)];
            }
            "endif" => {
                let choice = open.pop().ok_or_else(|| unknown(number, line))?;
                last.extend(choice.done);
                // Without another way, it also goes on from the question.
                last.extend(choice.other.map(|words| (choice.question, words)));
            }
            _ if line.starts_with(':') => {
                let words = line.trim_matches([':', ';', '|', '<', '>', '/', ']', '}']);
                let node = sketch.add(ShapeKind::Rounded, marks::words(words));
                sketch.nodes[node].swatch = YuragiSwatch::Blue;
                arrive(&mut sketch, &mut last, node);
                last = vec![(node, String::new())];
            }
            // The words of the next arrow.
            _ if low.starts_with("->") => {
                for (_, words) in &mut last {
                    *words = marks::words(line[2..].trim_end_matches(';'));
                }
            }
            _ => return Err(unknown(number, line)),
        }
    }
    match open.first() {
        Some(choice) => Err(TextProblem { line: choice.line, kind: TextProblemKind::NotClosed }),
        None => Ok(sketch),
    }
}

fn arrive(sketch: &mut Sketch, last: &mut Vec<(usize, String)>, node: usize) {
    for (from, words) in last.drain(..) {
        let end = Some(Tip::Arrow);
        sketch.link(from, node, ConnectorLook { end, words, ..ConnectorLook::default() });
    }
}
