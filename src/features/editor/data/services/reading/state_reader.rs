use super::super::super::models::{ShapeKind, Tip};
use super::super::{Arrange, Toward};
use super::relation::Relation;
use super::sketch::{Sketch, toward};
use super::{Read, TextProblem, TextProblemKind, marks, unknown};
use crate::core::theme::YuragiSwatch;

/// `stateDiagram`, and the states of `PlantUML`.
pub(super) fn read(text: &str) -> Read<Sketch> {
    let mut sketch = Sketch::new(Arrange::Flow(Toward::Down));
    let mut open: Vec<(usize, usize)> = Vec::new();
    let mut is_note = false;
    for (number, line) in marks::lines(text) {
        let low = line.to_lowercase();
        let first = low.split_whitespace().next().unwrap_or_default();
        if is_note {
            is_note = !low.starts_with(NOTE_END);
            continue;
        }
        let group = open.last().map(|(group, _)| *group);
        let known = sketch.nodes.len();
        match first {
            "" | "hide" | "classdef" | "class" | "scale" | "skinparam" | "title" | "--" => {}
            _ if low.starts_with("statediagram") || low.starts_with('@') => {}
            "note" => is_note = !line.contains(':'),
            "direction" => {
                if let Some(way) = low.split_whitespace().nth(1).and_then(toward) {
                    sketch.arrange = Arrange::Flow(way);
                }
            }
            "}" => {
                open.pop().ok_or_else(|| unknown(number, line))?;
            }
            "state" => state(line, number, group, &mut sketch, &mut open),
            _ => match Relation::read(line) {
                Some(relation) => {
                    let from = find(&relation.from, true, group, &mut sketch);
                    let to = find(&relation.to, false, group, &mut sketch);
                    let mut look = relation.look;
                    look.end = Some(Tip::Arrow);
                    sketch.link(from, to, look);
                }
                // `Open : it is open`.
                None => match line.split_once(':') {
                    Some((name, words)) => {
                        let state = find(name, true, group, &mut sketch);
                        let node = &mut sketch.nodes[state];
                        node.words = [&node.words, "\n", &marks::words(words)].concat();
                    }
                    None if first == low => {
                        find(line, true, group, &mut sketch);
                    }
                    None => return Err(unknown(number, line)),
                },
            },
        }
        for node in &mut sketch.nodes[known..] {
            node.group = node.group.or(group);
        }
    }
    match open.last() {
        Some((_, line)) => Err(TextProblem { line: *line, kind: TextProblemKind::NotClosed }),
        None => Ok(sketch),
    }
}

const NOTE_END: &str = "end";
/// Where everything starts, and where it ends.
const ENDS: &str = "[*]";

/// `state "It is open" as Open`, `state Open {` and `state one <<choice>>`.
fn state(
    line: &str,
    number: usize,
    group: Option<usize>,
    sketch: &mut Sketch,
    open: &mut Vec<(usize, usize)>,
) {
    let rest = marks::after(line, "state").unwrap_or_default();
    if let Some(name) = rest.strip_suffix('{') {
        let (short, long) = marks::alias(name);
        open.push((sketch.group(&short, long, group), number));
        return;
    }
    let (name, what) = match rest.split_once("<<") {
        Some((name, what)) => (name, what.trim_end_matches(">>").trim().to_lowercase()),
        None => (rest, String::new()),
    };
    let (short, long) = marks::alias(name);
    let state = find(&short, true, group, sketch);
    let node = &mut sketch.nodes[state];
    node.words = long;
    if what == "choice" {
        node.kind = ShapeKind::Diamond;
        node.swatch = YuragiSwatch::Amber;
        node.words.clear();
    }
}

/// Each group has its own start and its own end.
fn find(name: &str, is_first: bool, group: Option<usize>, sketch: &mut Sketch) -> usize {
    let name = name.trim();
    if name != ENDS {
        let node = sketch.node(name, ShapeKind::Rounded);
        sketch.nodes[node].swatch = YuragiSwatch::Blue;
        return node;
    }
    let kind = if is_first { ShapeKind::Start } else { ShapeKind::Finish };
    let own = [name, &u8::from(is_first).to_string(), &format_group(group)].concat();
    let node = sketch.node(&own, kind);
    sketch.nodes[node].words.clear();
    node
}

fn format_group(group: Option<usize>) -> String {
    group.map_or_else(String::new, |group| ['.'.to_string(), group.to_string()].concat())
}
