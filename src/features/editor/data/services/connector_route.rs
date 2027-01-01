use egui::{Pos2, Rect, Vec2, pos2, vec2};

use super::super::models::{Connector, LineWay, Shape, ShapeKind, Side};
use super::{LinePath, TechPlaces};
use crate::core::theme::YuragiCanvas;

/// Finds the way of a connector: straight lines with square turns.
pub struct ConnectorRoute;

impl ConnectorRoute {
    /// The way of a connector between two shapes that are seen in these frames.
    #[must_use]
    pub fn of(one: &Connector, from: (&Shape, Rect), to: (&Shape, Rect)) -> Vec<Pos2> {
        Self::beside(one, from, to, 0.0)
    }

    /// The same, this far from the middle of its sides, when there are others
    /// between the same shapes.
    #[must_use]
    pub fn beside(
        one: &Connector,
        from: (&Shape, Rect),
        to: (&Shape, Rect),
        shift: f32,
    ) -> Vec<Pos2> {
        let joined = |(shape, frame): (&Shape, Rect)| {
            let bare = shape.tech.as_ref().map(|tech| TechPlaces::joined(tech, frame));
            bare.unwrap_or_else(|| joined_at(shape, frame))
        };
        let (start, end) = (joined(from), joined(to));
        let mut route = Self::between_sides(one, (from.0, start), (to.0, end), shift);
        if from.0.tech.is_some() {
            leave_name(&mut route, start.bottom(), from.1);
        }
        if to.0.tech.is_some() {
            route.reverse();
            leave_name(&mut route, end.bottom(), to.1);
            route.reverse();
        }
        route
    }

    fn between_sides(
        one: &Connector,
        from: (&Shape, Rect),
        to: (&Shape, Rect),
        shift: f32,
    ) -> Vec<Pos2> {
        if one.from == one.to && one.from_pin.is_none() {
            return LinePath::around(from.1, shift);
        }
        let place = |(shape, frame): (&Shape, Rect), pin: Option<u32>| {
            shape.pin(pin).map(|pin| (pin.place(frame), pin.side))
        };
        let (start, end) = (place(from, one.from_pin), place(to, one.to_pin));
        let is_free = start.is_none() && end.is_none();
        match one.look.way {
            LineWay::Straight if is_free => return LinePath::straight(from, to, shift),
            LineWay::Square if is_free => return Self::shifted_between(from.1, to.1, shift),
            _ => {}
        }
        let (start_side, end_side) = Self::sides(from.1, to.1, is_free, one.look.way);
        let start = start.unwrap_or((start_side.middle(from.1), start_side));
        let end = end.unwrap_or((end_side.middle(to.1), end_side));
        match one.look.way {
            LineWay::Straight => return vec![start.0, end.0],
            LineWay::Curved => {
                let aside = |side: Side| {
                    if side.is_horizontal() { vec2(0.0, shift) } else { vec2(shift, 0.0) }
                };
                return LinePath::curve(
                    (start.0 + aside(start.1), start.1),
                    (end.0 + aside(end.1), end.1),
                );
            }
            LineWay::Square => {}
        }
        // The lines of different pins turn at different places, or they would
        // look like one.
        let away = |shape: &Shape, frame: Rect, pin: Option<u32>| {
            let along = shape.pin(pin).map_or(0.5, |pin| pin.along);
            (0.5 - along) * YuragiCanvas::LINES_APART.max(frame.height() / 2.0)
        };
        // The ones that leave together open like a fan, and do not cross.
        let fan = away(from.0, from.1, one.from_pin);
        let fan = if end.0.y < start.0.y { -fan } else { fan };
        Self::shifted(start, end, fan + away(to.0, to.1, one.to_pin))
    }

    /// From a point that looks to one side, to another one. It leaves and
    /// arrives straight.
    #[must_use]
    pub fn joined(start: (Pos2, Side), end: (Pos2, Side)) -> Vec<Pos2> {
        Self::shifted(start, end, 0.0)
    }

