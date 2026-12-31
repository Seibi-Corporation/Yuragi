use std::collections::BTreeMap;
use std::sync::LazyLock;

use egui::{Pos2, Vec2, pos2, vec2};

use super::super::models::{Chip, ChipKind, Contour, Drawing, Knot, WaveForm};

/// How a part is drawn. Everything goes from 0 to 1 in its body, which is what
/// is left of its frame without the legs and the bubble.
#[derive(Debug, Clone)]
pub struct ChipSymbol {
    pub body: Drawing,
    /// Lines over it, or beside it.
    pub lines: Drawing,
    /// The sign inside a rectangle.
    pub sign: &'static str,
}

/// The kind, if it is a rectangle, and its wave.
type Key = (ChipKind, bool, u8);

static SYMBOLS: LazyLock<BTreeMap<Key, ChipSymbol>> = LazyLock::new(|| {
    let kinds = ChipKind::SOURCES.into_iter().chain(ChipKind::GATES).chain(ChipKind::LINES);
    let mut all = BTreeMap::new();
    for kind in kinds {
        for is_box in [false, true] {
            for wave in WaveForm::ALL {
                let chip = Chip { is_box, wave, ..Chip::new(kind) };
                all.entry(key(&chip)).or_insert_with(|| make(&chip));
            }
        }
    }
    all
});

fn key(chip: &Chip) -> Key {
    let wave = if chip.kind == ChipKind::Wave { chip.wave as u8 } else { 0 };
    (chip.kind, chip.is_box && chip.kind.has_shape(), wave)
}

impl ChipSymbol {
    /// Made once for each kind.
    #[must_use]
    pub fn of(chip: &Chip) -> Option<&'static Self> {
        SYMBOLS.get(&key(chip))
    }

    /// How far the back of a gate goes in at a height, both from 0 to 1.
    #[must_use]
    pub fn hollow(kind: Option<ChipKind>, along: f32) -> f32 {
        let is_hollow = matches!(
            kind,
            Some(ChipKind::Or | ChipKind::Nor | ChipKind::Xor | ChipKind::Xnor | ChipKind::Parity)
        );
        if is_hollow { 3.0 * HOLLOW * along * (1.0 - along) } else { 0.0 }
    }
}

fn make(chip: &Chip) -> ChipSymbol {
    let symbol = |body: Vec<Contour>, lines: Vec<Contour>, sign| ChipSymbol {
        body: Drawing::new(body, None),
        lines: Drawing::new(lines, None),
        sign,
    };
    if chip.is_box && chip.kind.has_shape() {
        return symbol(vec![rectangle()], vec![], sign(chip.kind));
    }
    match chip.kind {
        ChipKind::And | ChipKind::Nand => symbol(vec![and()], vec![], ""),
        ChipKind::Or | ChipKind::Nor => symbol(vec![or(0.0)], vec![], ""),
        ChipKind::Xor | ChipKind::Xnor => symbol(vec![or(BEHIND)], vec![back(0.0)], ""),
        ChipKind::Parity => symbol(vec![or(BEHIND)], vec![back(0.0)], sign(chip.kind)),
        ChipKind::Buffer | ChipKind::Not | ChipKind::TriState => {
            symbol(vec![triangle()], vec![], "")
        }
        ChipKind::Schmitt => symbol(vec![triangle()], hysteresis(), ""),
        ChipKind::Clock => symbol(vec![rectangle()], vec![square_wave()], ""),
        ChipKind::Wave => symbol(vec![rectangle()], vec![wave(chip.wave)], ""),
        ChipKind::Push => symbol(vec![rectangle()], vec![circle()], ""),
        ChipKind::Power => symbol(vec![], power(), ""),
        ChipKind::Ground => symbol(vec![], ground(), ""),
        ChipKind::PullUp => symbol(vec![], resistor(true), ""),
        ChipKind::PullDown => symbol(vec![], resistor(false), ""),
        ChipKind::Tunnel => symbol(vec![flag()], vec![], ""),
        ChipKind::Constant | ChipKind::Probe => symbol(vec![rectangle()], vec![], ""),
    }
}

/// The ones that the rectangles of the norm IEC 60617 have.
const fn sign(kind: ChipKind) -> &'static str {
    match kind {
        ChipKind::And | ChipKind::Nand => "&",
        ChipKind::Or | ChipKind::Nor => "≥1",
        ChipKind::Xor | ChipKind::Xnor => "=1",
        ChipKind::Parity => "2k+1",
        _ => "1",
    }
}

/// How far the second line of a XOR is.
const BEHIND: f32 = 0.16;
/// How deep the back of an OR goes in.
const HOLLOW: f32 = 0.22;
/// The handles that make half an ellipse.
const ROUND: f32 = 0.276_142;

fn closed(points: &[(f32, f32)]) -> Contour {
    let knots = points.iter().map(|(x, y)| Knot::corner(pos2(*x, *y)));
    Contour { knots: knots.collect(), is_closed: true }
}

fn open(points: &[(f32, f32)]) -> Contour {
    Contour { is_closed: false, ..closed(points) }
}

fn rectangle() -> Contour {
    closed(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
}

fn triangle() -> Contour {
    closed(&[(0.0, 0.0), (1.0, 0.5), (0.0, 1.0)])
}

/// A flat back and half a circle: the letter D.
fn and() -> Contour {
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
fn or(left: f32) -> Contour {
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
fn back(left: f32) -> Contour {
    let knots = vec![
        Knot::new(pos2(left, 0.0), Vec2::ZERO, vec2(HOLLOW, 0.3)),
        Knot::new(pos2(left, 1.0), vec2(HOLLOW, -0.3), Vec2::ZERO),
    ];
    Contour { knots, is_closed: false }
}

fn hysteresis() -> Vec<Contour> {
    vec![
        open(&[(0.12, 0.62), (0.38, 0.62), (0.38, 0.38), (0.54, 0.38)]),
        open(&[(0.24, 0.62), (0.24, 0.38), (0.38, 0.38)]),
    ]
}

fn square_wave() -> Contour {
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

fn wave(form: WaveForm) -> Contour {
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

fn circle() -> Contour {
    let (middle, radius): (Pos2, Vec2) = (pos2(0.5, 0.5), vec2(0.283, 0.33));
    let knots = [Vec2::UP, Vec2::RIGHT, Vec2::DOWN, Vec2::LEFT].map(|way| {
        let handle = way.rot90() * radius * ROUND * 2.0;
        Knot::new(middle + way * radius, handle, -handle)
    });
    Contour { knots: knots.to_vec(), is_closed: true }
}

/// A line that goes up to a bar.
fn power() -> Vec<Contour> {
    vec![open(&[(0.5, 1.0), (0.5, 0.2)]), open(&[(0.1, 0.2), (0.9, 0.2)])]
}

/// Three lines, each one shorter.
fn ground() -> Vec<Contour> {
    vec![
        open(&[(0.5, 0.0), (0.5, 0.55)]),
        open(&[(0.1, 0.55), (0.9, 0.55)]),
        open(&[(0.25, 0.72), (0.75, 0.72)]),
        open(&[(0.4, 0.89), (0.6, 0.89)]),
    ]
}

/// A resistor between the line and what it says when nobody speaks.
fn resistor(goes_up: bool) -> Vec<Contour> {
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
fn flag() -> Contour {
    closed(&[(0.0, 0.5), (0.18, 0.1), (1.0, 0.1), (1.0, 0.9), (0.18, 0.9)])
}
