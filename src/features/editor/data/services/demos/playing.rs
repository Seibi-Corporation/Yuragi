use egui::{Pos2, Vec2, pos2, vec2};

use super::prop::{Prop, PropKind, during, pointer};
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::YuragiSwatch;

const MIDDLE: Pos2 = pos2(100.0, 52.0);
const SCREEN: Vec2 = vec2(150.0, 84.0);

/// The demos of what moves, what is kept and what is shown.
pub(super) fn demo(action: YuragiAction, time: f32) -> Option<Vec<Prop>> {
    let during = |from: f32, to: f32| during(time, from, to);
    let ink = YuragiSwatch::Ink;
    let blue = |at| Prop::figure(at, YuragiSwatch::Blue);
    let amber = |at| Prop::figure(at, YuragiSwatch::Amber);
    let screen = |size: Vec2| Prop::at(PropKind::Frame, MIDDLE, size, ink);
    let sheet = |at: Pos2| Prop::at(PropKind::Square, at, vec2(52.0, 68.0), YuragiSwatch::Paper);
    Some(match action {
        YuragiAction::New => {
            let up = vec2(0.0, 60.0) * (1.0 - during(0.2, 0.7));
            vec![sheet(MIDDLE + up).seen(during(0.2, 0.5))]
        }
        YuragiAction::Table => {
            // The rows change, and the figures with them.
            let rows = [24.0, 52.0, 80.0];
            let grown = [0.0, 0.2, 0.4].map(|start| during(start, start + 0.4));
            let looks = [YuragiSwatch::Green, YuragiSwatch::Amber, YuragiSwatch::Crimson];
            let each = rows.into_iter().zip(grown).zip(looks);
            let each = each.flat_map(|((y, grown), swatch)| {
                let cell = Prop::figure(pos2(40.0, y), YuragiSwatch::Paper).scaled(0.5);
                let figure = Prop::figure(pos2(130.0, y), swatch).scaled(0.3 + 0.4 * grown);
                let line = Prop::line(PropKind::Line, pos2(58.0, y), pos2(104.0, y));
                [line.seen(grown), cell, figure]
            });
            each.collect()
        }
        YuragiAction::Versions => {
            // Three sheets, and the one of before comes to the front.
            let sheet = |index: f32, swatch| {
                let start = 0.1 + 0.12 * index;
                let place = pos2(56.0 + 44.0 * index, 50.0);
                Prop::at(PropKind::Square, place, vec2(34.0, 46.0), swatch)
                    .seen(during(start, start + 0.12))
            };
            let chosen =
                Prop::at(PropKind::Chosen, pos2(56.0, 50.0), vec2(42.0, 54.0), YuragiSwatch::Ink);
            vec![
                sheet(0.0, YuragiSwatch::Blue).scaled(1.0 + 0.2 * during(0.65, 0.85)),
                sheet(1.0, YuragiSwatch::Amber),
                sheet(2.0, YuragiSwatch::Green),
                chosen.seen(during(0.55, 0.65)),
            ]
        }
        YuragiAction::Open => {
            let grown = during(0.3, 0.8);
            let page = sheet(MIDDLE).scaled(0.5 + 0.5 * grown);
            let inside = Prop::figure(MIDDLE, YuragiSwatch::Blue).scaled(0.7).seen(grown);
            vec![page, inside]
        }
        YuragiAction::Save | YuragiAction::SaveAs => {
            let down = vec2(0.0, 26.0) * during(0.25, 0.7);
            let tray = [pos2(66.0, 74.0), pos2(66.0, 90.0), pos2(134.0, 90.0), pos2(134.0, 74.0)];
            let side = |a: usize| Prop::line(PropKind::Line, tray[a], tray[a + 1]);
            vec![blue(pos2(100.0, 38.0) + down), side(0), side(1), side(2)]
        }
        // One of many lights up when the glass goes over it.
        YuragiAction::Find => {
            let look = during(0.15, 0.7);
            let found = if look >= 1.0 { YuragiSwatch::Blue } else { YuragiSwatch::Paper };
            let small = |x: f32, y: f32, swatch| {
                Prop::at(PropKind::Rounded, pos2(x, y), vec2(30.0, 20.0), swatch)
            };
            let glass = pos2(40.0, 74.0) + vec2(100.0, -42.0) * look;
            let ring = Prop::at(PropKind::Circle, glass, vec2(40.0, 40.0), YuragiSwatch::Vermilion);
            let paper = YuragiSwatch::Paper;
            vec![
                ring.seen(0.5),
                small(60.0, 32.0, paper),
                small(100.0, 32.0, paper),
                small(140.0, 32.0, found),
                small(100.0, 72.0, paper),
                small(140.0, 72.0, paper),
            ]
        }
        // The menu opens beside the figure.
        YuragiAction::Menu => {
            let open = during(0.3, 0.6);
            let side = pos2(74.0, 52.0);
            let size = vec2(60.0, 60.0 * open.max(0.01));
            let sheet = pos2(138.0, 22.0 + size.y / 2.0);
            let sheet = Prop::at(PropKind::Rounded, sheet, size, YuragiSwatch::Paper).seen(open);
            let row = |y: f32, swatch| {
                let place = pos2(138.0, 22.0 + y * open);
                Prop::at(PropKind::Rounded, place, vec2(46.0, 10.0), swatch).seen(open)
            };
            let blue = YuragiSwatch::Blue;
            let figure = Prop::figure(side, YuragiSwatch::Vermilion).scaled(0.8);
            vec![figure, sheet, row(14.0, blue), row(30.0, blue), row(46.0, blue)]
        }
        // The light of a camera looks at what happens.
        YuragiAction::Record => {
            let along = vec2(40.0, 0.0) * during(0.15, 0.8);
            let frame = [pos2(44.0, 20.0), pos2(156.0, 20.0), pos2(156.0, 84.0), pos2(44.0, 84.0)];
            let side = |a: usize| Prop::line(PropKind::Line, frame[a], frame[(a + 1) % 4]);
            let light = vec2(8.0, 8.0) * (1.0 + 0.4 * (during(0.3, 0.5) - during(0.5, 0.7)));
            let light =
                Prop::at(PropKind::Circle, pos2(146.0, 30.0), light, YuragiSwatch::Vermilion);
            vec![side(0), side(1), side(2), side(3), blue(pos2(80.0, 54.0) + along), light]
        }
        // The same way, but out of its tray.
        YuragiAction::Export => {
            let up = vec2(0.0, -26.0) * during(0.25, 0.7);
            let tray = [pos2(66.0, 66.0), pos2(66.0, 90.0), pos2(134.0, 90.0), pos2(134.0, 66.0)];
            let side = |a: usize| Prop::line(PropKind::Line, tray[a], tray[a + 1]);
            vec![side(0), side(1), side(2), blue(pos2(100.0, 62.0) + up)]
        }
        YuragiAction::Test => {
            let is_on = time > 0.55;
            let button = Prop::figure(pos2(52.0, 52.0), YuragiSwatch::Vermilion);
            let press = during(0.4, 0.5) - during(0.5, 0.65);
            let lamp = if is_on { YuragiSwatch::Amber } else { YuragiSwatch::Paper };
            let lamp = Prop::at(PropKind::Circle, pos2(148.0, 52.0), vec2(38.0, 38.0), lamp);
            let line = Prop::line(PropKind::Arrow, pos2(76.0, 52.0), pos2(128.0, 52.0));
            let hand = pointer(time, &[(0.4, [54.0, 54.0]), (0.9, [70.0, 78.0])]);
            vec![line, button.scaled(1.0 - 0.12 * press), lamp, hand]
        }
        YuragiAction::FullScreen => {
            let size = vec2(90.0, 52.0) + vec2(106.0, 48.0) * during(0.3, 0.8);
            let around = size / vec2(90.0, 52.0);
            vec![screen(size), blue(MIDDLE).scaled(around.min_elem())]
        }
        YuragiAction::Film | YuragiAction::Studio => {
            let at = 24.0 + 152.0 * during(0.1, 0.9);
            let row = |y: f32, from: f32, to: f32, swatch| Prop {
                swatch,
                ..Prop::line(PropKind::Rounded, pos2(from, y), pos2(to, y + 12.0))
            };
            let knob = Prop::line(PropKind::Line, pos2(at, 52.0), pos2(at, 100.0));
            let moved = blue(pos2(40.0 + 120.0 * during(0.2, 0.6), 24.0));
            let turned = [row(58.0, 40.0, 118.0, YuragiSwatch::Blue)];
            let more = row(80.0, 96.0, 168.0, YuragiSwatch::Amber);
            let circle = Prop::at(
                PropKind::Circle,
                pos2(100.0, 24.0),
                vec2(22.0, 22.0),
                YuragiSwatch::Amber,
            );
            let grown = circle.scaled(0.3 + 0.7 * during(0.5, 0.9)).seen(during(0.5, 0.7));
            [vec![grown, moved], turned.to_vec(), vec![more, knob]].concat()
        }
        YuragiAction::Animations => {
            // Down, and it jumps before it rests.
            let jump = (during(0.4, 0.55) - during(0.55, 0.7)) * 0.35;
            let last = (during(0.7, 0.78) - during(0.78, 0.86)) * 0.12;
            let high = during(0.1, 0.4) - jump - last;
            let floor = Prop::line(PropKind::Line, pos2(40.0, 92.0), pos2(160.0, 92.0));
            vec![floor, blue(pos2(100.0, 14.0 + 62.0 * high))]
        }
        YuragiAction::Present => {
            let play =
                Prop::at(PropKind::Triangle, MIDDLE, vec2(24.0, 28.0), YuragiSwatch::Vermilion);
            let figure =
                blue(MIDDLE).scaled(0.6 + 0.8 * during(0.45, 0.9)).seen(during(0.45, 0.65));
            vec![screen(SCREEN), play.seen(1.0 - during(0.3, 0.45)), figure]
        }
        YuragiAction::Video => {
            let down = vec2(0.0, 40.0) * during(0.4, 0.8);
            let film = Prop::at(PropKind::Frame, pos2(100.0, 34.0) + down, vec2(64.0, 40.0), ink);
            let center = film.rect().center();
            let play =
                Prop::at(PropKind::Triangle, center, vec2(16.0, 18.0), YuragiSwatch::Vermilion);
            let tray = [pos2(56.0, 78.0), pos2(56.0, 100.0), pos2(144.0, 100.0), pos2(144.0, 78.0)];
            let side = |a: usize| Prop::line(PropKind::Line, tray[a], tray[a + 1]);
            vec![film, play, side(0), side(1), side(2)]
        }
        YuragiAction::Blocks => {
            let down = vec2(-40.0, 0.0) * (1.0 - during(0.3, 0.7));
            let block = |at: Pos2, wide: f32, swatch| {
                Prop::at(PropKind::Rounded, at, vec2(wide, 22.0), swatch)
            };
            let second = pos2(100.0, 52.0) + down * vec2(1.0, 0.0) + vec2(0.0, -down.x * 0.4);
            vec![
                block(pos2(100.0, 28.0), 92.0, YuragiSwatch::Amber),
                block(second, 92.0, YuragiSwatch::Blue),
                block(pos2(100.0, 76.0) - down * vec2(0.0, 1.0), 92.0, YuragiSwatch::Green)
                    .seen(during(0.7, 0.85)),
            ]
        }
        YuragiAction::Library => {
            let card = |x: f32, swatch| {
                Prop::at(PropKind::Rounded, pos2(x, 28.0), vec2(40.0, 30.0), swatch)
            };
            let taken = pos2(100.0, 28.0).lerp(pos2(100.0, 80.0), during(0.4, 0.8));
            let taken = amber(taken).scaled(0.84 + 0.16 * during(0.4, 0.8));
            let hand = pointer(time, &[(0.35, [104.0, 32.0]), (0.8, [104.0, 84.0])]);
            vec![
                card(48.0, YuragiSwatch::Blue),
                card(100.0, YuragiSwatch::Amber),
                card(152.0, YuragiSwatch::Green),
                taken,
                hand,
            ]
        }
        _ => return None,
    })
}
