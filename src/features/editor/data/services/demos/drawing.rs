use egui::{Pos2, pos2, vec2};

use super::prop::{Prop, PropKind, during, pointer};
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::YuragiSwatch;

const LEFT: Pos2 = pos2(52.0, 52.0);
const RIGHT: Pos2 = pos2(148.0, 52.0);
const MIDDLE: Pos2 = pos2(100.0, 52.0);

/// The demos of what changes the drawing.
pub(super) fn demo(action: YuragiAction, time: f32) -> Option<Vec<Prop>> {
    let during = |from: f32, to: f32| during(time, from, to);
    let blue = |at| Prop::figure(at, YuragiSwatch::Blue);
    let amber = |at| Prop::figure(at, YuragiSwatch::Amber);
    let green = |at| Prop::figure(at, YuragiSwatch::Green);
    let arrow = |from: Pos2, to: Pos2| Prop::line(PropKind::Arrow, from, to);
    let ends = [LEFT + vec2(24.0, 0.0), RIGHT - vec2(24.0, 0.0)];
    Some(match action {
        YuragiAction::Undo | YuragiAction::Redo => {
            let away = [vec2(0.0, 0.0), vec2(96.0, 0.0)];
            let is_undo = action == YuragiAction::Undo;
            let (from, to) = if is_undo { (away[1], away[0]) } else { (away[0], away[1]) };
            let now = LEFT + from + (to - from) * during(0.3, 0.8);
            vec![blue(LEFT + from).seen(0.3 * (1.0 - during(0.7, 1.0))), blue(now)]
        }
        YuragiAction::Connect => {
            let to = ends[0].lerp(ends[1], during(0.4, 0.85));
            let mut all = vec![blue(LEFT), amber(RIGHT)];
            if time > 0.4 {
                all.push(arrow(ends[0], to));
            }
            all.extend([blue(LEFT).chosen(), amber(RIGHT).chosen()]);
            all
        }
        YuragiAction::Duplicate => {
            let copy = blue(LEFT + vec2(96.0, 0.0) * during(0.3, 0.75));
            vec![blue(LEFT), copy.seen(during(0.25, 0.4)), copy.chosen()]
        }
        YuragiAction::Delete => {
            let gone = during(0.4, 0.75);
            let last = amber(RIGHT).scaled(1.0 - gone * 0.6).seen(1.0 - gone);
            vec![blue(LEFT), last, amber(RIGHT).chosen().seen(1.0 - during(0.35, 0.45))]
        }
        YuragiAction::Front | YuragiAction::SendBack => {
            let (one, two) = (blue(pos2(86.0, 44.0)), amber(pos2(116.0, 60.0)));
            let is_front = action == YuragiAction::Front;
            let is_done = time > 0.5;
            // It opens a little to pass the other one.
            let aside = during(0.25, 0.5) - during(0.5, 0.75);
            let mover = if is_front { one } else { two };
            let still = if is_front { two } else { one };
            let mover = Prop::figure(mover.rect().center() - vec2(0.0, 14.0) * aside, mover.swatch);
            let is_over = is_front == is_done;
            let all = if is_over { [still, mover] } else { [mover, still] };
            [all.to_vec(), vec![mover.chosen()]].concat()
        }
        YuragiAction::Group | YuragiAction::Ungroup => {
            let is_group = action == YuragiAction::Group;
            let near = if is_group { during(0.4, 0.7) } else { 1.0 - during(0.4, 0.7) };
            let (one, two) = (blue(pos2(70.0, 52.0)), green(pos2(130.0, 52.0)));
            let all = Prop::at(PropKind::Chosen, MIDDLE, vec2(124.0, 46.0), YuragiSwatch::Ink);
            let apart = 1.0 - near;
            vec![one, two, one.chosen().seen(apart), two.chosen().seen(apart), all.seen(near)]
        }
        YuragiAction::SelectAll => {
            let places = [pos2(48.0, 32.0), pos2(150.0, 40.0), pos2(96.0, 76.0)];
            let all = [blue(places[0]), amber(places[1]), green(places[2])];
            let seen = during(0.4, 0.6);
            [all.to_vec(), all.map(|one| one.chosen().seen(seen)).to_vec()].concat()
        }
        YuragiAction::Write => {
            let width = 30.0 * during(0.35, 0.8);
            let start = MIDDLE - vec2(15.0, 0.0);
            let word = Prop::line(PropKind::Word, start, start + vec2(width, 0.0));
            vec![blue(MIDDLE), blue(MIDDLE).chosen(), word]
        }
        YuragiAction::Points => {
            let pulled = vec2(18.0, -14.0) * during(0.35, 0.8);
            let corner = pos2(124.0, 36.0);
            let shape = [pos2(76.0, 36.0), corner + pulled, pos2(124.0, 70.0), pos2(76.0, 70.0)];
            let sides = [(0, 1), (1, 2), (2, 3), (3, 0)];
            let side = |(a, b): (usize, usize)| Prop::line(PropKind::Line, shape[a], shape[b]);
            let dot = |at| Prop::at(PropKind::Circle, at, vec2(7.0, 7.0), YuragiSwatch::Vermilion);
            let hand = pointer(time, &[(0.3, [124.0, 36.0]), (0.8, [142.0, 22.0])]);
            [sides.map(side).to_vec(), shape.map(dot).to_vec(), vec![hand]].concat()
        }
        YuragiAction::Arrange => {
            let from = [pos2(40.0, 70.0), pos2(120.0, 26.0), pos2(168.0, 80.0)];
            let to = [pos2(100.0, 22.0), pos2(58.0, 80.0), pos2(142.0, 80.0)];
            let now = [0, 1, 2].map(|index| from[index].lerp(to[index], during(0.25, 0.8)));
            let line = |at: Pos2| arrow(now[0], at);
            vec![line(now[1]), line(now[2]), blue(now[0]), amber(now[1]), green(now[2])]
        }
        YuragiAction::FromText => {
            let line = |index: f32| {
                let start = pos2(16.0, 30.0 + 16.0 * index);
                let seen = during(0.1 + 0.15 * index, 0.25 + 0.15 * index);
                let end = start + vec2((52.0 - 10.0 * index) * seen, 0.0);
                Prop::line(PropKind::Word, start, end)
            };
            let page =
                Prop::at(PropKind::Frame, pos2(44.0, 50.0), vec2(72.0, 76.0), YuragiSwatch::Ink);
            let (one, two) = (pos2(148.0, 26.0), pos2(148.0, 78.0));
            let joint = arrow(one + vec2(0.0, 15.0), two - vec2(0.0, 15.0));
            vec![
                page,
                line(0.0),
                line(1.0),
                line(2.0),
                blue(one).seen(during(0.5, 0.65)),
                joint.seen(during(0.65, 0.75)),
                amber(two).seen(during(0.7, 0.85)),
            ]
        }
        YuragiAction::Formula => {
            // A root, and a cross under it, one stroke after another.
            let strokes = [
                [pos2(52.0, 56.0), pos2(62.0, 52.0)],
                [pos2(62.0, 52.0), pos2(74.0, 78.0)],
                [pos2(74.0, 78.0), pos2(90.0, 24.0)],
                [pos2(90.0, 24.0), pos2(142.0, 24.0)],
                [pos2(104.0, 42.0), pos2(128.0, 74.0)],
                [pos2(128.0, 42.0), pos2(104.0, 74.0)],
            ];
            let each = (0_u8..).zip(strokes).filter_map(|(index, [from, to])| {
                let start = 0.1 + 0.11 * f32::from(index);
                let seen = during(start, start + 0.11);
                (seen > 0.0).then(|| Prop::line(PropKind::Line, from, from.lerp(to, seen)))
            });
            each.collect()
        }
        YuragiAction::MindMap => {
            // The branches come out of the middle, one after another.
            let ends = [pos2(160.0, 24.0), pos2(40.0, 24.0), pos2(160.0, 80.0), pos2(40.0, 80.0)];
            let looks = [blue(MIDDLE), green(MIDDLE), blue(MIDDLE), green(MIDDLE)];
            let mut all = Vec::new();
            for ((index, end), look) in (0_u8..).zip(ends).zip(looks) {
                let start = 0.15 + 0.17 * f32::from(index);
                let out = during(start, start + 0.2);
                let now = MIDDLE.lerp(end, out);
                all.push(Prop::line(PropKind::Line, MIDDLE, now).seen(out));
                all.push(Prop::figure(now, look.swatch).scaled(0.6).seen(out));
            }
            all.push(amber(MIDDLE));
            all
        }
        YuragiAction::Review => {
            // Two that are one over the other come apart.
            let apart = vec2(34.0, 0.0) * during(0.45, 0.8);
            let near = [MIDDLE - vec2(12.0, 0.0) - apart, MIDDLE + vec2(12.0, 0.0) + apart];
            let marks = 1.0 - during(0.5, 0.7);
            let marked = [blue(near[0]), amber(near[1])].map(|one| one.chosen().seen(marks));
            [vec![blue(near[0]), amber(near[1])], marked.to_vec()].concat()
        }
        YuragiAction::AsText => {
            // Two figures become lines of a text.
            let done = during(0.3, 0.75);
            let figures = [blue(LEFT).seen(1.0 - done), amber(RIGHT).seen(1.0 - done)];
            let lines = [34.0, 52.0, 70.0].map(|y| {
                let long = if y > 60.0 { 90.0 } else { 130.0 };
                Prop::line(PropKind::Line, pos2(60.0, y), pos2(long, y)).seen(done)
            });
            [figures.to_vec(), lines.to_vec()].concat()
        }
        YuragiAction::Map => {
            // What is in view goes over a diagram that is very small.
            let all = [pos2(50.0, 30.0), pos2(100.0, 52.0), pos2(150.0, 74.0)];
            let small = [blue(all[0]), amber(all[1]), green(all[2])].map(|one| one.scaled(0.5));
            let seen = blue(all[0].lerp(all[2], during(0.2, 0.8))).chosen();
            [small.to_vec(), vec![seen]].concat()
        }
        YuragiAction::ZoomIn | YuragiAction::ZoomOut | YuragiAction::Fit => {
            let [from, to] = match action {
                YuragiAction::ZoomIn => [0.6, 1.4],
                YuragiAction::ZoomOut => [1.4, 0.6],
                _ => [2.4, 0.9],
            };
            let scale = from + (to - from) * during(0.25, 0.8);
            let place = |at: Pos2| MIDDLE + (at - MIDDLE) * scale;
            let near = arrow(place(ends[0]), place(ends[1]));
            vec![near, blue(place(LEFT)).scaled(scale), amber(place(RIGHT)).scaled(scale)]
        }
        _ => return None,
    })
}
