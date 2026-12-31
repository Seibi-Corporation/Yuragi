use std::collections::HashMap;

use egui::{Pos2, Rect, Vec2};

use super::super::super::models::{Diagram, ObjectId, Shape, ShapeKind, Tip};
use super::{Arrange, Graph, on_step};

impl Arrange {
    /// How far each shape goes to be in order. The ones of a group, and what is
    /// inside of a package, go together. The middle of all stays in its place.
    #[must_use]
    pub fn moves(self, diagram: &Diagram, ids: &[ObjectId]) -> Vec<(ObjectId, Vec2)> {
        let units = units(diagram, ids);
        let bounds = |unit: &Vec<ObjectId>| {
            let frames = unit.iter().filter_map(|id| diagram.shape(*id)).map(|shape| shape.frame);
            frames.reduce(Rect::union).unwrap_or(Rect::ZERO)
        };
        let before: Vec<_> = units.iter().map(bounds).collect();
        let places: HashMap<_, _> = units
            .iter()
            .enumerate()
            .flat_map(|(place, unit)| unit.iter().map(move |id| (*id, place)))
            .collect();
        let mut graph =
            Graph { sizes: before.iter().map(Rect::size).collect(), ..Graph::default() };
        let mut looks = Vec::new();
        for one in diagram.connectors() {
            if let (Some(from), Some(to)) = (places.get(&one.from), places.get(&one.to)) {
                // The more general one goes first, wherever the arrow goes.
                let is_turned = one.look.end == Some(Tip::Triangle);
                looks.push(&one.look);
                graph.links.push(if is_turned { (*to, *from) } else { (*from, *to) });
            }
        }
        graph.along = Graph::along(looks.into_iter(), self);
        let after = self.frames(&graph);
        let all = |frames: &[Rect]| frames.iter().copied().reduce(Rect::union);
        let (Some(was), Some(is)) = (all(&before), all(&after)) else { return Vec::new() };
        let by = was.center() - is.size() / 2.0;
        let by = Pos2::new(on_step(by.x), on_step(by.y)).to_vec2();
        let steps = before.iter().zip(&after).map(|(was, is)| is.min + by - was.min);
        let moves = units.iter().zip(steps);
        moves.flat_map(|(unit, step)| unit.iter().map(move |id| (*id, step))).collect()
    }
}

/// What moves as one: groups, packages with what they have, and all the lines
/// of a sequence.
fn units(diagram: &Diagram, ids: &[ObjectId]) -> Vec<Vec<ObjectId>> {
    let shapes: Vec<&Shape> = ids.iter().filter_map(|id| diagram.shape(*id)).collect();
    let mut parents: Vec<usize> = (0..shapes.len()).collect();
    let mut groups: HashMap<u32, usize> = HashMap::new();
    let lines = shapes.iter().filter(|shape| shape.kind == ShapeKind::Lifeline);
    let lines = lines.map(|shape| shape.frame).reduce(Rect::union);
    let mut talk: Option<usize> = None;
    for (index, shape) in shapes.iter().enumerate() {
        if let Some(group) = shape.group {
            join(&mut parents, *groups.entry(group).or_insert(index), index);
        }
        if lines.is_some_and(|lines| lines.contains(shape.frame.center())) {
            join(&mut parents, *talk.get_or_insert(index), index);
        }
    }
    for (index, shape) in shapes.iter().enumerate() {
        if shape.kind != ShapeKind::Package {
            continue;
        }
        for (other, inside) in shapes.iter().enumerate() {
            if other != index && shape.frame.contains_rect(inside.frame) {
                join(&mut parents, index, other);
            }
        }
    }
    let mut units: Vec<Vec<ObjectId>> = Vec::new();
    let mut places: HashMap<usize, usize> = HashMap::new();
    for (index, shape) in shapes.iter().enumerate() {
        let root = root(&parents, index);
        let place = *places.entry(root).or_insert(units.len());
        if place == units.len() {
            units.push(Vec::new());
        }
        units[place].push(shape.id);
    }
    units
}

fn root(parents: &[usize], mut one: usize) -> usize {
    while parents[one] != one {
        one = parents[one];
    }
    one
}

fn join(parents: &mut [usize], one: usize, other: usize) {
    let (one, other) = (root(parents, one), root(parents, other));
    // The first one is the root, so the order of the drawing is kept.
    parents[one.max(other)] = one.min(other);
}
