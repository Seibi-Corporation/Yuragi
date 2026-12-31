use egui::{Color32, ColorImage};

use super::super::models::Skin;
use super::tricks::chance;

/// Draws the textures of the app, point by point. The left goes on with the
/// right, and the top with the bottom.
pub struct SkinMaker;

type Rgb = [u8; 3];

const SIDE: usize = 16;

impl SkinMaker {
    pub const SIDE: usize = SIDE;

    /// The ones that are tinted are white, and the color comes later.
    #[must_use]
    pub fn pixels(skin: Skin) -> ColorImage {
        let points = (0..SIDE * SIDE).map(|index| {
            let (x, y) = (index % SIDE, index / SIDE);
            if skin.is_tinted() {
                return Color32::from_white_alpha(if is_marked(skin, x, y) { 255 } else { 0 });
            }
            let [r, g, b] = color(skin, x, y);
            Color32::from_rgb(r, g, b)
        });
        ColorImage::new([SIDE, SIDE], points.collect())
    }
}

fn is_marked(skin: Skin, x: usize, y: usize) -> bool {
    match skin {
        Skin::Checker => (x / 8 + y / 8).is_multiple_of(2),
        Skin::Stripes => x % 8 < 4,
        Skin::Dots => {
            let far = |at: usize| (at % 8) as f32 - 3.5;
            far(x).hypot(far(y)) < 2.3
        }
        Skin::Hatch => (x + y) % 8 < 2,
        _ => {
            y.is_multiple_of(8)
                || (x + if (y / 8).is_multiple_of(2) { 0 } else { 8 }).is_multiple_of(16)
        }
    }
}

/// A color between the first and the last of a list.
fn tone(colors: &[Rgb], at: f32) -> Rgb {
    let place = (at.clamp(0.0, 0.999) * colors.len() as f32) as usize;
    colors[place.min(colors.len() - 1)]
}

fn darker(color: Rgb, by: f32) -> Rgb {
    color.map(|part| (f32::from(part) * by).min(255.0) as u8)
}

/// How far a point is from the nearest two seeds, that also go around.
fn seeds(x: usize, y: usize, count: usize, salt: usize) -> (usize, f32, f32) {
    let mut near = (0, f32::MAX, f32::MAX);
    for seed in 0..count {
        let place = |axis: usize| chance(seed * 7 + axis, salt) * SIDE as f32;
        let away = |at: usize, seed: f32| {
            let far = (at as f32 + 0.5 - seed).abs();
            far.min(SIDE as f32 - far)
        };
        let far = away(x, place(0)).hypot(away(y, place(1)) * 1.2);
        if far < near.1 {
            near = (seed, far, near.1);
        } else if far < near.2 {
            near.2 = far;
        }
    }
    near
}

