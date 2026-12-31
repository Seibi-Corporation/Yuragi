use std::collections::HashMap;

use egui::{Pos2, Rect, Vec2, vec2};

use super::super::super::models::{Connector, ConnectorLook, Diagram, ObjectId, ShapeKind, Tip};
use super::super::{Arrange, Graph, Sections, Toward};
use crate::core::theme::{YuragiCanvas, YuragiSwatch, YuragiTypography};

/// A diagram as a text says it: who there is and who goes to whom, and not
/// where.
#[derive(Debug, Clone)]
pub(super) struct Sketch {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub groups: Vec<Group>,
    pub arrange: Arrange,
    names: HashMap<String, usize>,
}

#[derive(Debug, Clone)]
pub(super) struct Node {
    pub kind: ShapeKind,
    pub words: String,
    pub swatch: YuragiSwatch,
    pub group: Option<usize>,
}

#[derive(Debug, Clone)]
pub(super) struct Link {
    /// The nodes that it joins. One with the name of a group is the group.
    pub from: usize,
    pub to: usize,
    pub look: ConnectorLook,
}

/// Some nodes with a box around them.
#[derive(Debug, Clone)]
pub(super) struct Group {
    pub name: String,
    pub title: String,
    pub inside: Option<usize>,
}

/// A node or a group, inside of another group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Item {
    Node(usize),
    Group(usize),
}

impl Sketch {
    pub fn new(arrange: Arrange) -> Self {
        let (nodes, links, groups) = (Vec::new(), Vec::new(), Vec::new());
        Self { nodes, links, groups, arrange, names: HashMap::new() }
    }

    /// The node with that name, new if nobody said it before.
    pub fn node(&mut self, name: &str, kind: ShapeKind) -> usize {
        if let Some(index) = self.names.get(name) {
            return *index;
        }
        let index = self.add(kind, name.to_owned());
        self.names.insert(name.to_owned(), index);
        index
    }

    pub fn add(&mut self, kind: ShapeKind, words: String) -> usize {
        self.nodes.push(Node { kind, words, swatch: YuragiSwatch::default(), group: None });
        self.nodes.len() - 1
    }

    pub fn has(&self, name: &str) -> bool {
        self.names.contains_key(name)
    }

    pub fn link(&mut self, from: usize, to: usize, look: ConnectorLook) {
        self.links.push(Link { from, to, look });
    }

    /// Opens a group inside of another one.
    pub fn group(&mut self, name: &str, title: String, inside: Option<usize>) -> usize {
        self.groups.push(Group { name: name.to_owned(), title, inside });
        self.groups.len() - 1
    }

    /// The nodes that are only another name of a group.
    fn doubles(&self) -> HashMap<usize, usize> {
        let groups = self.groups.iter().enumerate();
        let pairs = groups.filter(|(_, group)| !group.name.is_empty());
        pairs.filter_map(|(at, group)| Some((*self.names.get(&group.name)?, at))).collect()
    }

    pub fn build(&self) -> Diagram {
        let mut frames = HashMap::new();
        self.place(None, Pos2::ZERO, &mut frames);
        let mut diagram = Diagram::default();
        // The outer boxes first, behind all.
        let mut boxes: Vec<_> = (0..self.groups.len()).collect();
        boxes.sort_by_key(|group| self.depth(*group));
        let mut boxes_ids = HashMap::new();
        for group in boxes {
            if let Some(frame) = frames.get(&Item::Group(group)) {
                let id = diagram.add(ShapeKind::Package, *frame, YuragiSwatch::default());
                boxes_ids.insert(group, id);
                if let Some(shape) = diagram.shape_mut(id) {
                    shape.text.clone_from(&self.groups[group].title);
                }
            }
        }
        let mut ids = vec![ObjectId::default(); self.nodes.len()];
        for (index, node) in self.nodes.iter().enumerate() {
            let Some(frame) = frames.get(&Item::Node(index)) else { continue };
            ids[index] = diagram.add(node.kind, *frame, node.swatch);
            if let Some(shape) = diagram.shape_mut(ids[index]) {
                shape.text.clone_from(&node.words);
            }
        }
        for (node, group) in self.doubles() {
            ids[node] = boxes_ids.get(&group).copied().unwrap_or_default();
        }
        for link in &self.links {
            diagram.join(Connector {
                id: ObjectId::default(),
                from: ids[link.from],
                to: ids[link.to],
                from_pin: None,
                to_pin: None,
                look: link.look.clone(),
            });
        }
        diagram
    }

    fn depth(&self, group: usize) -> usize {
        std::iter::successors(Some(group), |one| self.groups[*one].inside)
            .take(self.groups.len())
            .count()
    }

