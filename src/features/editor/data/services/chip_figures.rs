//! The lines of each part, as the books draw them. Everything goes from 0 to 1.

use egui::{Pos2, Vec2, pos2, vec2};

use super::super::models::{ChipKind, Contour, Knot, WaveForm};

/// How far the second line of a XOR is.
pub(super) const BEHIND: f32 = 0.16;
/// How deep the back of an OR goes in.
const HOLLOW: f32 = 0.22;
/// The handles that make half an ellipse.
const ROUND: f32 = 0.276_142;

/// How far the back of an OR goes in at a height.
pub(super) fn hollow(along: f32) -> f32 {
    3.0 * HOLLOW * along * (1.0 - along)
}

/// How much the side of a triangle goes in.
pub(super) const TRIANGLE_SLOPE: f32 = 0.5;
/// How much the short side of a chooser and of an ALU goes in.
pub(super) const CHOOSER_SLOPE: f32 = 0.2;
pub(super) const ALU_SLOPE: f32 = 0.25;

pub(super) fn closed(points: &[(f32, f32)]) -> Contour {
    let knots = points.iter().map(|(x, y)| Knot::corner(pos2(*x, *y)));
    Contour { knots: knots.collect(), is_closed: true }
}

pub(super) fn open(points: &[(f32, f32)]) -> Contour {
    Contour { is_closed: false, ..closed(points) }
}