    /// The same, with its turn this far from the middle.
    fn shifted((start, out): (Pos2, Side), (end, into): (Pos2, Side), shift: f32) -> Vec<Pos2> {
        let leave = start + out.direction() * YuragiCanvas::STUB;
        let arrive = end + into.direction() * YuragiCanvas::STUB;
        let room = (arrive - leave).abs() / 2.0;
        let shift = Vec2::splat(shift).clamp(-room, room);
        let middle = leave + (arrive - leave) / 2.0 + shift;
        // How much is ahead of a point that looks to a side.
        let ahead = |side: Side, from: Pos2, to: Pos2| side.direction().dot(to - from) >= 0.0;
        let turns = match (out.is_horizontal(), into.is_horizontal()) {
            (true, true) if ahead(out, leave, arrive) && ahead(into, arrive, leave) => {
                vec![pos2(middle.x, start.y), pos2(middle.x, end.y)]
            }
            // Side by side and looking to the same way: around the second one.
            (true, true) if out == into && is_near(start.y, end.y) => {
                let around = start.y + YuragiCanvas::STUB * 2.0;
                vec![leave, pos2(leave.x, around), pos2(arrive.x, around), arrive]
            }
            (false, false) if out == into && is_near(start.x, end.x) => {
                let around = start.x + YuragiCanvas::STUB * 2.0;
                vec![leave, pos2(around, leave.y), pos2(around, arrive.y), arrive]
            }
            (true, true) if out == into => {
                let far =
                    if out == Side::Right { leave.x.max(arrive.x) } else { leave.x.min(arrive.x) };
                vec![pos2(far, start.y), pos2(far, end.y)]
            }
            (true, true) => {
                vec![leave, pos2(leave.x, middle.y), pos2(arrive.x, middle.y), arrive]
            }
            (false, false) if ahead(out, leave, arrive) && ahead(into, arrive, leave) => {
                vec![pos2(start.x, middle.y), pos2(end.x, middle.y)]
            }
            (false, false) if out == into => {
                let far =
                    if out == Side::Bottom { leave.y.max(arrive.y) } else { leave.y.min(arrive.y) };
                vec![pos2(start.x, far), pos2(end.x, far)]
            }
            (false, false) => {
                vec![leave, pos2(middle.x, leave.y), pos2(middle.x, arrive.y), arrive]
            }
            (true, false) => {
                let corner = pos2(arrive.x, leave.y);
                if ahead(out, leave, corner) && ahead(into, arrive, corner) {
                    vec![corner]
                } else {
                    vec![leave, pos2(leave.x, arrive.y), arrive]
                }
            }
            (false, true) => {
                let corner = pos2(leave.x, arrive.y);
                if ahead(out, leave, corner) && ahead(into, arrive, corner) {
                    vec![corner]
                } else {
                    vec![leave, pos2(arrive.x, leave.y), arrive]
                }
            }
        };
        let mut route = vec![start];
        for point in turns.into_iter().chain([end]) {
            // The points along the same line are not turns.
            if let [.., before, last] = route.as_slice()
                && (*last - *before).normalized().dot((point - *last).normalized()) > 0.5
            {
                route.pop();
            }
            if route.last().is_none_or(|last| last.distance(point) >= 1.0) {
                route.push(point);
            }
        }
        route
    }

    /// The points from the edge of one shape to the edge of the other.
    #[must_use]
    pub fn between(from: Rect, to: Rect) -> Vec<Pos2> {
        Self::shifted_between(from, to, 0.0)
    }

    fn shifted_between(from: Rect, to: Rect, shift: f32) -> Vec<Pos2> {
        let (start_side, end_side) = Self::sides(from, to, true, LineWay::Square);
        let aside = |side: Side, frame: Rect| {
            // Never out of the side.
            let room = (frame.size() / 2.0 - Vec2::splat(YuragiCanvas::SECTION)).max(Vec2::ZERO);
            let shift = Vec2::splat(shift).clamp(-room, room);
            let shift = if side.is_horizontal() { vec2(0.0, shift.y) } else { vec2(shift.x, 0.0) };
            side.middle(frame) + shift
        };
        let (mut start, mut end) = (aside(start_side, from), aside(end_side, to));
        // A turn smaller than a step looks like a mistake.
        let step = (end - start).abs();
        if start_side.is_horizontal() && step.y < YuragiCanvas::SNAP {
            start.y = f32::midpoint(start.y, end.y);
            end.y = start.y;
        } else if !start_side.is_horizontal() && step.x < YuragiCanvas::SNAP {
            start.x = f32::midpoint(start.x, end.x);
            end.x = start.x;
        }
        if start_side == end_side {
            // One shape is over the other: go around on the right.
            let x = start.x.max(end.x) + YuragiCanvas::STUB;
            return vec![start, pos2(x, start.y), pos2(x, end.y), end];
        }
        let middle = start + (end - start) / 2.0;
        let (is_aligned, turns) = if start_side.is_horizontal() {
            (is_near(start.y, end.y), [pos2(middle.x, start.y), pos2(middle.x, end.y)])
        } else {
            (is_near(start.x, end.x), [pos2(start.x, middle.y), pos2(end.x, middle.y)])
        };
        if is_aligned { vec![start, end] } else { vec![start, turns[0], turns[1], end] }
    }

