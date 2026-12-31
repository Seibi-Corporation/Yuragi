use super::super::super::models::{ConnectorLook, LineWay, ShapeKind, Tip};
use super::super::{Arrange, Toward};
use super::sketch::Sketch;
use super::{Read, marks};
use crate::core::theme::YuragiSwatch;

/// A list with more room before what is inside: a tree that grows to the right,
/// with a color for each branch.
pub(super) fn read(text: &str) -> Read<Sketch> {
    let mut sketch = Sketch::new(Arrange::Tree(Toward::Right));
    // Who is open, with its room and its color.
    let mut open: Vec<(usize, usize, YuragiSwatch)> = Vec::new();
    let mut branches = 0;
    for line in text.lines() {
        let Some((room, words)) = entry(line) else { continue };
        while open.last().is_some_and(|(before, ..)| *before >= room) {
            open.pop();
        }
        let swatch = match open.len() {
            0 => YuragiSwatch::Ink,
            1 => {
                branches += 1;
                BRANCHES[(branches - 1) % BRANCHES.len()]
            }
            _ => open.last().map_or_else(YuragiSwatch::default, |(_, _, swatch)| *swatch),
        };
        let node = sketch.add(ShapeKind::Rounded, words);
        sketch.nodes[node].swatch = swatch;
        if let Some((_, parent, _)) = open.last() {
            let (way, end) = (LineWay::Curved, Some(Tip::None));
            sketch.link(*parent, node, ConnectorLook { way, end, ..ConnectorLook::default() });
        }
        open.push((room, node, swatch));
    }
    Ok(sketch)
}

const BRANCHES: [YuragiSwatch; 5] = [
    YuragiSwatch::Blue,
    YuragiSwatch::Amber,
    YuragiSwatch::Green,
    YuragiSwatch::Vermilion,
    YuragiSwatch::Crimson,
];

/// A title of Markdown has less room than any entry.
const TITLES: usize = 6;

/// How much room is before a line, and its words without the mark of the list.
fn entry(line: &str) -> Option<(usize, String)> {
    let bare = line.trim_start();
    if bare.is_empty() || bare.starts_with("```") {
        return None;
    }
    let titles = bare.chars().take_while(|letter| *letter == '#').count();
    if (1..=TITLES).contains(&titles) && bare[titles..].starts_with(' ') {
        return Some((titles, marks::words(&bare[titles..])));
    }
    // A tab is as four spaces.
    let room = line.chars().take_while(|letter| letter.is_whitespace());
    let room: usize = room.map(|letter| if letter == '\t' { 4 } else { 1 }).sum();
    Some((TITLES + 1 + room, marks::words(without_mark(bare))))
}

/// `- word`, `* word` and `3. word`.
fn without_mark(line: &str) -> &str {
    let mark = line.split_whitespace().next().unwrap_or_default();
    let is_number = mark
        .strip_suffix(['.', ')'])
        .is_some_and(|number| !number.is_empty() && number.chars().all(|one| one.is_ascii_digit()));
    let is_mark = is_number || matches!(mark, "-" | "*" | "+" | "•");
    if is_mark { line[mark.len()..].trim_start() } else { line }
}

/// Three lines or more, with marks or with something inside of something.
pub(super) fn is_list(text: &str) -> bool {
    let lines: Vec<_> = text.lines().filter(|line| !line.trim().is_empty()).collect();
    let is_marked = |line: &&str| {
        let bare = line.trim_start();
        without_mark(bare).len() < bare.len() || bare.starts_with('#')
    };
    let rooms = lines.iter().filter_map(|line| entry(line)).map(|(room, _)| room);
    let marked = lines.iter().filter(|line| is_marked(line)).count();
    let has_levels = rooms.clone().min() != rooms.max();
    lines.len() >= 3 && (marked * 2 > lines.len() || (has_levels && !text.contains(['{', ';'])))
}
