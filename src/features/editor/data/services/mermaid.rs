//! The diagram as a text of Mermaid, for the pages and programs that draw it.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use egui::Color32;

use super::super::models::{Connector, Diagram, LineStyle, ObjectId, Shape, ShapeKind, Tip};
use super::Sections;
use crate::core::theme::{YuragiSwatch, YuragiTheme};

pub struct Mermaid;

impl Mermaid {
    /// Nothing when there is nothing that can be told.
    #[must_use]
    pub fn write(diagram: &Diagram) -> Option<String> {
        let diagram = diagram.shared();
        let told: Vec<&Shape> = diagram
            .shapes()
            .iter()
            .map(AsRef::as_ref)
            .filter(|shape| !shape.is_away() && !is_box(shape.kind))
            .collect();
        if told.is_empty() {
            return None;
        }
        let are_classes = told.iter().all(|shape| shape.kind.has_sections());
        Some(if are_classes { classes(&diagram, &told) } else { flow(&diagram, &told) })
    }
}

const fn is_box(kind: ShapeKind) -> bool {
    kind.is_lane() || matches!(kind, ShapeKind::Package | ShapeKind::Lifeline)
}

fn flow(diagram: &Diagram, told: &[&Shape]) -> String {
    let mut code = format!("flowchart {}\n", way(diagram));
    let mut is_told: HashSet<ObjectId> = HashSet::new();
    // The smallest box that holds each one.
    let boxes: Vec<_> = diagram.shapes().iter().filter(|shape| is_box(shape.kind)).collect();
    let mut inside: HashMap<ObjectId, Vec<&Shape>> = HashMap::new();
    for shape in told {
        let holds = boxes.iter().filter(|one| one.frame.contains(shape.frame.center()));
        if let Some(one) = holds.min_by(|a, b| a.frame.area().total_cmp(&b.frame.area())) {
            inside.entry(one.id).or_default().push(shape);
            is_told.insert(shape.id);
        }
    }
    for one in &boxes {
        let Some(held) = inside.get(&one.id) else { continue };
        let _ = writeln!(code, "    subgraph g{}[\"{}\"]", one.id.0, words(&one.text));
        for shape in held {
            let _ = writeln!(code, "        {}", node(shape));
        }
        code.push_str("    end\n");
    }
    for shape in told.iter().filter(|shape| !is_told.contains(&shape.id)) {
        let _ = writeln!(code, "    {}", node(shape));
    }
    let known: HashSet<_> = told.iter().map(|shape| shape.id).collect();
    for one in diagram.connectors() {
        if known.contains(&one.from) && known.contains(&one.to) {
            let _ = writeln!(code, "    {}", link(one));
        }
    }
    for shape in told.iter().filter(|shape| shape.swatch != YuragiSwatch::Paper) {
        let colors = shape.swatch.colors(YuragiTheme::Light);
        let [fill, line, text] = [colors.fill, colors.outline, colors.text].map(hex);
        let id = shape.id.0;
        let _ = writeln!(code, "    style n{id} fill:{fill},stroke:{line},color:{text}");
    }
    code
}

/// Where most of the lines go.
fn way(diagram: &Diagram) -> &'static str {
    let middle = |id| diagram.shape(id).map(|shape| shape.frame.center());
    let steps = diagram.connectors().iter();
    let steps = steps.filter_map(|one| Some(middle(one.to)? - middle(one.from)?));
    let (across, down) =
        steps.fold((0.0, 0.0), |(across, down), step| (across + step.x.abs(), down + step.y.abs()));
    if across > down { ACROSS } else { DOWN }
}

fn node(shape: &Shape) -> String {
    let [open, close] = match shape.kind {
        ShapeKind::Rounded | ShapeKind::Button => ["(", ")"],
        ShapeKind::Ellipse | ShapeKind::Start | ShapeKind::Finish => ["((", "))"],
        ShapeKind::Diamond => ["{", "}"],
        ShapeKind::Parallelogram => ["[/", "/]"],
        ShapeKind::Cylinder => ["[(", ")]"],
        ShapeKind::Hexagon => ["{{", "}}"],
        _ => ["[", "]"],
    };
    let tech = shape.tech.as_ref().map(|tech| tech.name.as_str());
    let said = [shape.text.as_str(), tech.unwrap_or_default(), shape.name.as_str()];
    let said = said.into_iter().find(|one| !one.trim().is_empty()).unwrap_or(" ");
    format!("n{}{open}\"{}\"{close}", shape.id.0, words(said))
}