    /// Puts in order what is inside of a group, and gives how large it is.
    fn place(&self, inside: Option<usize>, corner: Pos2, frames: &mut HashMap<Item, Rect>) -> Vec2 {
        let doubles = self.doubles();
        let nodes = self.nodes.iter().enumerate();
        let nodes = nodes.filter(|(at, node)| node.group == inside && !doubles.contains_key(at));
        let mut items: Vec<_> = nodes.map(|(index, _)| Item::Node(index)).collect();
        let groups = self.groups.iter().enumerate().filter(|(_, group)| group.inside == inside);
        items.extend(groups.map(|(index, _)| Item::Group(index)));
        let margin = YuragiCanvas::GROUP_MARGIN;
        let edge = vec2(margin, margin + YuragiCanvas::PACKAGE_TAB[1]);
        // First each group by itself, to know its size.
        let mut own: HashMap<Item, HashMap<Item, Rect>> = HashMap::new();
        let along = Graph::along(self.links.iter().map(|link| &link.look), self.arrange);
        let mut graph = Graph { along, ..Graph::default() };
        for item in &items {
            graph.sizes.push(match item {
                Item::Node(index) => size(&self.nodes[*index]),
                Item::Group(index) => {
                    let mut frames = HashMap::new();
                    let size = self.place(Some(*index), Pos2::ZERO, &mut frames);
                    own.insert(*item, frames);
                    size + edge + Vec2::splat(margin)
                }
            });
        }
        let places: HashMap<Item, usize> =
            items.iter().enumerate().map(|(index, item)| (*item, index)).collect();
        // A link to something inside of a group is a link to the group.
        let find = |node: usize| {
            let double = doubles.get(&node);
            let mut item = double.map_or(Item::Node(node), |group| Item::Group(*group));
            let mut group =
                double.map_or(self.nodes[node].group, |group| self.groups[*group].inside);
            for _ in 0..=self.groups.len() {
                if let Some(place) = places.get(&item) {
                    return Some(*place);
                }
                item = Item::Group(group?);
                group = self.groups[group?].inside;
            }
            None
        };
        for link in &self.links {
            if let (Some(from), Some(to)) = (find(link.from), find(link.to)) {
                // The more general one goes first, wherever the arrow goes.
                let is_turned = link.look.end == Some(Tip::Triangle);
                graph.links.push(if is_turned { (to, from) } else { (from, to) });
            }
        }
        let placed = self.arrange.frames(&graph);
        let mut all = Vec2::ZERO;
        for (item, frame) in items.iter().zip(placed) {
            all = all.max(frame.max.to_vec2());
            let frame = frame.translate(corner.to_vec2());
            frames.insert(*item, frame);
            for (inner, place) in own.remove(item).into_iter().flatten() {
                frames.insert(inner, place.translate(frame.min.to_vec2() + edge));
            }
        }
        // Its title has to fit in the tab.
        if let Some(group) = inside {
            let title = Sections::width(&self.groups[group].title);
            let title = title + YuragiCanvas::TEXT_MARGIN * 2.0;
            all.x = all.x.max(title / YuragiCanvas::PACKAGE_TAB[0] - margin * 2.0);
            all = on_grid(all);
        }
        all
    }
}

/// How large a node has to be for its words.
fn size(node: &Node) -> Vec2 {
    let usual = node.kind.size();
    if node.kind.has_sections() {
        let words = vec2(Sections::width(&node.words), Sections::height(&node.words));
        return on_grid(words.max(vec2(YuragiCanvas::CLASS[0], 0.0)));
    }
    let fixed = [ShapeKind::Actor, ShapeKind::Start, ShapeKind::Finish, ShapeKind::Lifeline];
    if fixed.contains(&node.kind) {
        return usual;
    }
    let lines = node.words.lines().count().max(1);
    let high = f32::from(u16::try_from(lines).unwrap_or(u16::MAX)) * YuragiTypography::BODY.line;
    let part = node.kind.text_width();
    let words = vec2(Sections::width(&node.words) / part, high / part + YuragiCanvas::STUB);
    on_grid(words.max(YuragiCanvas::NODE.into()))
}

fn on_grid(size: Vec2) -> Vec2 {
    let snap = YuragiCanvas::SNAP * 2.0;
    vec2((size.x / snap).ceil() * snap, (size.y / snap).ceil() * snap)
}

/// `TD`, `LR` and the others, in lower case.
pub(super) fn toward(word: &str) -> Option<Toward> {
    match word {
        "td" | "tb" => Some(Toward::Down),
        "lr" => Some(Toward::Right),
        "rl" => Some(Toward::Left),
        "bt" => Some(Toward::Up),
        _ => None,
    }
}
