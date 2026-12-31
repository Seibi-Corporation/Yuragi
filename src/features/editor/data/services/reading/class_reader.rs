use super::super::super::models::{ConnectorLook, LineStyle, ShapeKind, Tip};
use super::super::{Arrange, Toward};
use super::relation::Relation;
use super::sketch::Sketch;
use super::{Read, TextProblem, TextProblemKind, marks, unknown};
use crate::core::theme::YuragiSwatch;

/// A class while it is read: what it is, what it has, and what it does.
#[derive(Debug, Clone, Default)]
struct Class {
    node: usize,
    name: String,
    what: String,
    has: Vec<String>,
    does: Vec<String>,
}

/// `classDiagram` of Mermaid, and the classes of `PlantUML`.
pub(super) fn read(text: &str) -> Read<Sketch> {
    // Who inherits goes below, and its arrow goes up.
    let mut sketch = Sketch::new(Arrange::Flow(Toward::Down));
    let mut classes: Vec<Class> = Vec::new();
    let mut open: Option<(usize, usize)> = None;
    for (number, line) in marks::lines(text) {
        if let Some((class, _)) = open {
            match line.strip_suffix('}') {
                Some(last) => {
                    member(&mut classes[class], last);
                    open = None;
                }
                None => member(&mut classes[class], line),
            }
            continue;
        }
        let low = line.to_lowercase();
        let first = low.split_whitespace().next().unwrap_or_default();
        match first {
            "" | "classdiagram" | "direction" | "note" | "skinparam" | "hide" | "show"
            | "title" | "left" | "}" | "namespace" | "package" | "style" | "classdef" | "click" => {
                continue;
            }
            _ if low.starts_with('@') || low.starts_with('!') || low.starts_with(COMMENT) => {
                continue;
            }
            _ => {}
        }
        // `<<interface>> Speaks`.
        if let Some((what, name)) = line.strip_prefix(OPEN).and_then(|line| line.split_once(CLOSE))
        {
            let class = find(name, &mut classes, &mut sketch);
            what.trim().clone_into(&mut classes[class].what);
            continue;
        }
        if let Some((kind, rest)) = declared(line) {
            let (rest, is_open) = match rest.strip_suffix('{') {
                Some(rest) => (rest.trim(), true),
                None => (rest, false),
            };
            let (rest, inside) = match rest.split_once('{') {
                Some((rest, inside)) => (rest.trim(), Some(inside.trim_end_matches('}'))),
                None => (rest, None),
            };
            let (names, parents) = parents(rest);
            let (short, long) = marks::alias(names);
            let class = find(&short, &mut classes, &mut sketch);
            if long != short {
                classes[class].name = long;
            }
            if kind != CLASS {
                kind.clone_into(&mut classes[class].what);
            }
            for (parent, is_dashed) in parents {
                let parent = find(&parent, &mut classes, &mut sketch);
                let line = if is_dashed { LineStyle::Dashed } else { LineStyle::Solid };
                let end = Some(Tip::Triangle);
                let look = ConnectorLook { end, line, ..ConnectorLook::default() };
                sketch.link(classes[class].node, classes[parent].node, look);
            }
            for one in inside.into_iter().flat_map(|inside| inside.split(';')) {
                member(&mut classes[class], one);
            }
            if is_open {
                open = Some((class, number));
            }
            continue;
        }
        if let Some(relation) = Relation::read(line) {
            let from = find(&relation.from, &mut classes, &mut sketch);
            let to = find(&relation.to, &mut classes, &mut sketch);
            sketch.link(classes[from].node, classes[to].node, relation.look);
            continue;
        }
        // `Dog : +name`.
        let (name, one) = line.split_once(':').ok_or_else(|| unknown(number, line))?;
        let class = find(name, &mut classes, &mut sketch);
        member(&mut classes[class], one);
    }
    if let Some((_, line)) = open {
        return Err(TextProblem { line, kind: TextProblemKind::NotClosed });
    }
    finish(classes, &mut sketch);
    Ok(sketch)
}

const COMMENT: char = '\'';
const OPEN: &str = "<<";
const CLOSE: &str = ">>";
const CLASS: &str = "class";
const KINDS: [&str; 5] = [CLASS, "interface", "abstract", "enum", "entity"];

/// `interface Speaks`, and `abstract class Animal`.
fn declared(line: &str) -> Option<(&'static str, &str)> {
    let kind = KINDS.into_iter().find(|kind| marks::after(line, kind).is_some())?;
    let rest = marks::after(line, kind)?;
    Some((kind, marks::after(rest, CLASS).unwrap_or(rest)))
}

/// `Dog extends Animal implements Speaks`. The second ones have dashes.
fn parents(text: &str) -> (&str, Vec<(String, bool)>) {
    let mut found = Vec::new();
    let mut name = text;
    for (mark, is_dashed) in [(" implements ", true), (" extends ", false)] {
        if let Some((before, after)) = name.split_once(mark) {
            let parents = after.split(',').map(|one| (one.trim().to_owned(), is_dashed));
            found.extend(parents.filter(|(one, _)| !one.is_empty()));
            name = before;
        }
    }
    (name, found)
}

fn find(name: &str, classes: &mut Vec<Class>, sketch: &mut Sketch) -> usize {
    let name = name.trim().trim_matches([marks::QUOTE, '`']);
    let name = name.split(":::").next().unwrap_or_default().trim();
    let node = sketch.node(name, ShapeKind::Class);
    if let Some(index) = classes.iter().position(|class| class.node == node) {
        return index;
    }
    // `List~Dog~` is a list of dogs.
    let shown = match name.split_once('~') {
        Some((name, of)) => [name, "<", of.trim_end_matches('~'), ">"].concat(),
        None => name.to_owned(),
    };
    classes.push(Class { node, name: shown, ..Class::default() });
    classes.len() - 1
}

/// What does something has parentheses.
fn member(class: &mut Class, line: &str) {
    let line = line.trim().trim_end_matches(['$', '*']);
    let is_line = line.chars().all(|letter| matches!(letter, '-' | '.' | '_' | '='));
    if is_line {
        return;
    }
    if let Some(what) = line.strip_prefix(OPEN).and_then(|line| line.strip_suffix(CLOSE)) {
        what.trim().clone_into(&mut class.what);
        return;
    }
    let mut words = marks::words(line).replace(['\n', '~'], &' '.to_string());
    if words.contains('(') {
        words = words.replace(") ", "): ").replace(":  ", ": ").replace(": : ", ": ");
        class.does.push(words);
    } else {
        class.has.push(words);
    }
}

fn finish(classes: Vec<Class>, sketch: &mut Sketch) {
    for class in classes {
        let mut words = String::new();
        if !class.what.is_empty() {
            words =
                ['«'.to_string(), class.what.clone(), '»'.to_string(), '\n'.to_string()].concat();
        }
        words.push_str(&class.name);
        for part in [&class.has, &class.does] {
            if !part.is_empty() {
                words.push_str(BREAK);
                words.push_str(&part.join("\n"));
            }
        }
        let node = &mut sketch.nodes[class.node];
        node.words = words;
        if !class.what.is_empty() {
            node.swatch = YuragiSwatch::Blue;
        }
    }
}

const BREAK: &str = "\n--\n";
