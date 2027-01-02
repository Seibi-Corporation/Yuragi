//! Lanes, one beside another, and what each one holds. They are always
//! together: what happens to one is also for the rest.

use std::collections::HashSet;

use egui::{Rect, Vec2, pos2, vec2};

use super::super::models::{Diagram, ObjectId, Shape, ShapeKind};
use crate::core::theme::YuragiCanvas;

/// How the lanes of a diagram are together.
pub struct Pools;

impl Pools {
    /// Where the name of a lane is.
    #[must_use]
    pub fn name_of(kind: ShapeKind, frame: Rect) -> Rect {
        let [wide, tall] = [YuragiCanvas::LANE_NAME, YuragiCanvas::LANE_NAME_DOWN];
        if kind == ShapeKind::Lane {
            frame.with_max_x(frame.left() + wide.min(frame.width() / 2.0))
        } else {
            frame.with_max_y(frame.top() + tall.min(frame.height() / 2.0))
        }
    }

    /// The lanes that touch this one, and the ones that touch those, in order.
    #[must_use]
    pub fn stack(diagram: &Diagram, id: ObjectId) -> Vec<ObjectId> {
        let Some(lane) = diagram.shape(id).filter(|shape| shape.kind.is_lane()) else {
            return Vec::new();
        };
        let (kind, first) = (lane.kind, turned(lane.kind, lane.frame));
        let same = |one: f32, other: f32| (one - other).abs() < YuragiCanvas::LANE_NEAR;
        let all = diagram.shapes().iter().filter(|shape| shape.kind == kind);
        let all = all.map(|shape| (shape.id, turned(kind, shape.frame)));
        let mut column: Vec<_> = all
            .filter(|(_, frame)| {
                same(frame.left(), first.left()) && same(frame.width(), first.width())
            })
            .collect();
        column.sort_by(|one, other| one.1.top().total_cmp(&other.1.top()));
        let Some(place) = column.iter().position(|(one, _)| *one == id) else { return vec![id] };
        let joins = |above: usize| same(column[above].1.bottom(), column[above + 1].1.top());
        let from = (0..place).rev().take_while(|above| joins(*above)).last().unwrap_or(place);
        let to = (place..column.len() - 1).take_while(|above| joins(*above)).last();
        let to = to.map_or(place, |above| above + 1);
        column[from..=to].iter().map(|(id, _)| *id).collect()
    }

    /// What is over a lane, with its middle inside.
    #[must_use]
    pub fn inside(diagram: &Diagram, id: ObjectId) -> Vec<ObjectId> {
        let Some(lane) = diagram.shape(id).filter(|shape| shape.kind.is_lane()) else {
            return Vec::new();
        };
        let is_held =
            |shape: &Shape| !shape.kind.is_lane() && lane.frame.contains(shape.frame.center());
        let shapes = diagram.shapes().iter().filter(|shape| is_held(shape));
        shapes.map(|shape| shape.id).collect()
    }

    /// Some shapes with what their lanes hold, and with the rest of their
    /// lanes if it is `all` of them.
    #[must_use]
    pub fn with_contents(diagram: &Diagram, ids: &[ObjectId], all: bool) -> Vec<ObjectId> {
        let mut found = ids.to_vec();
        let mut known: HashSet<_> = ids.iter().copied().collect();
        let lanes: Vec<_> = ids
            .iter()
            .flat_map(|id| if all { Self::stack(diagram, *id) } else { vec![*id] })
            .collect();
        for lane in lanes {
            let more = std::iter::once(lane).chain(Self::inside(diagram, lane));
            found.extend(more.filter(|id| known.insert(*id)));
        }
        found
    }

    /// A lane beside another one, as large. The ones after it make room.
    pub fn add(diagram: &mut Diagram, id: ObjectId, is_before: bool) -> Option<ObjectId> {
        let lane = diagram.shape(id).filter(|shape| shape.kind.is_lane())?;
        let (kind, frame, swatch) = (lane.kind, lane.frame, lane.swatch);
        let stack = Self::stack(diagram, id);
        let place = stack.iter().position(|one| *one == id)? + usize::from(!is_before);
        let step = along(kind, turned(kind, frame).height());
        let moved = Self::with_contents(diagram, stack.get(place..)?, false);
        for one in moved {
            if let Some(shape) = diagram.shape_mut(one) {
                shape.translate(step);
            }
        }
        let frame = if is_before { frame } else { frame.translate(step) };
        let new = diagram.add(kind, frame, swatch);
        in_order(diagram, &Self::stack(diagram, new));
        Some(new)
    }

    /// Changes its place with the one before it or after it.
    pub fn reorder(diagram: &mut Diagram, id: ObjectId, is_before: bool) {
        let mut stack = Self::stack(diagram, id);
        let Some(place) = stack.iter().position(|one| *one == id) else { return };
        let other = if is_before { place.checked_sub(1) } else { place.checked_add(1) };
        let Some(other) = other.filter(|other| *other < stack.len()) else { return };
        let before = diagram.clone();
        let first = before.shape(stack[0]).map(|shape| turned(shape.kind, shape.frame).top());
        stack.swap(place, other);
        if let Some(top) = first {
            lay(&before, diagram, &stack, top, None);
        }
        in_order(diagram, &stack);
    }

