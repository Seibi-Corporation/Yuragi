use super::super::super::models::Skin;
use super::brush::{Brush, DARK, GLOW, ON, Rgb, SLATE, light};

const WOOD: Rgb = [168, 126, 74];
const SLIME: Rgb = [104, 176, 88];

pub fn lamp(brush: &mut Brush, is_on: bool) {
    let glass: Rgb = if is_on { [255, 190, 92] } else { [104, 66, 44] };
    brush.raised([0, 0, 16, 16], if is_on { [178, 116, 56] } else { [70, 44, 34] }, 0.15);
    for (x, y) in [(2, 2), (8, 2), (2, 8), (8, 8)] {
        brush.fill([x, y, 6, 6], glass, 0.25);
        let shine = if is_on { [255, 244, 206] } else { light(glass, 1.5) };
        brush.fill([x + 1, y + 1, 3, 2], shine, 0.0);
        if is_on {
            brush.fill([x + 2, y + 2, 3, 3], [255, 226, 160], 0.0);
        }
    }
}

/// The body, and its head when it is inside.
pub fn piston(brush: &mut Brush, is_out: bool, is_sticky: bool) {
    brush.skin([0, 0, 12, 16], Skin::Cobble);
    brush.edges([0, 0, 12, 16], [light(SLATE, 1.15), DARK]);
    brush.fill([9, 1, 2, 14], [120, 124, 134], 0.1);
    if is_out {
        rod(brush, 12, 4);
    } else {
        head(brush, is_sticky);
    }
}

fn head(brush: &mut Brush, is_sticky: bool) {
    brush.skin([12, 0, 4, 16], Skin::Planks);
    brush.edges([12, 0, 4, 16], [light(WOOD, 1.25), light(WOOD, 0.55)]);
    if is_sticky {
        brush.fill([14, 1, 2, 14], SLIME, 0.3);
        brush.fill([13, 4, 1, 3], light(SLIME, 0.85), 0.1);
        brush.fill([13, 10, 1, 2], light(SLIME, 0.85), 0.1);
    }
}

fn rod(brush: &mut Brush, x: usize, wide: usize) {
    brush.fill([x, 6, wide, 4], WOOD, 0.25);
    brush.fill([x, 6, wide, 1], light(WOOD, 1.25), 0.0);
    brush.fill([x, 9, wide, 1], light(WOOD, 0.55), 0.0);
}

pub fn arm(brush: &mut Brush, is_sticky: bool) {
    rod(brush, 0, 12);
    head(brush, is_sticky);
}

pub fn note(brush: &mut Brush, is_on: bool) {
    brush.skin([0, 0, 16, 16], Skin::Planks);
    brush.edges([0, 0, 16, 16], [light(WOOD, 0.75), light(WOOD, 0.4)]);
    brush.fill([2, 2, 12, 12], [74, 46, 32], 0.2);
    let color = if is_on { GLOW } else { [222, 178, 120] };
    brush.fill([7, 3, 1, 8], color, 0.0);
    brush.fill([8, 3, 3, 1], color, 0.0);
    brush.fill([10, 4, 1, 3], color, 0.0);
    brush.fill([4, 10, 4, 3], color, 0.0);
}

pub fn door(brush: &mut Brush, is_open: bool) {
    if is_open {
        // Only its edge is seen.
        brush.skin([0, 0, 3, 16], Skin::Planks);
        brush.edges([0, 0, 3, 16], [light(WOOD, 1.2), light(WOOD, 0.5)]);
        return;
    }
    brush.skin([1, 0, 14, 16], Skin::Planks);
    brush.edges([1, 0, 14, 16], [light(WOOD, 1.2), light(WOOD, 0.5)]);
    for y in [2, 9] {
        for x in [3, 9] {
            brush.fill([x, y, 4, 5], light(WOOD, 0.62), 0.2);
            brush.edges([x, y, 4, 5], [light(WOOD, 0.4), light(WOOD, 0.95)]);
        }
    }
    brush.fill([12, 7, 2, 2], [230, 190, 80], 0.0);
}

pub fn bomb(brush: &mut Brush, is_lit: bool) {
    let red: Rgb = if is_lit { [255, 214, 196] } else { [206, 52, 40] };
    for column in 0..4 {
        brush.raised([column * 4, 0, 4, 16], red, 0.15);
    }
    brush.fill([0, 5, 16, 6], [240, 234, 220], 0.06);
    // A spark with its fuse.
    for step in 0..5 {
        brush.point(4 + step, 9 - step / 2, DARK);
    }
    brush.fill([9, 6, 2, 2], ON, 0.0);
    for (x, y) in [(11, 5), (12, 7), (10, 9), (8, 5)] {
        brush.point(x, y, [240, 150, 40]);
    }
}
