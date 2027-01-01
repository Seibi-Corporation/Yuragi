//! The flags of the languages, as simple drawings in a grid of 30 by 20.

use egui::Color32;

/// One piece of a flag, over the ones of before.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum YuragiFlagPart {
    /// From a corner to the other one.
    Band([f32; 4], Color32),
    /// Its middle and its radius.
    Disc([f32; 3], Color32),
    /// With five points.
    Star([f32; 3], Color32),
    /// Without any corner that goes in.
    Shape(&'static [(f32, f32)], Color32),
}

use YuragiFlagPart::{Band, Disc, Shape, Star};

/// A flag says a language at a glance. Its name always goes beside it, because
/// a language is not only of one country.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YuragiFlag(pub &'static [YuragiFlagPart]);

const WHITE: Color32 = Color32::from_rgb(255, 255, 255);
const BLACK: Color32 = Color32::from_rgb(20, 20, 20);
const RED: Color32 = Color32::from_rgb(206, 32, 41);
const YELLOW: Color32 = Color32::from_rgb(255, 209, 0);

/// Three bands that stand.
const fn stand(one: Color32, two: Color32, three: Color32) -> [YuragiFlagPart; 3] {
    [
        Band([0.0, 0.0, 10.0, 20.0], one),
        Band([10.0, 0.0, 20.0, 20.0], two),
        Band([20.0, 0.0, 30.0, 20.0], three),
    ]
}

/// Three bands that lie.
const fn lie(one: Color32, two: Color32, three: Color32) -> [YuragiFlagPart; 3] {
    const THIRD: f32 = 20.0 / 3.0;
    [
        Band([0.0, 0.0, 30.0, THIRD], one),
        Band([0.0, THIRD, 30.0, 2.0 * THIRD], two),
        Band([0.0, 2.0 * THIRD, 30.0, 20.0], three),
    ]
}

impl YuragiFlag {
    /// Its grid.
    pub const WIDE: f32 = 30.0;
    pub const TALL: f32 = 20.0;
    /// Where the sides of a star with five points cross.
    pub const STAR_INSIDE: f32 = 0.381_966;

