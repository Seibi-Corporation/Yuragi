//! The drops that float on the start screen.

use egui::{Color32, Pos2, Rect, Vec2, vec2};

use super::{YuragiMotion, YuragiPalette as P, YuragiTheme};

/// Two circles of one color that meet and part, like water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YuragiDrop {
    /// The middle of the pair, from 0 to 1 across and down its area.
    pub place: [f32; 2],
    /// Radius of each circle, as a part of the smaller side of the area.
    pub sizes: [f32; 2],
    /// How far each one goes from the middle, in the same measure.
    pub reach: f32,
    /// Where in its turn it starts, in radians, so no two move alike.
    pub start: f32,
    pub color: Color32,
}

impl YuragiDrop {
    /// The two circles of a self. Slow and quick waves together never look like a
    /// machine: that is what a yuragi is.
    #[must_use]
    pub fn circles(self, area: Rect, turn: f32) -> [(Pos2, f32); 2] {
        let side = area.size().min_elem();
        let middle = area.lerp_inside(Vec2::from(self.place));
        let wave = |speed: f32, shift: f32| (turn * speed + self.start + shift).sin();
        let quarter = std::f32::consts::FRAC_PI_2;
        let float = vec2(wave(0.5, 0.0), wave(0.4, 1.0)) * self.reach * side / 2.0;
        // From inside each other to apart.
        let apart = self.reach * side * (1.0 + wave(1.0, 2.0)) * 0.9;
        let angle = turn * 0.3 + self.start + wave(0.6, 0.0);
        let way = Vec2::angled(angle);
        let breath = 1.0 + wave(1.3, quarter) / 20.0;
        let [large, small] = self.sizes.map(|size| size * side);
        [
            (middle + float - way * apart * 0.4, large * breath),
            (middle + float + way * (apart + large * 0.4), small / breath),
        ]
    }
}

pub struct YuragiDrops;

impl YuragiDrops {
    /// The arcs of the bridge, in sizes of the smaller circle: the larger, the
    /// farther they stay joined.
    pub const JOIN: f32 = 1.2;
    /// How far the pointer pushes, and from how far it is felt, as a part of
    /// the smaller side of the area.
    pub const PUSH: f32 = 0.06;
    pub const PUSH_REACH: f32 = 0.35;

    #[must_use]
    pub const fn of(theme: YuragiTheme) -> [YuragiDrop; 6] {
        let ink = match theme {
            YuragiTheme::Light => P::INK_800,
            YuragiTheme::Dark => P::WHITE,
            YuragiTheme::HighContrast => P::BLACK,
        };
        [
            drop([0.58, 0.36], [0.17, 0.10], 0.20, 0.0, P::VERMILION_500),
            drop([0.26, 0.58], [0.09, 0.055], 0.12, 1.7, ink),
            drop([0.80, 0.68], [0.11, 0.07], 0.14, 3.1, P::AMBER_400),
            drop([0.44, 0.84], [0.075, 0.05], 0.10, 4.4, P::BLUE_500),
            drop([0.86, 0.17], [0.06, 0.04], 0.08, 5.2, P::GREEN_500),
            drop([0.26, 0.18], [0.05, 0.035], 0.07, 2.4, P::CRIMSON_500),
        ]
    }

    /// How far everything has turned. It keeps its precision after days open.
    #[must_use]
    pub fn turn(time: f64) -> f32 {
        // The slowest wave ends after 10 turns, so the jump back does not show.
        let whole = 10.0 * std::f64::consts::TAU;
        (time * f64::from(YuragiMotion::DRIFT)).rem_euclid(whole) as f32
    }
}

const fn drop(
    place: [f32; 2],
    sizes: [f32; 2],
    reach: f32,
    start: f32,
    color: Color32,
) -> YuragiDrop {
    YuragiDrop { place, sizes, reach, start, color }
}
