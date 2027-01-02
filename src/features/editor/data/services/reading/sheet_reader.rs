use super::super::super::models::{ConnectorLook, ShapeKind};
use super::super::{Arrange, Toward};
use super::sketch::Sketch;
use super::{Read, TextProblem, TextProblemKind, marks};

/// A table with commas, semicolons or tabs. With a column of who goes to whom,
/// or of the boss of each one, it is a diagram. If not, each row is a card.
pub(super) fn read(text: &str) -> Read<Sketch> {
    let rows = rows(text);
    let mut rows = rows.into_iter();
    let problem = TextProblem { line: 1, kind: TextProblemKind::Empty };
    let head = rows.next().ok_or(problem)?;
    let head: Vec<_> = head.iter().map(|one| one.trim().to_lowercase()).collect();
    let find = |names: &[&str]| head.iter().position(|one| names.contains(&one.as_str()));
    let cell = |row: &[String], column: usize| {
        row.get(column).map(|one| one.trim().to_owned()).unwrap_or_default()
    };
    if let (Some(from), Some(to)) = (find(&FROM), find(&TO)) {
        let mut sketch = Sketch::new(Arrange::Flow(Toward::Down));
        let words = find(&WORDS);
        for row in rows {
            let ends = [from, to].map(|column| cell(&row, column));
            let ends =
                ends.map(|name| (!name.is_empty()).then(|| sketch.node(&name, ShapeKind::Rounded)));
            if let [Some(from), Some(to)] = ends {
                let words = words.map(|column| cell(&row, column)).unwrap_or_default();
                sketch.link(from, to, ConnectorLook { words, ..ConnectorLook::default() });
            }
        }
        return Ok(sketch);
    }
    let name = find(&NAME).unwrap_or_default();
    if let Some(boss) = find(&BOSS) {
        let id = find(&ID).unwrap_or(name);
        let mut sketch = Sketch::new(Arrange::Tree(Toward::Down));
        for row in rows.clone() {
            let node = sketch.node(&cell(&row, id), ShapeKind::Rounded);
            let more = (0..head.len()).filter(|column| ![id, name, boss].contains(column));
            let more = more.map(|column| cell(&row, column)).filter(|words| !words.is_empty());
            let words: Vec<_> = std::iter::once(cell(&row, name)).chain(more).collect();
            sketch.nodes[node].words = words.join("\n");
        }
        for row in rows {
            let (from, to) = (cell(&row, boss), cell(&row, id));
            if !from.is_empty() {
                let from = sketch.node(&from, ShapeKind::Rounded);
                let to = sketch.node(&to, ShapeKind::Rounded);
                sketch.link(from, to, ConnectorLook::default());
            }
        }
        return Ok(sketch);
    }
    let mut sketch = Sketch::new(Arrange::Grid);
    for row in rows {
        let more = (0..head.len()).filter(|column| *column != name);
        let more = more.map(|column| [&head[column], ": ", &cell(&row, column)].concat());
        let more: Vec<_> = more.collect();
        let words = [&cell(&row, name), "\n--\n", &more.join("\n")].concat();
        sketch.add(ShapeKind::Class, words);
    }
    Ok(sketch)
}

const FROM: [&str; 5] = ["from", "source", "de", "desde", "origen"];
const TO: [&str; 6] = ["to", "target", "a", "hacia", "hasta", "destino"];
const WORDS: [&str; 6] = ["label", "text", "words", "texto", "etiqueta", "palabras"];
const BOSS: [&str; 7] = ["parent", "boss", "manager", "padre", "jefe", "jefa", "superior"];
const NAME: [&str; 4] = ["name", "title", "nombre", "titulo"];
const ID: [&str; 2] = ["id", "key"];

/// The cells of each row. A cell between quotes can have anything.
pub fn rows(text: &str) -> Vec<Vec<String>> {
    let first = text.lines().find(|line| !line.trim().is_empty()).unwrap_or_default();
    let marks = [',', ';', '\t'];
    let mark = marks.into_iter().max_by_key(|mark| first.matches(*mark).count()).unwrap_or(',');
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut is_quoted = false;
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        match letter {
            marks::QUOTE if is_quoted && letters.peek() == Some(&marks::QUOTE) => {
                cell.push(letter);
                letters.next();
            }
            marks::QUOTE => is_quoted = !is_quoted,
            '\n' if !is_quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            '\r' => {}
            letter if letter == mark && !is_quoted => row.push(std::mem::take(&mut cell)),
            letter => cell.push(letter),
        }
    }
    row.push(cell);
    rows.push(row);
    rows.retain(|row| row.iter().any(|cell| !cell.trim().is_empty()));
    rows
}

/// Several rows of the same length, with a head that says who goes to whom or
/// who is the boss.
pub(super) fn is_sheet(text: &str) -> bool {
    let rows = rows(text);
    let [head, more @ ..] = rows.as_slice() else { return false };
    let has =
        |names: &[&str]| head.iter().any(|one| names.contains(&one.trim().to_lowercase().as_str()));
    let is_even = more.iter().all(|row| row.len() == head.len());
    !more.is_empty() && head.len() > 1 && is_even && ((has(&FROM) && has(&TO)) || has(&BOSS))
}