pub(super) fn rectangle() -> Contour {
    closed(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
}

pub(super) fn triangle() -> Contour {
    closed(&[(0.0, 0.0), (1.0, 0.5), (0.0, 1.0)])
}

/// A flat back and half a circle: the letter D.
pub(super) fn and() -> Contour {
    let knots = vec![
        Knot::corner(pos2(0.0, 0.0)),
        Knot::new(pos2(0.5, 0.0), Vec2::ZERO, vec2(ROUND, 0.0)),
        Knot::new(pos2(1.0, 0.5), vec2(0.0, -ROUND), vec2(0.0, ROUND)),
        Knot::new(pos2(0.5, 1.0), vec2(ROUND, 0.0), Vec2::ZERO),
        Knot::corner(pos2(0.0, 1.0)),
    ];
    Contour { knots, is_closed: true }
}

/// A hollow back and two curves that meet in a tip.
pub(super) fn or(left: f32) -> Contour {
    let wide = 1.0 - left;
    let (reach, tip) = (vec2(wide * 0.38, 0.0), vec2(wide * -0.14, -0.24));
    let shoulder = left + wide * 0.26;
    let hollow = vec2(HOLLOW, 0.3);
    let knots = vec![
        Knot::new(pos2(left, 0.0), hollow, Vec2::ZERO),
        Knot::new(pos2(shoulder, 0.0), Vec2::ZERO, reach),
        Knot::new(pos2(1.0, 0.5), tip, vec2(tip.x, -tip.y)),
        Knot::new(pos2(shoulder, 1.0), reach, Vec2::ZERO),
        Knot::new(pos2(left, 1.0), Vec2::ZERO, vec2(hollow.x, -hollow.y)),
    ];
    Contour { knots, is_closed: true }
}

/// The back of an OR by itself.
pub(super) fn back(left: f32) -> Contour {
    let knots = vec![
        Knot::new(pos2(left, 0.0), Vec2::ZERO, vec2(HOLLOW, 0.3)),
        Knot::new(pos2(left, 1.0), vec2(HOLLOW, -0.3), Vec2::ZERO),
    ];
    Contour { knots, is_closed: false }
}

pub(super) fn hysteresis() -> Vec<Contour> {
    vec![
        open(&[(0.12, 0.62), (0.38, 0.62), (0.38, 0.38), (0.54, 0.38)]),
        open(&[(0.24, 0.62), (0.24, 0.38), (0.38, 0.38)]),
    ]
}

pub(super) fn square_wave() -> Contour {
    open(&[
        (0.15, 0.72),
        (0.32, 0.72),
        (0.32, 0.28),
        (0.5, 0.28),
        (0.5, 0.72),
        (0.68, 0.72),
        (0.68, 0.28),
        (0.85, 0.28),
    ])
}

pub(super) fn wave(form: WaveForm) -> Contour {
    match form {
        WaveForm::Square => square_wave(),
        WaveForm::Triangle => {
            open(&[(0.15, 0.75), (0.325, 0.25), (0.5, 0.75), (0.675, 0.25), (0.85, 0.75)])
        }
        WaveForm::Saw => {
            open(&[(0.15, 0.75), (0.5, 0.25), (0.5, 0.75), (0.85, 0.25), (0.85, 0.75)])
        }
        WaveForm::Sine => {
            let knot = |x: f32, y: f32| Knot::new(pos2(x, y), vec2(-0.1, 0.0), vec2(0.1, 0.0));
            let mut knots = vec![knot(0.15, 0.5)];
            knots[0].after = [0.06, -0.24];
            knots.push(knot(0.325, 0.25));
            knots.push(knot(0.675, 0.75));
            let mut last = knot(0.85, 0.5);
            last.before = [-0.06, 0.24];
            knots.push(last);
            Contour { knots, is_closed: false }
        }
    }
}

pub(super) fn circle() -> Contour {
    let (middle, radius): (Pos2, Vec2) = (pos2(0.5, 0.5), vec2(0.283, 0.33));
    let knots = [Vec2::UP, Vec2::RIGHT, Vec2::DOWN, Vec2::LEFT].map(|way| {
        let handle = way.rot90() * radius * ROUND * 2.0;
        Knot::new(middle + way * radius, handle, -handle)
    });
    Contour { knots: knots.to_vec(), is_closed: true }
}

/// A line that goes up to a bar.
pub(super) fn power() -> Vec<Contour> {
    vec![open(&[(0.5, 1.0), (0.5, 0.2)]), open(&[(0.1, 0.2), (0.9, 0.2)])]
}

/// Three lines, each one shorter.
pub(super) fn ground() -> Vec<Contour> {
    vec![
        open(&[(0.5, 0.0), (0.5, 0.55)]),
        open(&[(0.1, 0.55), (0.9, 0.55)]),
        open(&[(0.25, 0.72), (0.75, 0.72)]),
        open(&[(0.4, 0.89), (0.6, 0.89)]),
    ]
}

/// A resistor between the line and what it says when nobody speaks.
pub(super) fn resistor(goes_up: bool) -> Vec<Contour> {
    let zigzag = [
        (0.5, 1.0),
        (0.5, 0.84),
        (0.2, 0.76),
        (0.8, 0.64),
        (0.2, 0.52),
        (0.8, 0.4),
        (0.5, 0.32),
        (0.5, 0.12),
    ];
    let bar = [(0.15, 0.12), (0.85, 0.12)];
    let place = |(x, y): (f32, f32)| (x, if goes_up { y } else { 1.0 - y });
    vec![open(&zigzag.map(place)), open(&bar.map(place))]
}

/// A label that points to its line.
pub(super) fn flag(is_reversed: bool) -> Contour {
    let place = |(x, y): (f32, f32)| (if is_reversed { 1.0 - x } else { x }, y);
    closed(&[(0.0, 0.5), (0.18, 0.0), (1.0, 0.0), (1.0, 1.0), (0.18, 1.0)].map(place))
}

/// The long side where there are more lines.
pub(super) fn chooser(is_long_left: bool) -> Contour {
    let (left, right) = if is_long_left { (0.0, CHOOSER_SLOPE) } else { (CHOOSER_SLOPE, 0.0) };
    closed(&[(0.0, left), (1.0, right), (1.0, 1.0 - right), (0.0, 1.0 - left)])
}

/// Two arms that become one body.
pub(super) fn alu() -> Contour {
    closed(&[
        (0.0, 0.0),
        (1.0, ALU_SLOPE),
        (1.0, 1.0 - ALU_SLOPE),
        (0.0, 1.0),
        (0.0, 0.6),
        (0.14, 0.5),
        (0.0, 0.4),
    ])
}

/// The bar where the parts of a bus meet.
pub(super) fn bar(is_left: bool) -> Contour {
    let x = if is_left { 0.0 } else { 0.92 };
    closed(&[(x, 0.0), (x + 0.08, 0.0), (x + 0.08, 1.0), (x, 1.0)])
}

/// One triangle that goes and another one that comes.
pub(super) fn both_ways() -> Vec<Contour> {
    vec![
        closed(&[(0.34, 0.1), (0.66, 0.24), (0.34, 0.38)]),
        closed(&[(0.66, 0.44), (0.34, 0.58), (0.66, 0.72)]),
    ]
}

/// What is written in a rectangle, as the norm IEC 60617 does.
pub(super) const fn sign(kind: ChipKind) -> &'static str {
    match kind {
        ChipKind::And | ChipKind::Nand => "&",
        ChipKind::Or | ChipKind::Nor => "≥1",
        ChipKind::Xor | ChipKind::Xnor => "=1",
        ChipKind::Parity => "2k+1",
        ChipKind::Mux => "mux",
        ChipKind::Demux => "dmx",
        ChipKind::Decoder => "dec",
        ChipKind::Encoder => "enc",
        ChipKind::HalfAdder => "½ +",
        ChipKind::FullAdder | ChipKind::Adder => "+",
        ChipKind::Subtractor => "−",
        ChipKind::Multiplier => "×",
        ChipKind::Divider => "÷",
        ChipKind::Comparator => "a : b",
        ChipKind::Shifter => "shift",
        ChipKind::Negator => "−a",
        ChipKind::Extender => "ext",
        ChipKind::Alu => "alu",
        ChipKind::Register => "reg",
        ChipKind::ShiftRegister => "srg",
        ChipKind::Counter => "ctr",
        ChipKind::Bank => "regs",
        ChipKind::Ram => "ram",
        ChipKind::Rom => "rom",
        ChipKind::Fifo => "fifo",
        ChipKind::Stack => "stack",
        ChipKind::Cpu => "cpu",
        ChipKind::Relay => "relay",
        _ => "1",
    }
}

/// The seven strokes of a digit, from the top and as a clock goes, and the one
/// of the middle.
pub(super) const STROKES: [[Pos2; 2]; 7] = [
    [pos2(0.22, 0.1), pos2(0.78, 0.1)],
    [pos2(0.82, 0.14), pos2(0.82, 0.46)],
    [pos2(0.82, 0.54), pos2(0.82, 0.86)],
    [pos2(0.22, 0.9), pos2(0.78, 0.9)],
    [pos2(0.18, 0.54), pos2(0.18, 0.86)],
    [pos2(0.18, 0.14), pos2(0.18, 0.46)],
    [pos2(0.22, 0.5), pos2(0.78, 0.5)],
];
/// How thick they are, from the width of the digit.
pub(super) const STROKE: f32 = 0.12;
pub(super) const DOT: Pos2 = pos2(0.96, 0.92);
