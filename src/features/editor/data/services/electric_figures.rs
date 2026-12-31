//! The electric parts, as the books draw them. Everything goes from 0 to 1.

use egui::{Vec2, pos2, vec2};

use super::super::models::{ChipKind, Contour, Knot};
use super::chip_figures::{closed, open};

/// The body, and the lines that go over it.
pub(super) fn electric(kind: ChipKind) -> (Vec<Contour>, Vec<Contour>) {
    match kind {
        ChipKind::Nmos => (vec![], transistor(false)),
        ChipKind::Pmos => (vec![round(0.12, 0.5, vec2(0.08, 0.06))], transistor(true)),
        ChipKind::Transmission => (
            vec![closed(&[(0.0, 0.0), (1.0, 1.0), (1.0, 0.0), (0.0, 1.0)])],
            vec![
                open(&[(0.0, 0.0), (1.0, 0.5), (0.0, 1.0)]),
                open(&[(1.0, 0.0), (0.0, 0.5), (1.0, 1.0)]),
            ],
        ),
        ChipKind::Diode => (
            vec![closed(&[(0.32, 0.08), (0.66, 0.5), (0.32, 0.92)])],
            vec![lead(0.0, 0.32), lead(0.66, 1.0), open(&[(0.66, 0.08), (0.66, 0.92)])],
        ),
        ChipKind::Resistor => {
            let zigzag = [
                (0.0, 0.5),
                (0.18, 0.5),
                (0.24, 0.15),
                (0.35, 0.85),
                (0.45, 0.15),
                (0.55, 0.85),
                (0.65, 0.15),
                (0.76, 0.85),
                (0.82, 0.5),
                (1.0, 0.5),
            ];
            (vec![], vec![open(&zigzag)])
        }
        ChipKind::Capacitor => (
            vec![],
            vec![
                lead(0.0, 0.44),
                lead(0.56, 1.0),
                open(&[(0.44, 0.0), (0.44, 1.0)]),
                open(&[(0.56, 0.0), (0.56, 1.0)]),
            ],
        ),
        ChipKind::Inductor => (vec![], vec![lead(0.0, 0.14), bumps(), lead(0.86, 1.0)]),
        // The long one is the one that is on.
        ChipKind::Battery => (
            vec![],
            vec![
                lead(0.0, 0.44),
                lead(0.56, 1.0),
                open(&[(0.44, 0.25), (0.44, 0.75)]),
                open(&[(0.56, 0.0), (0.56, 1.0)]),
                open(&[(0.7, 0.12), (0.8, 0.12)]),
                open(&[(0.75, 0.0), (0.75, 0.24)]),
            ],
        ),
        _ => (vec![], vec![]),
    }
}

fn lead(from: f32, to: f32) -> Contour {
    open(&[(from, 0.5), (to, 0.5)])
}

/// The plate of the gate, the one where the signal goes through, and an arrow
/// at the end where it comes from.
fn transistor(turns: bool) -> Vec<Contour> {
    const PIN: f32 = 2.0 / 3.0;
    let y = |y: f32| if turns { 1.0 - y } else { y };
    let mut lines = vec![
        open(&[(0.22, 0.25), (0.22, 0.75)]),
        open(&[(0.36, 0.15), (0.36, 0.85)]),
        open(&[(0.36, y(0.28)), (PIN, y(0.28)), (PIN, y(0.0))]),
        open(&[(0.36, y(0.72)), (PIN, y(0.72)), (PIN, y(1.0))]),
    ];
    let arrow = if turns {
        [(0.56, 0.21), (0.46, 0.28), (0.56, 0.35)]
    } else {
        [(0.46, 0.65), (0.56, 0.72), (0.46, 0.79)]
    };
    lines.push(open(&arrow));
    if !turns {
        lines.push(lead(0.0, 0.22));
    }
    lines
}

/// Four loops in a row.
fn bumps() -> Contour {
    const WIDE: f32 = 0.18;
    let up = vec2(0.0, -0.55);
    let knots = (0..=4_u8).map(|index| {
        let place = pos2(0.14 + WIDE * f32::from(index), 0.5);
        let before = if index == 0 { Vec2::ZERO } else { up };
        let after = if index == 4 { Vec2::ZERO } else { up };
        Knot::new(place, before, after)
    });
    Contour { knots: knots.collect(), is_closed: false }
}

/// The small circle that turns the signal around.
fn round(x: f32, y: f32, radius: Vec2) -> Contour {
    /// The handles that make a quarter of a circle.
    const ROUND: f32 = 0.552;
    let knots = [Vec2::UP, Vec2::RIGHT, Vec2::DOWN, Vec2::LEFT].map(|way| {
        let handle = way.rot90() * radius * ROUND;
        Knot::new(pos2(x, y) + way * radius, handle, -handle)
    });
    Contour { knots: knots.to_vec(), is_closed: true }
}
