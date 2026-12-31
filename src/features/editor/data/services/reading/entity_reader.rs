use std::collections::BTreeMap;

use super::super::super::models::ShapeKind;
use super::super::{Arrange, Toward};
use super::relation::Relation;
use super::sketch::Sketch;
use super::{Read, TextProblem, TextProblemKind, marks, unknown};

/// `erDiagram`: tables, what they have, and how many of each there are.
pub(super) fn read(text: &str) -> Read<Sketch> {
    let mut sketch = Sketch::new(Arrange::Flow(Toward::Right));
    let mut columns: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut open: Option<(usize, usize)> = None;
    for (number, line) in marks::lines(text) {
        if let Some((table, _)) = open {
            if line == "}" {
                open = None;
            } else if !line.is_empty() {
                columns.entry(table).or_default().push(column(line));
            }
            continue;
        }
        let low = line.to_lowercase();
        if low.is_empty() || low == "erdiagram" || low.starts_with("direction") {
            continue;
        }
        if let Some(name) = line.strip_suffix('{').filter(|_| Relation::read(line).is_none()) {
            open = Some((table(name, &mut sketch), number));
        } else if let Some(relation) = Relation::read(line) {
            let from = table(&relation.from, &mut sketch);
            let to = table(&relation.to, &mut sketch);
            sketch.link(from, to, relation.look);
        } else if low.split_whitespace().count() == 1 {
            table(line, &mut sketch);
        } else {
            return Err(unknown(number, line));
        }
    }
    if let Some((_, line)) = open {
        return Err(TextProblem { line, kind: TextProblemKind::NotClosed });
    }
    for (table, columns) in columns {
        fill(&mut sketch, table, &columns);
    }
    Ok(sketch)
}

fn table(name: &str, sketch: &mut Sketch) -> usize {
    // `p["People"]`.
    let (name, shown) = match name.split_once('[') {
        Some((name, shown)) => (name.trim(), marks::words(shown.trim().trim_end_matches(']'))),
        None => (name.trim(), marks::words(name)),
    };
    let is_new = !sketch.has(name);
    let node = sketch.node(name, ShapeKind::Table);
    if is_new {
        sketch.nodes[node].words = shown;
    }
    node
}

/// Writes the columns under the name of a table.
pub(super) fn fill(sketch: &mut Sketch, table: usize, columns: &[String]) {
    let words = &mut sketch.nodes[table].words;
    words.push_str(BREAK);
    words.push_str(&columns.join("\n"));
}

const BREAK: &str = "\n--\n";

/// `string name PK "the full one"` is `name: string (PK)`.
fn column(line: &str) -> String {
    let line = line.split(marks::QUOTE).next().unwrap_or_default();
    let mut words = line.split_whitespace();
    let kind = words.next().unwrap_or_default();
    let Some(name) = words.next() else { return kind.to_owned() };
    let keys = words.map(|word| word.trim_matches(',')).collect::<Vec<_>>();
    described(name, kind, &keys)
}

/// `name: kind (keys)`.
pub(super) fn described(name: &str, kind: &str, keys: &[&str]) -> String {
    let mut words = [name, ": ", kind].concat();
    if !keys.is_empty() {
        words = [&words, " (", &keys.join(", "), ")"].concat();
    }
    words
}
