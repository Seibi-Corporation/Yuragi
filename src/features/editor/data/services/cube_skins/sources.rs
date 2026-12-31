use super::super::super::models::Skin;
use super::brush::{Brush, DARK, GLOW, OFF, ON, SLATE, light};

pub fn lever(brush: &mut Brush, is_on: bool) {
    brush.skin([3, 12, 10, 4], Skin::Cobble);
    brush.edges([3, 12, 10, 4], [light(SLATE, 1.2), DARK]);
    for step in 0..9 {
        let lean = step * 5 / 9;
        let x = if is_on { 7 + lean } else { 8 - lean };
        let y = 11 - step;
        brush.fill([x - 1, y, 3, 1], [122, 86, 48], 0.35);
    }
    let x = if is_on { 11 } else { 1 };
    let color = if is_on { ON } else { [150, 108, 62] };
    brush.fill([x, 1, 4, 3], color, 0.1);
    if is_on {
        brush.fill([x + 1, 1, 2, 2], GLOW, 0.0);
    }
}

pub fn button(brush: &mut Brush, is_wood: bool, is_on: bool) {
    let skin = if is_wood { Skin::Planks } else { Skin::Stone };
    let color = if is_wood { [168, 126, 74] } else { SLATE };
    if is_on {
        // It is inside.
        brush.skin([4, 6, 8, 5], skin);
        brush.edges([4, 6, 8, 5], [light(color, 0.45), light(color, 0.8)]);
        return;
    }
    brush.fill([3, 11, 10, 1], light(color, 0.4), 0.0);
    brush.skin([3, 4, 10, 7], skin);
    brush.edges([3, 4, 10, 7], [light(color, 1.4), light(color, 0.6)]);
}

pub fn plate(brush: &mut Brush, is_on: bool) {
    let area = [1, 1, 14, 14];
    brush.skin(area, Skin::Stone);
    let edges = [light(SLATE, 1.35), light(SLATE, 0.5)];
    brush.edges(area, if is_on { [edges[1], edges[0]] } else { edges });
    let mark = if is_on { ON } else { light(SLATE, 0.75) };
    brush.edges([4, 4, 8, 8], [mark, mark]);
}

pub fn core(brush: &mut Brush) {
    brush.raised([0, 0, 16, 16], [196, 32, 24], 0.2);
    for (x, y) in [(3, 3), (9, 3), (3, 9), (9, 9)] {
        brush.raised([x, y, 4, 4], ON, 0.1);
        brush.fill([x + 1, y + 1, 2, 2], GLOW, 0.0);
    }
}

/// Its front, at the right, is where its light is.
pub fn torch(brush: &mut Brush, is_on: bool) {
    brush.fill([0, 7, 10, 2], [130, 92, 52], 0.4);
    brush.fill([10, 6, 4, 4], if is_on { ON } else { OFF }, 0.15);
    if is_on {
        brush.fill([11, 7, 2, 2], GLOW, 0.0);
        for (x, y) in [(9, 5), (14, 5), (9, 10), (14, 10)] {
            brush.point(x, y, light(ON, 0.8));
        }
    }
}

/// Two eyes look at the right, and what they say leaves behind.
pub fn observer(brush: &mut Brush, is_on: bool) {
    brush.skin([0, 0, 16, 16], Skin::Cobble);
    brush.edges([0, 0, 16, 16], [light(SLATE, 1.1), DARK]);
    brush.fill([10, 2, 5, 12], light(DARK, 1.15), 0.15);
    for y in [4, 10] {
        brush.fill([12, y, 2, 2], [214, 226, 232], 0.0);
        brush.point(13, y + 1, [20, 24, 32]);
    }
    let line = if is_on { ON } else { OFF };
    brush.fill([0, 6, 3, 4], line, 0.1);
    brush.fill([3, 7, 5, 2], light(line, 0.8), 0.1);
    if is_on {
        brush.fill([0, 7, 2, 2], GLOW, 0.0);
    }
}
