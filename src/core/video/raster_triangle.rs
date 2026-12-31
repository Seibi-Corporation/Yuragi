use std::ops::Range;

use egui::Color32;
use egui::epaint::Vertex;

use super::raster_texture::RasterTexture;

/// A part of the picture, of all its width.
pub struct Band<'a> {
    pub pixels: &'a mut [Color32],
    pub width: usize,
    /// The row of the picture where it starts.
    pub top: usize,
}

/// How a value changes along a triangle.
#[derive(Clone, Copy)]
struct Slope<const N: usize> {
    start: [f32; N],
    across: [f32; N],
    down: [f32; N],
    least: [f32; N],
    most: [f32; N],
}

impl<const N: usize> Slope<N> {
    fn of(points: &[[f32; 2]; 3], area: f32, values: [[f32; N]; 3]) -> Self {
        let [a, b, c] = *points;
        let [one, two] = [[b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]]];
        let part = |index: usize| {
            [values[1][index] - values[0][index], values[2][index] - values[0][index]]
        };
        let each = |pick: fn(f32, f32) -> f32| {
            std::array::from_fn(|at| pick(pick(values[0][at], values[1][at]), values[2][at]))
        };
        Self {
            start: values[0],
            across: std::array::from_fn(|index| {
                let [b, c] = part(index);
                (b * two[1] - c * one[1]) / area
            }),
            down: std::array::from_fn(|index| {
                let [b, c] = part(index);
                (c * one[0] - b * two[0]) / area
            }),
            least: each(f32::min),
            most: each(f32::max),
        }
    }

    /// At a distance of the first point. A thin triangle never goes past the
    /// values of its points.
    fn at(&self, x: f32, y: f32) -> [f32; N] {
        std::array::from_fn(|index| {
            let value = self.start[index] + self.across[index] * x + self.down[index] * y;
            value.clamp(self.least[index], self.most[index])
        })
    }
}

/// Paints a triangle. Its points are in pixels, and a pixel is of the triangle
/// that has its middle, so two of them side by side never paint it twice.
pub fn paint(
    band: &mut Band<'_>,
    [columns, rows]: [&Range<usize>; 2],
    corners: [&Vertex; 3],
    scale: f32,
    texture: &RasterTexture,
) {
    let points = corners.map(|one| [one.pos.x * scale, one.pos.y * scale]);
    let heights = points.map(|point| point[1]);
    let high = heights.iter().copied().fold(f32::INFINITY, f32::min);
    let low = heights.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let end = band.top + band.pixels.len() / band.width.max(1);
    let first = first_after(high).max(rows.start).max(band.top);
    let last = first_after(low).min(rows.end).min(end);
    if first >= last {
        return;
    }
    let [a, b, c] = points;
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    if area.abs() < f32::EPSILON {
        return;
    }
    let is_flat = corners.iter().all(|one| one.color == corners[0].color);
    let is_plain = corners.iter().all(|one| one.uv == corners[0].uv);
    let color = Slope::of(&points, area, corners.map(|one| one.color.to_array().map(f32::from)));
    let place = Slope::of(&points, area, corners.map(|one| [one.uv.x, one.uv.y]));
    let plain = texture.at([corners[0].uv.x, corners[0].uv.y]);
    for row in first..last {
        let middle = row as f32 + 0.5;
        let Some([from, to]) = crossed(&points, middle) else { continue };
        let from = first_after(from).max(columns.start);
        let to = first_after(to).min(columns.end).min(band.width);
        if from >= to {
            continue;
        }
        let start = (row - band.top) * band.width;
        let Some(line) = band.pixels.get_mut(start + from..start + to) else { continue };
        if is_flat && is_plain {
            fill(line, times(color.start, plain));
            continue;
        }
        let y = middle - a[1];
        for (index, pixel) in line.iter_mut().enumerate() {
            let x = (from + index) as f32 + 0.5 - a[0];
            let own = if is_flat { color.start } else { color.at(x, y) };
            let under = if is_plain { plain } else { texture.at(place.at(x, y)) };
            *pixel = over(times(own, under), *pixel);
        }
    }
}

/// The first pixel whose middle is at this place or after.
fn first_after(place: f32) -> usize {
    (place - 0.5).ceil().max(0.0) as usize
}

/// Where a line at this height goes in and out. Each side is counted from its
/// top, so the triangle at the other side of it finds the same number.
fn crossed(points: &[[f32; 2]; 3], height: f32) -> Option<[f32; 2]> {
    let mut found = None;
    for (from, to) in [(0, 1), (1, 2), (2, 0)] {
        let (from, to) = (points[from], points[to]);
        let (top, bottom) = if from[1] <= to[1] { (from, to) } else { (to, from) };
        if height < top[1] || height >= bottom[1] {
            continue;
        }
        let at = top[0] + (height - top[1]) * ((bottom[0] - top[0]) / (bottom[1] - top[1]));
        match found {
            None => found = Some(at),
            Some(other) => return Some([at.min(other), at.max(other)]),
        }
    }
    None
}

fn times(color: [f32; 4], texture: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|index| color[index] * texture[index] / FULL)
}

const FULL: f32 = 255.0;

fn fill(line: &mut [Color32], color: [f32; 4]) {
    if color[3] >= FULL {
        line.fill(over(color, Color32::TRANSPARENT));
    } else if color.iter().any(|part| *part > 0.0) {
        for pixel in line {
            *pixel = over(color, *pixel);
        }
    }
}

/// A color, already times how solid it is, over another one.
fn over(color: [f32; 4], under: Color32) -> Color32 {
    let left = 1.0 - color[3] / FULL;
    let under = under.to_array();
    let mix = |index: usize| (f32::from(under[index]).mul_add(left, color[index]) + 0.5) as u8;
    Color32::from_rgba_premultiplied(mix(0), mix(1), mix(2), mix(3))
}
