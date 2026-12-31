use std::collections::HashMap;

use egui::{Pos2, Rect};

use super::super::models::{Connector, Diagram, ObjectId, Shape};
use super::{ConnectorRoute, Detour, Sections};
use crate::core::theme::YuragiCanvas;

/// The ways of the lines of a circuit. Two that say different things never go
/// one over the other.
#[derive(Debug, Clone, Default)]
pub struct Lanes {
    routes: HashMap<ObjectId, Vec<Pos2>>,
    /// How far from the middle each one goes, among the ones that join the same
    /// two shapes.
    beside: HashMap<ObjectId, f32>,
}

/// A line that goes up or down: whose it is, where, and from where to where.
struct Taken {
    from: (ObjectId, Option<u32>),
    x: f32,
    top: f32,
    bottom: f32,
}

/// With more lines than these nobody follows one, and it would take long.
const MOST_LINES: usize = 2000;
/// How many places are tried at each side.
const MOST_TRIES: u8 = 12;

impl Lanes {
    /// `frame` says where each shape is seen now.
    #[must_use]
    pub fn of(diagram: &Diagram, frame: impl Fn(&Shape) -> Rect) -> Self {
        let is_line = |one: &&Connector| one.from_pin.is_some() || one.to_pin.is_some();
        let lines: Vec<_> = diagram.connectors().iter().filter(is_line).collect();
        let mut lanes = Self { beside: beside(diagram, &frame), ..Self::default() };
        lanes.go_around(diagram, &frame);
        if lines.len() > MOST_LINES {
            return lanes;
        }
        let mut taken: Vec<Taken> = Vec::new();
        for one in lines {
            let (Some(from), Some(to)) = (diagram.shape(one.from), diagram.shape(one.to)) else {
                continue;
            };
            let mut route = ConnectorRoute::of(one, (from, frame(from)), (to, frame(to)));
            // The ones with a stretch up or down between two to the sides.
            if let [start, first, second, end] = &mut route[..]
                && (first.x - second.x).abs() < 1.0
                && (start.y - first.y).abs() < 1.0
                && (second.y - end.y).abs() < 1.0
            {
                let from = (one.from, one.from_pin);
                let (top, bottom) = (first.y.min(second.y), first.y.max(second.y));
                let edge = YuragiCanvas::LANE;
                let (left, right) = (start.x.min(end.x) + edge, start.x.max(end.x) - edge);
                let is_free = |x: f32| {
                    taken.iter().all(|other| {
                        other.from == from
                            || (other.x - x).abs() >= YuragiCanvas::LANE
                            || other.top >= bottom
                            || other.bottom <= top
                    })
                };
                let tries = (0..=MOST_TRIES).flat_map(|step| {
                    let away = f32::from(step) * YuragiCanvas::LANE;
                    [first.x + away, first.x - away]
                });
                let x = tries.filter(|x| (left..=right).contains(x)).find(|x| is_free(*x));
                let x = x.unwrap_or(first.x);
                (first.x, second.x) = (x, x);
                taken.push(Taken { from, x, top, bottom });
            }
            lanes.routes.insert(one.id, route);
        }
        lanes
    }

    /// The ones that would go over a shape take another way.
    fn go_around(&mut self, diagram: &Diagram, frame: impl Fn(&Shape) -> Rect) {
        let shapes = Detour::frames(diagram, &frame);
        if shapes.is_empty() {
            return;
        }
        let mut ways: Vec<(ObjectId, Vec<Pos2>)> = Vec::new();
        for one in diagram.connectors() {
            let (Some(from), Some(to)) = (diagram.shape(one.from), diagram.shape(one.to)) else {
                continue;
            };
            ways.push((one.id, self.route(one, (from, frame(from)), (to, frame(to)))));
        }
        for index in 0..ways.len() {
            let Some(one) = diagram.connector(ways[index].0) else { continue };
            let (Some(from), Some(to)) = (diagram.shape(one.from), diagram.shape(one.to)) else {
                continue;
            };
            let ends = [frame(from), frame(to)];
            if let Some(way) = Detour::around(one, ends, index, &ways, &shapes) {
                self.routes.insert(one.id, way.clone());
                ways[index].1 = way;
            }
        }
    }

    /// The way of a connector between two shapes seen in these frames.
    #[must_use]
    pub fn route(&self, one: &Connector, from: (&Shape, Rect), to: (&Shape, Rect)) -> Vec<Pos2> {
        let own = self.routes.get(&one.id).cloned();
        own.unwrap_or_else(|| {
            let shift = self.beside.get(&one.id).copied().unwrap_or_default();
            ConnectorRoute::beside(one, from, to, shift)
        })
    }
}

/// The places of the connectors that go between the same two shapes.
fn beside(diagram: &Diagram, frame: impl Fn(&Shape) -> Rect) -> HashMap<ObjectId, f32> {
    let mut pairs: HashMap<(ObjectId, ObjectId), Vec<&Connector>> = HashMap::new();
    let is_free = |one: &&Connector| one.from_pin.is_none() && one.to_pin.is_none();
    for one in diagram.connectors().iter().filter(is_free) {
        pairs.entry((one.from.min(one.to), one.from.max(one.to))).or_default().push(one);
    }
    let mut places = HashMap::new();
    for ((first, last), several) in pairs.into_iter().filter(|(_, several)| several.len() > 1) {
        let middle = if first == last { 0.0 } else { (several.len() - 1) as f32 / 2.0 };
        // One over the other, their words are side by side.
        let centers = [first, last].map(|id| diagram.shape(id).map(|shape| frame(shape).center()));
        let is_tall = matches!(centers, [Some(one), Some(two)]
            if (one.y - two.y).abs() > (one.x - two.x).abs());
        let words = several.iter().map(|one| Sections::width(&one.look.words));
        let widest = if is_tall { words.fold(0.0, f32::max) } else { 0.0 };
        let apart = widest.max(YuragiCanvas::CONNECTORS_APART);
        for (index, one) in several.into_iter().enumerate() {
            places.insert(one.id, (index as f32 - middle) * apart);
        }
    }
    places
}
