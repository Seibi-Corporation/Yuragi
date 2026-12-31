use egui::{Color32, ColorImage};

use super::super::super::models::Way;
use super::layers::Layer;

/// How many parts a side of a block has.
const PARTS: f32 = 16.0;

/// Where the textures are put, one over the other.
pub struct Sheet {
    side: usize,
    points: Vec<Color32>,
}

impl Sheet {
    pub fn new(side: usize) -> Self {
        Self { side, points: vec![Color32::TRANSPARENT; side * side] }
    }

    /// Each point of the block looks for the one of the texture that is there.
    pub fn put(&mut self, layer: &Layer, face: &ColorImage) {
        let point = PARTS / self.side as f32;
        let [left, top, wide, tall] = layer.to;
        let (sin, cos) = layer.lean.sin_cos();
        let base = (PARTS / 2.0, PARTS - 2.0);
        for index in 0..self.points.len() {
            let x = ((index % self.side) as f32 + 0.5) * point;
            let y = ((index / self.side) as f32 + 0.5) * point;
            let (x, y) = {
                let (x, y) = (x - base.0, y - base.1);
                (x * cos + y * sin + base.0, y * cos - x * sin + base.1)
            };
            let (across, down) = ((x - left) / wide, (y - top) / tall);
            if !(0.0..1.0).contains(&across) || !(0.0..1.0).contains(&down) {
                continue;
            }
            // Turned once, what was up is now at the right.
            let (across, down) =
                if layer.turns == 1 { (down, 1.0 - across) } else { (across, down) };
            let [left, top, wide, tall] = layer.from;
            let place = |at: f32, all: usize| {
                ((at / PARTS * all as f32) as usize).min(all.saturating_sub(1))
            };
            let column = place(left + across * wide, face.resolution()[0]);
            let row = place(top + down * tall, face.resolution()[1]);
            let color = face.pixels()[row * face.resolution()[0] + column];
            if color.a() > 0 {
                let [r, g, b] = layer.tint;
                let color = tinted(color, Color32::from_rgb(r, g, b));
                self.points[index] = self.points[index].blend(color);
            }
        }
    }

    /// Turned to where its front looks.
    pub fn image(&self, way: Way) -> ColorImage {
        let last = self.side - 1;
        let points = (0..self.points.len()).map(|index| {
            let (x, y) = way.turned_point(index % self.side, index / self.side, last);
            self.points[y * self.side + x]
        });
        ColorImage::new([self.side, self.side], points.collect())
    }
}

fn tinted(color: Color32, tint: Color32) -> Color32 {
    let part = |one: u8, other: u8| (u16::from(one) * u16::from(other) / 255) as u8;
    let [r, g, b, a] = color.to_array();
    Color32::from_rgba_premultiplied(part(r, tint.r()), part(g, tint.g()), part(b, tint.b()), a)
}