    pub const MEXICO: Self = {
        const GREEN: Color32 = Color32::from_rgb(0, 104, 71);
        const BROWN: Color32 = Color32::from_rgb(140, 88, 42);
        const BANDS: [YuragiFlagPart; 3] = stand(GREEN, WHITE, RED);
        Self(&[
            BANDS[0],
            BANDS[1],
            BANDS[2],
            Disc([15.0, 10.0, 3.2], GREEN),
            Disc([15.0, 9.3, 2.6], WHITE),
            Disc([15.0, 9.8, 1.9], BROWN),
        ])
    };
    pub const UNITED_STATES: Self = {
        const BLUE: Color32 = Color32::from_rgb(10, 49, 97);
        const LINE: f32 = 20.0 / 7.0;
        Self(&[
            Band([0.0, 0.0, 30.0, 20.0], RED),
            Band([0.0, LINE, 30.0, 2.0 * LINE], WHITE),
            Band([0.0, 3.0 * LINE, 30.0, 4.0 * LINE], WHITE),
            Band([0.0, 5.0 * LINE, 30.0, 6.0 * LINE], WHITE),
            Band([0.0, 0.0, 14.0, 4.0 * LINE], BLUE),
            Disc([3.0, 3.0, 0.9], WHITE),
            Disc([7.0, 3.0, 0.9], WHITE),
            Disc([11.0, 3.0, 0.9], WHITE),
            Disc([5.0, 5.8, 0.9], WHITE),
            Disc([9.0, 5.8, 0.9], WHITE),
            Disc([3.0, 8.6, 0.9], WHITE),
            Disc([7.0, 8.6, 0.9], WHITE),
            Disc([11.0, 8.6, 0.9], WHITE),
        ])
    };
    pub const BRAZIL: Self = {
        const GREEN: Color32 = Color32::from_rgb(0, 148, 64);
        const BLUE: Color32 = Color32::from_rgb(48, 38, 129);
        Self(&[
            Band([0.0, 0.0, 30.0, 20.0], GREEN),
            Shape(&[(15.0, 2.5), (27.0, 10.0), (15.0, 17.5), (3.0, 10.0)], YELLOW),
            Disc([15.0, 10.0, 4.4], BLUE),
            Shape(&[(10.9, 8.5), (19.2, 10.6), (19.0, 11.8), (10.7, 9.7)], WHITE),
        ])
    };
    pub const FRANCE: Self =
        Self(&stand(Color32::from_rgb(0, 38, 100), WHITE, Color32::from_rgb(237, 41, 57)));
    pub const ITALY: Self =
        Self(&stand(Color32::from_rgb(0, 140, 69), WHITE, Color32::from_rgb(205, 33, 42)));
    pub const GERMANY: Self = Self(&lie(BLACK, Color32::from_rgb(221, 0, 0), YELLOW));
    pub const CATALONIA: Self = {
        const LINE: f32 = 20.0 / 9.0;
        Self(&[
            Band([0.0, 0.0, 30.0, 20.0], YELLOW),
            Band([0.0, LINE, 30.0, 2.0 * LINE], RED),
            Band([0.0, 3.0 * LINE, 30.0, 4.0 * LINE], RED),
            Band([0.0, 5.0 * LINE, 30.0, 6.0 * LINE], RED),
            Band([0.0, 7.0 * LINE, 30.0, 8.0 * LINE], RED),
        ])
    };
    pub const NETHERLANDS: Self =
        Self(&lie(Color32::from_rgb(174, 28, 40), WHITE, Color32::from_rgb(33, 70, 139)));
    pub const POLAND: Self = Self(&[
        Band([0.0, 0.0, 30.0, 10.0], WHITE),
        Band([0.0, 10.0, 30.0, 20.0], Color32::from_rgb(220, 20, 60)),
    ]);
    pub const RUSSIA: Self =
        Self(&lie(WHITE, Color32::from_rgb(0, 57, 166), Color32::from_rgb(213, 43, 30)));
    pub const TURKEY: Self = {
        const RED: Color32 = Color32::from_rgb(227, 10, 23);
        Self(&[
            Band([0.0, 0.0, 30.0, 20.0], RED),
            Disc([11.0, 10.0, 5.0], WHITE),
            Disc([12.4, 10.0, 4.0], RED),
            Star([18.0, 10.0, 2.6], WHITE),
        ])
    };
    pub const INDONESIA: Self = Self(&[
        Band([0.0, 0.0, 30.0, 10.0], Color32::from_rgb(237, 28, 36)),
        Band([0.0, 10.0, 30.0, 20.0], WHITE),
    ]);
    pub const JAPAN: Self = Self(&[
        Band([0.0, 0.0, 30.0, 20.0], WHITE),
        Disc([15.0, 10.0, 6.0], Color32::from_rgb(188, 0, 45)),
    ]);
    pub const CHINA: Self = {
        const RED: Color32 = Color32::from_rgb(222, 41, 16);
        Self(&[
            Band([0.0, 0.0, 30.0, 20.0], RED),
            Star([6.0, 6.2, 3.8], YELLOW),
            Star([11.6, 2.6, 1.4], YELLOW),
            Star([13.8, 5.0, 1.4], YELLOW),
            Star([13.8, 8.2, 1.4], YELLOW),
            Star([11.6, 10.6, 1.4], YELLOW),
        ])
    };
    pub const KOREA: Self = {
        const RED: Color32 = Color32::from_rgb(205, 46, 58);
        const BLUE: Color32 = Color32::from_rgb(0, 71, 160);
        Self(&[
            Band([0.0, 0.0, 30.0, 20.0], WHITE),
            Disc([15.0, 10.0, 5.0], BLUE),
            Shape(
                &[
                    (10.0, 10.0),
                    (10.7, 7.5),
                    (12.5, 5.7),
                    (15.0, 5.0),
                    (17.5, 5.7),
                    (19.3, 7.5),
                    (20.0, 10.0),
                ],
                RED,
            ),
            Disc([12.5, 10.0, 2.5], RED),
            Disc([17.5, 10.0, 2.5], BLUE),
            Shape(&[(4.2, 5.6), (7.0, 2.6), (8.6, 4.0), (5.8, 7.0)], BLACK),
            Shape(&[(23.0, 2.6), (25.8, 5.6), (24.2, 7.0), (21.4, 4.0)], BLACK),
            Shape(&[(5.8, 13.0), (8.6, 16.0), (7.0, 17.4), (4.2, 14.4)], BLACK),
            Shape(&[(24.2, 13.0), (25.8, 14.4), (23.0, 17.4), (21.4, 16.0)], BLACK),
        ])
    };
}
