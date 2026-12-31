use egui::{Pos2, Rect, Vec2};

use super::chip_figures::{DOT, STROKE, STROKES};

/// How a digit is made with seven strokes.
pub struct DigitShape;

/// The strokes of 0 to F, one in each bit.
const DIGITS: [u8; 16] = [
    0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F, 0x77, 0x7C, 0x39, 0x5E, 0x79, 0x71,
];

impl DigitShape {
    /// The strokes that make a number from 0 to 15.
    #[must_use]
    pub fn strokes_of(number: u64) -> u64 {
        DIGITS.get(usize::try_from(number).unwrap_or(usize::MAX)).copied().unwrap_or(0).into()
    }

    /// Each stroke in its place, with how thick it is.
    #[must_use]
    pub fn strokes(place: Rect) -> ([[Pos2; 2]; 7], f32) {
        let at = |point: Pos2| Self::at(place, point.to_vec2());
        (STROKES.map(|stroke| stroke.map(at)), place.width() * STROKE)
    }

    #[must_use]
    pub fn dot(place: Rect) -> (Pos2, f32) {
        (Self::at(place, DOT.to_vec2()), place.width() * STROKE / 2.0)
    }

    fn at(place: Rect, point: Vec2) -> Pos2 {
        place.min + point * place.size()
    }
}
