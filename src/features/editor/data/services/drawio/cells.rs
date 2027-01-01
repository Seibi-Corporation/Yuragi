use std::collections::{HashMap, HashSet};

use egui::{Pos2, Rect, Vec2, pos2, vec2};
use usvg::roxmltree::Node;

use super::markup::plain;
use super::style::Style;
use super::unpack::parse;

/// One thing of a page, as draw.io writes it.
#[derive(Debug, Clone, Default)]
pub(super) struct Cell {
    pub id: String,
    pub parent: String,
    pub words: String,
    pub style: Style,
    pub is_edge: bool,
    pub is_vertex: bool,
    pub source: Option<String>,
    pub target: Option<String>,
    /// Where it is, from the corner of the page.
    pub frame: Option<Rect>,
    /// Where a line goes, when its ends are not in a figure.
    pub way: Vec<Pos2>,
    /// It is a part of its line: some words on it.
    pub is_on_line: bool,
    /// Where on its line it is, from -1 to 1.
    pub along: f32,
}

/// Farther than this, nobody draws.
const FAR: f32 = 1e6;
/// A thing inside a thing, and so on.
const DEEPEST: usize = 100;

pub(super) fn read(text: &str) -> Option<Vec<Cell>> {
    let document = parse(text)?;
    let root = document.descendants().find(|node| node.has_tag_name("root"));
    let Some(root) = root else { return Some(Vec::new()) };
    let mut cells = Vec::new();
    let mut hidden: HashSet<String> = HashSet::new();
    for node in root.children().filter(Node::is_element) {
        // One with data of the person has the cell inside.
        let is_cell = node.has_tag_name("mxCell");
        let inside = node.children().find(|node| node.has_tag_name("mxCell"));
        let Some(cell) = (if is_cell { Some(node) } else { inside }) else { continue };
        let id = node.attribute("id").unwrap_or_default();
        let parent = cell.attribute("parent").unwrap_or_default();
        if cell.attribute("visible") == Some("0") || hidden.contains(parent) {
            hidden.insert(id.to_owned());
            continue;
        }
        let words = node.attribute("label").or_else(|| cell.attribute("value"));
        cells.push(one(cell, id, parent, words.unwrap_or_default()));
    }
    place(&mut cells);
    Some(cells)
}

fn one(cell: Node<'_, '_>, id: &str, parent: &str, words: &str) -> Cell {
    let style = Style::read(cell.attribute("style").unwrap_or_default());
    let is = |name: &str| cell.attribute(name) == Some("1");
    let end = |name: &str| cell.attribute(name).map(ToOwned::to_owned);
    let geometry = cell.children().find(|node| node.has_tag_name("mxGeometry"));
    let number = |node: Node<'_, '_>, name: &str| {
        let number = node.attribute(name).and_then(|text| text.parse::<f32>().ok());
        number.filter(|number| number.is_finite()).unwrap_or_default().clamp(-FAR, FAR)
    };
    let point = |node: Node<'_, '_>| pos2(number(node, "x"), number(node, "y"));
    let is_relative = geometry.is_some_and(|node| node.attribute("relative") == Some("1"));
    let frame = geometry.filter(|_| is("vertex")).map(|node| {
        let size = vec2(number(node, "width"), number(node, "height")).max(Vec2::ZERO);
        Rect::from_min_size(point(node), size)
    });
    let named = |name: &str| {
        let points = geometry?.children().filter(|node| node.has_tag_name("mxPoint"));
        points.into_iter().find(|node| node.attribute("as") == Some(name)).map(point)
    };
    let middle = geometry.into_iter().flat_map(|node| node.children());
    let middle = middle.filter(|node| node.has_tag_name("Array")).flat_map(|node| node.children());
    let middle = middle.filter(|node| node.has_tag_name("mxPoint")).map(point);
    let way = named("sourcePoint").into_iter().chain(middle).chain(named("targetPoint"));
    // Without tags, a text says what it says.
    let has_tags = style.is_on("html") || words.contains("&lt;");
    Cell {
        id: id.to_owned(),
        parent: parent.to_owned(),
        words: if has_tags { plain(words) } else { words.trim().to_owned() },
        is_edge: is("edge"),
        is_vertex: is("vertex"),
        source: end("source"),
        target: end("target"),
        frame,
        way: way.collect(),
        is_on_line: is_relative,
        along: geometry.map_or(0.0, |node| number(node, "x")),
        style,
    }
}

/// What is inside another one says where it is from its corner.
fn place(cells: &mut [Cell]) {
    let parents: HashMap<_, _> = cells
        .iter()
        .map(|cell| {
            let corner = cell.frame.filter(|_| !cell.is_on_line);
            (
                cell.id.clone(),
                (cell.parent.clone(), corner.map_or(Vec2::ZERO, |at| at.min.to_vec2())),
            )
        })
        .collect();
    let boxes: HashMap<_, _> = cells
        .iter()
        .filter(|cell| cell.is_vertex)
        .filter_map(|cell| Some((cell.id.clone(), cell.frame?.size())))
        .collect();
    for cell in cells {
        // One that is stuck to a box says which part of the box it is in.
        if let Some(size) = boxes.get(&cell.parent).filter(|_| cell.is_vertex && cell.is_on_line) {
            cell.is_on_line = false;
            cell.frame = cell.frame.map(|frame| {
                Rect::from_min_size((frame.min.to_vec2() * *size).to_pos2(), frame.size())
            });
        }
        let (mut by, mut parent, mut depth) = (Vec2::ZERO, &cell.parent, 0);
        while let Some((next, corner)) = parents.get(parent).filter(|_| depth < DEEPEST) {
            by += *corner;
            (parent, depth) = (next, depth + 1);
        }
        cell.frame = cell.frame.map(|frame| frame.translate(by));
        cell.way.iter_mut().for_each(|point| *point += by);
    }
}