fn color(skin: Skin, x: usize, y: usize) -> Rgb {
    let grain = chance(x * 3 + 1, y * 5 + 2);
    let wave =
        |turns: f32, at: usize| (at as f32 / SIDE as f32 * std::f32::consts::TAU * turns).sin();
    match skin {
        Skin::Wood => {
            // Along the stick, with a knot now and then.
            let line = chance(x, 40) * 0.7 + chance(x, y / 5 + 60) * 0.3;
            let edge = if x.is_multiple_of(8) { 0.8 } else { 1.0 };
            darker(tone(&[[92, 66, 38], [112, 81, 47], [130, 96, 56], [146, 110, 66]], line), edge)
        }
        Skin::Planks => {
            let board = y / 4;
            let joint = (board * 5 + 3) % SIDE;
            if y % 4 == 3 || x == joint {
                return [104, 76, 42];
            }
            let line = chance(x / 3 + board * 9, y) * 0.6 + chance(board, 3) * 0.4;
            tone(&[[158, 122, 72], [172, 135, 82], [184, 148, 92], [196, 160, 104]], line)
        }
        Skin::Stone => {
            let patch = chance(x / 3, y / 2 + 9) * 0.6 + grain * 0.4;
            tone(&[[108, 108, 112], [120, 120, 124], [130, 130, 134], [142, 142, 146]], patch)
        }
        Skin::Cobble => {
            let (seed, near, next) = seeds(x, y, 9, 21);
            if next - near < 1.1 {
                return [74, 74, 78];
            }
            let light = chance(seed, 5) * 0.7 + (1.0 - near / 5.0) * 0.3;
            tone(&[[112, 112, 116], [128, 128, 132], [146, 146, 150], [164, 164, 168]], light)
        }
        Skin::Brick => {
            let row = y / 4;
            if y % 4 == 3 || (x + row * 4) % 8 == 7 {
                return [188, 178, 166];
            }
            let one = chance((x + row * 4) / 8 + row * 5, 8) * 0.7 + grain * 0.3;
            tone(&[[138, 60, 46], [152, 70, 52], [166, 80, 60], [178, 92, 70]], one)
        }
        Skin::Metal | Skin::Gold => {
            let (edge, dark, base, light) = if skin == Skin::Metal {
                ([140, 146, 154], [172, 178, 186], [198, 203, 210], [226, 230, 235])
            } else {
                ([176, 124, 26], [214, 160, 40], [238, 190, 66], [252, 222, 126])
            };
            if x == 0 || y == 0 || x == SIDE - 1 || y == SIDE - 1 {
                return edge;
            }
            let shine = (x + y) % 11;
            if shine < 2 {
                light
            } else if shine == 7 || grain > 0.93 {
                dark
            } else {
                base
            }
        }
        Skin::Grass => {
            let blade = chance(x, y / 2 + 30) * 0.6 + grain * 0.4;
            tone(&[[72, 118, 48], [86, 136, 56], [100, 152, 64], [118, 170, 78]], blade)
        }
        Skin::Dirt => {
            if grain > 0.94 {
                return [146, 132, 116];
            }
            let clod = chance(x / 2, y / 2 + 50) * 0.55 + grain * 0.45;
            tone(&[[94, 66, 44], [108, 78, 54], [122, 90, 62], [136, 102, 72]], clod)
        }
        Skin::Sand => {
            let dune = (wave(1.0, x) + wave(2.0, y)) * 0.12 + 0.3 + grain * 0.4;
            tone(&[[208, 188, 138], [218, 200, 150], [226, 210, 162], [236, 222, 178]], dune)
        }
        Skin::Leaves => {
            let (seed, near, next) = seeds(x, y, 14, 77);
            if next - near < 0.6 {
                return [38, 74, 34];
            }
            tone(&[[54, 102, 44], [66, 120, 52], [82, 140, 62]], chance(seed, 6))
        }
        Skin::Water => {
            let light =
                (wave(1.0, x + (wave(1.0, y) * 2.0 + 4.0) as usize) + wave(2.0, y)) / 4.0 + 0.5;
            tone(&[[38, 88, 168], [48, 104, 188], [62, 122, 206], [104, 164, 230]], light)
        }
        Skin::Lava => {
            let (_, near, next) = seeds(x, y, 7, 13);
            let heat = ((next - near) / 4.0).clamp(0.0, 1.0);
            tone(
                &[[255, 226, 110], [252, 176, 48], [232, 108, 26], [186, 58, 20], [120, 34, 20]],
                heat,
            )
        }
        Skin::Ice => {
            let crack = (x * 2 + y) % SIDE == 5 && !y.is_multiple_of(5);
            if crack {
                return [236, 248, 255];
            }
            tone(
                &[[158, 200, 236], [170, 210, 242], [184, 220, 248]],
                chance(x / 4, y / 3) * 0.7 + grain * 0.3,
            )
        }
        Skin::Fabric | Skin::Carbon => {
            let is_over = (x / 2 + y / 2).is_multiple_of(2);
            let fine = if is_over { x % 2 } else { y % 2 } as f32 * 0.25;
            let light = if is_over { 0.55 } else { 0.1 } + fine + grain * 0.12;
            if skin == Skin::Carbon {
                tone(&[[26, 27, 30], [36, 38, 42], [50, 52, 58], [68, 71, 78]], light)
            } else {
                tone(&[[172, 158, 140], [188, 175, 157], [202, 190, 172], [216, 205, 188]], light)
            }
        }
        Skin::Circuit => {
            let path = (x == 4 && y != 9)
                || (y == 4 && x > 4)
                || (y == 12 && x < 11)
                || (x == 11 && y > 3);
            let pad = [(4, 9), (11, 4), (11, 12), (0, 12)].contains(&(x, y));
            match (pad, path) {
                (true, _) => [236, 196, 92],
                (false, true) => [104, 186, 120],
                _ => tone(&[[20, 78, 50], [24, 86, 56]], grain),
            }
        }
        _ => tone(&[[232, 226, 212], [238, 232, 219], [243, 238, 226], [247, 243, 233]], grain),
    }
}
