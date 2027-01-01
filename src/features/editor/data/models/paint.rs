use egui::Vec2;
use serde::{Deserialize, Serialize};

/// The colors that a drawing brings, as the parts of an SVG. Without them it
/// has the ones of the palette.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Paint {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<[u8; 4]>,
    /// The fill goes little by little to another color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade: Option<Fade>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<[u8; 4]>,
    #[serde(default)]
    pub width: f32,
    /// The person painted it: what has a color takes the ones of the palette,
    /// and its line stays as thick as it was.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub follows_palette: bool,
}

impl Paint {
    /// Only a fill, with the color of the palette that is seen best.
    pub const INK: Self = Self {
        fill: Some([0, 0, 0, u8::MAX]),
        fade: None,
        line: None,
        width: 0.0,
        follows_palette: true,
    };
}

/// The color at the other side, and the way to it: 0 is to the right, and 90
/// down. Both colors are at the corners of the frame. A round one goes from a
/// place of the frame to all the sides.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Fade {
    pub to: [u8; 4],
    pub degrees: f32,
    /// Where the middle of a round one is, from 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<[f32; 2]>,
}

impl Fade {
    /// Where the first color is and where the last one, in a frame that goes
    /// from 0 to 1.
    #[must_use]
    pub fn ends(&self) -> [Vec2; 2] {
        let way = Vec2::angled(self.degrees.to_radians());
        let reach = way * (way.x.abs() + way.y.abs()) / 2.0;
        [Vec2::splat(0.5) - reach, Vec2::splat(0.5) + reach]
    }

    /// The middle of a round one is inside of its frame.
    pub(super) fn is_right(&self) -> bool {
        let is_inside = |at: &f32| (0.0..=1.0).contains(at);
        self.degrees.is_finite() && self.round.is_none_or(|middle| middle.iter().all(is_inside))
    }

    /// How far the last color of a round one is: at the corner that is farthest.
    #[must_use]
    pub fn reach(middle: [f32; 2]) -> f32 {
        let side = |at: f32| at.abs().max((1.0 - at).abs());
        Vec2::from(middle.map(side)).length()
    }

    /// How much of the last color a place of that frame has.
    #[must_use]
    pub fn part(&self, place: Vec2) -> f32 {
        if let Some(middle) = self.round {
            return ((place - Vec2::from(middle)).length() / Self::reach(middle)).min(1.0);
        }
        let [start, end] = self.ends();
        let way = end - start;
        ((place - start).dot(way) / way.length_sq()).clamp(0.0, 1.0)
    }

    /// The color of a place of that frame.
    #[must_use]
    pub fn at(&self, from: [u8; 4], place: Vec2) -> [u8; 4] {
        let done = self.part(place);
        let mix = |one: usize| egui::lerp(f32::from(from[one])..=f32::from(self.to[one]), done);
        [0, 1, 2, 3].map(|one| mix(one).round() as u8)
    }
}
