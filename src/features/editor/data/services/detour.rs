use egui::{Pos2, Rect, pos2};

use super::super::models::{Connector, Diagram, LineWay, ObjectId, Shape, ShapeKind, Side};
use super::ConnectorRoute;
use crate::core::theme::YuragiCanvas;

/// Another way for a connector that would go over a shape.
pub struct Detour;

/// With more than these to look at in each picture, the lines go straight on.
const MOST: usize = 60_000;
/// How many times a way is made wider for what it finds.
const TRIES: usize = 4;
/// To go over another line costs as much as this many turns.
const SHARED: usize = 20;

impl Detour {
    /// The frames of the shapes, if it is worth it to go around them.
    pub fn frames(diagram: &Diagram, frame: impl Fn(&Shape) -> Rect) -> Vec<(&Shape, Rect)> {
        if diagram.shapes().len() * diagram.connectors().len() > MOST {
            return Vec::new();
        }
        let is_solid = |shape: &&Shape| shape.kind != ShapeKind::Lifeline && !shape.kind.is_lane();
        let shapes = diagram.shapes().iter().map(AsRef::as_ref).filter(is_solid);
        shapes.map(|shape| (shape, frame(shape))).collect()
    }

    /// A way that goes over fewer shapes than the one at `index`, if there is one.
    pub fn around(
        one: &Connector,
        ends: [Rect; 2],
        index: usize,
        ways: &[(ObjectId, Vec<Pos2>)],
        shapes: &[(&Shape, Rect)],
    ) -> Option<Vec<Pos2>> {
        let usual = &ways[index].1;
        let is_free = one.from_pin.is_none() && one.to_pin.is_none() && one.from != one.to;
        if !is_free || one.look.way != LineWay::Square {
            return None;
        }
        // What has an end inside, or is inside of an end, is not in the way.
        let is_in_way = |(shape, frame): &&(&Shape, Rect)| {
            let touches = |end: &Rect| frame.contains_rect(*end) || end.contains_rect(*frame);
            shape.id != one.from && shape.id != one.to && !ends.iter().any(touches)
        };
        let crossed = |way: &[Pos2]| -> Vec<Rect> {
            let frames = shapes.iter().filter(is_in_way).map(|(_, frame)| *frame);
            frames.filter(|frame| goes_over(way, *frame)).collect()
        };
        let first = crossed(usual);
        if first.is_empty() {
            return None;
        }
        let cost = |way: &[Pos2], over: usize| {
            let long: f32 = way.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
            // Over another line they would look like one.
            let shared = ways.iter().enumerate();
            let shared = shared.filter(|(at, (_, other))| *at != index && goes_along(way, other));
            let shared = shared.count();
            let turns = (way.len() + shared * SHARED) as f32;
            (over, long + turns * YuragiCanvas::STUB)
        };
        let mut best = (cost(usual, first.len()), None);
        let mut look = |way: Vec<Pos2>, over: usize| {
            let cost = cost(&way, over);
            if cost.0 < best.0.0 || (cost.0 == best.0.0 && cost.1 < best.0.1) {
                best = (cost, Some(way));
            }
        };
        for out in Side::ALL {
            for into in Side::ALL {
                let [start, end] = [(out, ends[0]), (into, ends[1])]
                    .map(|(side, frame)| (side.middle(frame), side));
                let way = ConnectorRoute::joined(start, end);
                let over = crossed(&way).len();
                look(way, over);
            }
        }
        for side in Side::ALL {
            let mut far = first.iter().copied().fold(ends[0].union(ends[1]), Rect::union);
            for step in 0..TRIES {
                let step = f32::from(u8::try_from(step).unwrap_or(u8::MAX));
                let away = YuragiCanvas::STUB + step * YuragiCanvas::LANE;
                let way = beyond(side, ends, far, away);
                let over = crossed(&way);
                look(way, over.len());
                far = over.into_iter().fold(far, Rect::union);
            }
        }
        best.1
    }
}

/// Out of one side, past everything, and back into the same side.
fn beyond(side: Side, ends: [Rect; 2], far: Rect, away: f32) -> Vec<Pos2> {
    let [start, end] = ends.map(|frame| side.middle(frame));
    let edge = side.middle(far) + side.direction() * away;
    let turns = if side.is_horizontal() {
        [pos2(edge.x, start.y), pos2(edge.x, end.y)]
    } else {
        [pos2(start.x, edge.y), pos2(end.x, edge.y)]
    };
    vec![start, turns[0], turns[1], end]
}

/// The lines only go up, down or to the sides, so each one is a thin box.
fn goes_over(way: &[Pos2], frame: Rect) -> bool {
    let frame = frame.shrink(1.0);
    way.windows(2).any(|pair| frame.intersects(Rect::from_two_pos(pair[0], pair[1])))
}

/// Some stretch of both goes over the same place.
fn goes_along(way: &[Pos2], other: &[Pos2]) -> bool {
    let is_shared = |one: &[Pos2], two: &[Pos2]| {
        let [one, two] = [one, two].map(|pair| Rect::from_two_pos(pair[0], pair[1]));
        let shared = one.expand(1.0).intersect(two.expand(1.0));
        shared.is_positive() && shared.size().max_elem() > YuragiCanvas::STUB
    };
    way.windows(2).any(|one| other.windows(2).any(|two| is_shared(one, two)))
}
