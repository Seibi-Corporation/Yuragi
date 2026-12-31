use super::super::super::models::{Cube, CubeKind, Skin};
use super::super::tricks::chance;
use super::CubeLook;
use super::brush::{Brush, DARK, GLOW, OFF, ON, Rgb, SLATE, between, light};

const ALL: [usize; 4] = [0, 0, 16, 16];

pub fn plain(brush: &mut Brush, kind: CubeKind) {
    match kind {
        CubeKind::Planks => brush.skin(ALL, Skin::Planks),
        CubeKind::Glass => {
            let edge = [196, 224, 236];
            brush.edges(ALL, [edge, light(edge, 0.82)]);
            for step in 0..4 {
                brush.point(3 + step, 6 - step, [236, 248, 252]);
                brush.point(9 + step, 12 - step, [236, 248, 252]);
            }
        }
        CubeKind::Obsidian => {
            let tones: [Rgb; 4] = [[22, 16, 34], [32, 22, 50], [46, 32, 72], [70, 50, 104]];
            for index in 0..256 {
                let (x, y) = (index % 16, index / 16);
                let at = chance(x / 2 * 3 + 5, y / 2 * 5 + 9) * 0.7 + chance(x, y) * 0.3;
                brush.point(x, y, tones[((at * 4.0) as usize).min(3)]);
            }
        }
        _ => {
            brush.skin(ALL, Skin::Stone);
            brush.edges(ALL, [light(SLATE, 1.12), light(SLATE, 0.72)]);
        }
    }
}

/// Lines that go to the sides where it goes on.
pub fn dust(brush: &mut Brush, look: CubeLook) {
    let part = f32::from(look.level) / f32::from(Cube::FULL);
    let color = between(OFF, ON, part);
    let bright = between(light(OFF, 1.3), GLOW, part * 0.8);
    let links = look.sides();
    let mut speck = |x: usize, y: usize, is_edge: bool| {
        let grain = chance(x * 11 + 2, y * 13 + 7);
        if !is_edge || grain > 0.68 {
            brush.point(x, y, if grain > 0.76 { bright } else { color });
        }
    };
    for at in 0..16 {
        let (x, y) = (6 + at % 4, 6 + at / 4);
        if !look.is_straight() {
            speck(x, y, false);
        }
    }
    // The line is whole in its middle, and has some loose grains beside it.
    for at in 0..8 {
        for other in 6..10 {
            let is_edge = !(7..9).contains(&other);
            for (side, (x, y)) in
                [(0, (other, at)), (1, (15 - at, other)), (2, (other, 15 - at)), (3, (at, other))]
            {
                if links & (1 << side) != 0 {
                    speck(x, y, is_edge);
                }
            }
        }
    }
}

fn slab(brush: &mut Brush) {
    brush.skin(ALL, Skin::Stone);
    brush.edges(ALL, [light(SLATE, 1.2), light(SLATE, 0.6)]);
}

/// A small light, seen from above.
fn light_at(brush: &mut Brush, x: usize, y: usize, is_on: bool) {
    let color = if is_on { ON } else { OFF };
    brush.fill([x - 1, y - 1, 4, 4], light(DARK, 1.1), 0.0);
    brush.fill([x, y, 2, 2], if is_on { GLOW } else { color }, 0.0);
    if is_on {
        for (x, y) in [(x - 1, y), (x + 2, y + 1), (x, y - 1), (x + 1, y + 2)] {
            brush.point(x, y, ON);
        }
    }
}

pub fn repeater(brush: &mut Brush, is_on: bool, delay: u8) {
    slab(brush);
    let line = if is_on { ON } else { OFF };
    brush.fill([1, 7, 14, 2], line, 0.2);
    // It says where the energy goes.
    for step in 0..3 {
        brush.fill([15 - step, 7 - step, 1, 2 + step * 2], line, 0.2);
    }
    light_at(brush, 10, 7, is_on);
    // The other one goes away as it takes more time.
    light_at(brush, 9 - usize::from(delay) * 2, 7, is_on);
}

pub fn comparator(brush: &mut Brush, is_on: bool, subtracts: bool) {
    slab(brush);
    let line = if is_on { ON } else { OFF };
    for step in 0..9 {
        brush.point(3 + step, 3 + step / 2, line);
        brush.point(3 + step, 12 - step / 2, line);
    }
    brush.fill([3, 4, 1, 8], line, 0.2);
    light_at(brush, 3, 3, is_on);
    light_at(brush, 3, 11, is_on);
    light_at(brush, 12, 7, subtracts);
}