fn link(one: &Connector) -> String {
    let [start, end] = one.tips();
    let is_end = |tip: Tip| !matches!(tip, Tip::None);
    // The one that only has a tip at its start goes the other way.
    let is_turned = is_end(start) && !is_end(end);
    let (from, to, start, end) =
        if is_turned { (one.to, one.from, end, start) } else { (one.from, one.to, start, end) };
    let tip = |tip: Tip, arrow: &'static str| match tip {
        Tip::None => "",
        Tip::Circle => "o",
        Tip::Cross => "x",
        _ => arrow,
    };
    let body = match (one.look.line, is_end(end)) {
        (LineStyle::Solid, true) => "--",
        (LineStyle::Solid, false) => "---",
        (LineStyle::Thick, true) => "==",
        (LineStyle::Thick, false) => "===",
        (LineStyle::Dashed | LineStyle::Dotted, _) => "-.-",
    };
    let (start, end) = (tip(start, "<"), tip(end, ">"));
    let said = words(&one.look.words);
    let said = if said.is_empty() { said } else { format!("|\"{said}\"|") };
    format!("n{} {start}{body}{end}{said} n{}", from.0, to.0)
}

fn classes(diagram: &Diagram, told: &[&Shape]) -> String {
    let mut code = String::from("classDiagram\n");
    let names: HashMap<ObjectId, String> =
        told.iter().map(|shape| (shape.id, name(shape, told))).collect();
    for shape in told {
        let Some(name) = names.get(&shape.id) else { continue };
        let _ = writeln!(code, "    class {name} {{");
        let mut parts = Sections::of(&shape.text).into_iter();
        let title = parts.next().unwrap_or_default();
        for line in title.iter().filter(|line| line.starts_with('«')) {
            let what = line.trim_matches(['«', '»']);
            let _ = writeln!(code, "        <<{what}>>");
        }
        for line in parts.flatten().filter(|line| !line.trim().is_empty()) {
            let _ = writeln!(code, "        {}", line.trim());
        }
        code.push_str("    }\n");
    }
    for one in diagram.connectors() {
        let (Some(from), Some(to)) = (names.get(&one.from), names.get(&one.to)) else { continue };
        let [start, end] = one.tips();
        let body = if matches!(one.look.line, LineStyle::Dashed | LineStyle::Dotted) {
            ".."
        } else {
            "--"
        };
        let (start, end) = (relation(start, "<", "<|"), relation(end, ">", "|>"));
        let quoted = |one: &str| {
            let one = words(one);
            if one.is_empty() { one } else { format!("\"{one}\" ") }
        };
        let (first, last) = (quoted(&one.look.start_words), quoted(&one.look.end_words));
        let _ = write!(code, "    {from} {first}{start}{body}{end} {last}{to}");
        let said = words(&one.look.words);
        code.push_str(&if said.is_empty() { said } else { format!(" : {said}") });
        code.push('\n');
    }
    code
}

fn relation(tip: Tip, arrow: &'static str, general: &'static str) -> &'static str {
    match tip {
        Tip::Triangle => general,
        Tip::Diamond => "o",
        Tip::FilledDiamond => "*",
        Tip::Arrow | Tip::Open => arrow,
        _ => "",
    }
}

/// A name that Mermaid takes, and that no other class has.
fn name(shape: &Shape, told: &[&Shape]) -> String {
    let clean = |shape: &Shape| -> String {
        let letters = shape.called().chars();
        letters.map(|one| if one.is_alphanumeric() { one } else { '_' }).collect()
    };
    let own = clean(shape);
    let is_alone = told.iter().filter(|other| clean(other) == own).count() == 1;
    if is_alone && own.chars().any(char::is_alphanumeric) {
        own
    } else {
        format!("{own}_{}", shape.id.0)
    }
}

/// What goes between quotes.
fn words(text: &str) -> String {
    text.trim()
        .replace('#', "#35;")
        .replace('&', "#amp;")
        .replace('"', "#quot;")
        .replace('<', "#lt;")
        .replace('>', "#gt;")
        .replace('\n', "<br>")
}

fn hex(color: Color32) -> String {
    let [red, green, blue, _] = color.to_array();
    format!("#{red:02x}{green:02x}{blue:02x}")
}

const ACROSS: &str = "LR";
const DOWN: &str = "TD";
