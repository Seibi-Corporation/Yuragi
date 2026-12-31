use egui::{Color32, ColorImage};

use super::super::super::models::{Skin, Way};
use super::super::SkinMaker;
use super::super::tricks::chance;

pub type Rgb = [u8; 3];

const SIDE: usize = SkinMaker::SIDE;

/// Paints on 16 by 16 points. What is not painted lets the canvas be seen.
/// Everything is drawn as if its front was at the right.
pub struct Brush {
    points: [[Color32; SIDE]; SIDE],
}

impl Default for Brush {
    fn default() -> Self {
        Self { points: [[Color32::TRANSPARENT; SIDE]; SIDE] }
    }
}

impl Brush {
    pub fn point(&mut self, x: usize, y: usize, [r, g, b]: Rgb) {
        if let Some(point) = self.points.get_mut(y).and_then(|row| row.get_mut(x)) {
            *point = Color32::from_rgb(r, g, b);
        }
    }

    /// From a corner, so wide and so tall, with some grain.
    pub fn fill(&mut self, [x, y, wide, tall]: [usize; 4], color: Rgb, grain: f32) {
        for row in y..y + tall {
            for column in x..x + wide {
                let by = 1.0 + (chance(column * 5 + 3, row * 7 + 1) - 0.5) * grain;
                self.point(column, row, light(color, by));
            }
        }
    }

    /// With a light line above and at the left, and a dark one on the others.
    pub fn raised(&mut self, area: [usize; 4], color: Rgb, grain: f32) {
        self.fill(area, color, grain);
        self.edges(area, [light(color, 1.35), light(color, 0.6)]);
    }

    pub fn edges(&mut self, [x, y, wide, tall]: [usize; 4], [first, last]: [Rgb; 2]) {
        for column in x..x + wide {
            self.point(column, y, first);
            self.point(column, y + tall - 1, last);
        }
        for row in y..y + tall {
            self.point(x, row, first);
            self.point(x + wide - 1, row, last);
        }
    }

    /// A part of one of the textures of the app.
    pub fn skin(&mut self, [x, y, wide, tall]: [usize; 4], skin: Skin) {
        let image = SkinMaker::pixels(skin);
        for row in y..y + tall {
            for column in x..x + wide {
                let color = image.pixels().get(row % SIDE * SIDE + column % SIDE);
                let color = color.copied().unwrap_or_default();
                self.point(column, row, [color.r(), color.g(), color.b()]);
            }
        }
    }

    /// Turned to where its front looks.
    pub fn image(&self, way: Way) -> ColorImage {
        let last = SIDE - 1;
        let points = (0..SIDE * SIDE).map(|index| {
            let (x, y) = (index % SIDE, index / SIDE);
            let (x, y) = way.turned_point(x, y, last);
            self.points[y][x]
        });
        ColorImage::new([SIDE, SIDE], points.collect())
    }
}

pub fn light(color: Rgb, by: f32) -> Rgb {
    color.map(|part| (f32::from(part) * by).clamp(0.0, 255.0) as u8)
}

pub fn between(from: Rgb, to: Rgb, part: f32) -> Rgb {
    std::array::from_fn(|index| {
        egui::lerp(f32::from(from[index])..=f32::from(to[index]), part) as u8
    })
}

/// The energy, when there is none and when there is all.
pub const OFF: Rgb = [82, 26, 24];
pub const ON: Rgb = [255, 74, 44];
pub const GLOW: Rgb = [255, 206, 140];
pub const SLATE: Rgb = [142, 142, 148];
pub const DARK: Rgb = [58, 56, 64];