    /// The sides across the widest gap. With room both ways, across the shortest
    /// one, from row to row. The lines of a circuit go aside while they can.
    fn sides(from: Rect, to: Rect, is_free: bool, way: LineWay) -> (Side, Side) {
        let gaps = [
            (to.left() - from.right(), Side::Right, Side::Left),
            (from.left() - to.right(), Side::Left, Side::Right),
            (to.top() - from.bottom(), Side::Bottom, Side::Top),
            (from.top() - to.bottom(), Side::Top, Side::Bottom),
        ];
        let room = YuragiCanvas::STUB * 2.0;
        let is_wide = is_free && gaps.iter().filter(|(gap, ..)| *gap >= room).count() > 1;
        let aside = gaps.iter().take(2).find(|(gap, ..)| !is_free && *gap >= room);
        if let Some((_, start, end)) = aside {
            return (*start, *end);
        }
        let gaps = gaps.into_iter().filter(|(gap, ..)| *gap > 0.0);
        let best = if is_wide && way == LineWay::Curved {
            // Like the branches of a tree of ideas.
            gaps.filter(|(_, out, _)| out.is_horizontal()).max_by(|a, b| a.0.total_cmp(&b.0))
        } else if is_wide {
            gaps.min_by(|a, b| a.0.total_cmp(&b.0))
        } else {
            gaps.max_by(|a, b| a.0.total_cmp(&b.0))
        };
        best.map_or((Side::Right, Side::Right), |(_, start, end)| (start, end))
    }

    /// The point halfway along the way.
    #[must_use]
    pub fn middle(points: &[Pos2]) -> Option<Pos2> {
        let length: f32 = points.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        let mut left = length / 2.0;
        for pair in points.windows(2) {
            let step = pair[0].distance(pair[1]);
            if step >= left && step > 0.0 {
                return Some(pair[0].lerp(pair[1], left / step));
            }
            left -= step;
        }
        points.first().copied()
    }

    /// How far a point is from the way.
    #[must_use]
    pub fn distance(points: &[Pos2], point: Pos2) -> f32 {
        points
            .windows(2)
            .map(|pair| {
                let line = pair[1] - pair[0];
                let along = (point - pair[0]).dot(line) / line.length_sq().max(f32::EPSILON);
                point.distance(pair[0] + line * along.clamp(0.0, 1.0))
            })
            .fold(f32::INFINITY, f32::min)
    }
}

/// A line that goes down from a drawing starts under its name, and not over it.
/// One that leaves by a corner goes beside the name.
fn leave_name(route: &mut Vec<Pos2>, top: f32, frame: Rect) {
    let bottom = frame.bottom();
    let [start, next, ..] = route[..] else { return };
    let is_over = (start.x - frame.center().x).abs() < frame.width() * 0.5 / 2.0;
    if !(is_near(start.y, top) && next.y > start.y && is_over) {
        return;
    }
    while route.len() > 2 && route[1].y > route[0].y && route[1].y < bottom {
        route.remove(0);
    }
    let (at, then) = (route[0], route[1]);
    if at.y < bottom && then.y > bottom {
        route[0] = at.lerp(then, (bottom - at.y) / (then.y - at.y));
    }
}

/// Where the connectors of a shape arrive: at the line of a lifeline, and at
/// the box of a package, that starts under its tab.
fn joined_at(shape: &Shape, frame: Rect) -> Rect {
    match shape.kind {
        ShapeKind::Lifeline => {
            Rect::from_x_y_ranges(frame.center().x..=frame.center().x, frame.y_range())
        }
        ShapeKind::Package => {
            let tab = YuragiCanvas::PACKAGE_TAB[1].min(frame.height() / 2.0);
            frame.with_min_y(frame.top() + tab)
        }
        _ => frame,
    }
}

fn is_near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0
}