    /// After a step: the lanes that were together still are, and what they hold
    /// goes with them.
    pub fn settle(before: &Diagram, diagram: &mut Diagram) {
        let lanes = before.shapes().iter().filter(|shape| shape.kind.is_lane());
        let changed: Vec<_> = lanes
            .filter(|lane| diagram.shape(lane.id).is_none_or(|new| new.frame != lane.frame))
            .map(|lane| lane.id)
            .collect();
        let mut done: HashSet<ObjectId> = HashSet::new();
        for id in changed {
            if done.contains(&id) {
                continue;
            }
            let stack = Self::stack(before, id);
            done.extend(&stack);
            settle_stack(before, diagram, &stack);
        }
    }
}

/// Behind everything, and the keyboard goes over them as they are read.
fn in_order(diagram: &mut Diagram, stack: &[ObjectId]) {
    for id in stack.iter().rev() {
        diagram.send_to_back(&[*id]);
    }
}

fn settle_stack(before: &Diagram, diagram: &mut Diagram, stack: &[ObjectId]) {
    let pairs: Vec<_> = stack
        .iter()
        .filter_map(|id| {
            let (old, new) = (before.shape(*id)?, diagram.shape(*id)?);
            Some((*id, turned(old.kind, old.frame), turned(old.kind, new.frame)))
        })
        .collect();
    let Some((_, first, now)) = pairs.first().copied() else { return };
    let is_moved = |old: &Rect, new: &Rect| old.min.distance(new.min) > YuragiCanvas::SAME_PLACE;
    let is_resized =
        |old: &Rect, new: &Rect| (old.size() - new.size()).length() > YuragiCanvas::SAME_PLACE;
    let Some(kind) = before.shape(stack[0]).map(|shape| shape.kind) else { return };
    let step =
        |(_, old, new): &(ObjectId, Rect, Rect)| turned(kind, *new).min - turned(kind, *old).min;
    let together = Pools::stack(diagram, pairs[0].0);
    let was_together = pairs.len() == stack.len();
    if was_together && pairs.iter().all(|(id, ..)| together.contains(id)) {
        // Somebody moved them already, each one or all at once.
        let by = step(&pairs[0]);
        let is_one = pairs.iter().all(|pair| (step(pair) - by).length() < YuragiCanvas::SAME_PLACE);
        let is_whole = !pairs.iter().any(|(_, old, new)| is_resized(old, new));
        if is_one && is_whole {
            for id in Pools::with_contents(before, stack, false) {
                shift(before, diagram, id, by);
            }
        }
        return;
    }
    let resized = pairs.iter().find(|(_, old, new)| is_resized(old, new));
    if let Some((id, _, new)) = resized {
        // Only the first one can carry the top edge of all.
        let top = if *id == pairs[0].0 { now.top() } else { first.top() };
        let sides = Some([new.left(), new.width()]);
        let order: Vec<_> = pairs.iter().map(|(id, ..)| *id).collect();
        lay(before, diagram, &order, top, sides);
        return;
    }
    if let Some(pair) = pairs.iter().find(|(_, old, new)| is_moved(old, new)) {
        let by = step(pair);
        for id in Pools::with_contents(before, stack, false) {
            shift(before, diagram, id, by);
        }
        return;
    }
    // One of them is gone: the rest come together.
    let order: Vec<_> = pairs.iter().map(|(id, ..)| *id).collect();
    let top = before.shape(stack[0]).map_or(first.top(), |one| turned(one.kind, one.frame).top());
    lay(before, diagram, &order, top, None);
}

/// One after another from `top`, each one with what it held.
fn lay(
    before: &Diagram,
    diagram: &mut Diagram,
    order: &[ObjectId],
    top: f32,
    sides: Option<[f32; 2]>,
) {
    let mut top = top;
    for id in order {
        let Some((kind, frame)) = diagram.shape(*id).map(|shape| (shape.kind, shape.frame)) else {
            continue;
        };
        let new = turned(kind, frame);
        let [left, wide] = sides.unwrap_or([new.left(), new.width()]);
        let place = Rect::from_min_size(pos2(left, top), vec2(wide, new.height()));
        let was = before.shape(*id).map_or(new, |shape| turned(kind, shape.frame));
        for one in Pools::inside(before, *id) {
            shift(before, diagram, one, along(kind, top - was.top()));
        }
        let place = turned(kind, place);
        if place != frame
            && let Some(shape) = diagram.shape_mut(*id)
        {
            shape.frame = place;
        }
        top += new.height();
    }
}

/// Moves what has not moved by itself.
fn shift(before: &Diagram, diagram: &mut Diagram, id: ObjectId, by: Vec2) {
    let was = before.shape(id).map(|shape| shape.frame);
    if by != Vec2::ZERO
        && diagram.shape(id).map(|shape| shape.frame) == was
        && let Some(shape) = diagram.shape_mut(id)
    {
        shape.translate(by);
    }
}

/// A column seen as if it was a row: what is across is down.
fn turned(kind: ShapeKind, frame: Rect) -> Rect {
    if kind == ShapeKind::Lane {
        return frame;
    }
    let turn = |place: egui::Pos2| pos2(place.y, place.x);
    Rect::from_min_max(turn(frame.min), turn(frame.max))
}

/// A step from a lane to the next one.
fn along(kind: ShapeKind, by: f32) -> Vec2 {
    if kind == ShapeKind::Lane { vec2(0.0, by) } else { vec2(by, 0.0) }
}
