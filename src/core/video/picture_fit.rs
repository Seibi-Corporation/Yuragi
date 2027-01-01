use egui::{Color32, ColorImage, Rangef, Rect};

use super::VideoSize;

/// Puts a picture of any size in the one of a video.
#[derive(Debug, Clone, Copy)]
pub struct PictureFit;

impl PictureFit {
    /// The largest side that it has, in pixels: the one of almost every screen.
    const MOST: [f32; 2] = [1920.0, 1080.0];

    /// The size of the video for a picture, as large as it or smaller. The
    /// videos only know even numbers.
    #[must_use]
    pub fn size(seen: [usize; 2], rate: u32) -> VideoSize {
        let [wide, tall] = seen.map(|side| side.max(2) as f32);
        // One that is taller than wide can be as tall as the other is wide.
        let [most_wide, most_tall] =
            if tall > wide { [Self::MOST[1], Self::MOST[0]] } else { Self::MOST };
        let scale = (most_wide / wide).min(most_tall / tall).min(1.0);
        let even = |side: f32| ((side * scale / 2.0).round().max(1.0) * 2.0) as u16;
        VideoSize { width: even(wide), height: even(tall), rate }
    }

    /// The part of a picture, as large as it fits, with its own color around when
    /// it has another shape.
    pub fn fill(image: &ColorImage, part: Option<Rect>, size: VideoSize, out: &mut Vec<Color32>) {
        let [wide, tall] = size.pixels();
        out.clear();
        let whole = image.resolution().map(|side| side as f32);
        let whole = Rect::from_min_size(egui::Pos2::ZERO, whole.into());
        let part = part.map_or(whole, |part| part.intersect(whole));
        let corner = [part.left() as usize, part.top() as usize];
        let edge = image.pixels().get(corner[1] * image.width() + corner[0]);
        out.resize(wide * tall, edge.copied().unwrap_or(Color32::BLACK));
        if !part.is_positive() {
            return;
        }
        let scale = (part.width() / wide as f32).max(part.height() / tall as f32);
        let seen = (part.size() / scale).round();
        let corner = ((egui::vec2(wide as f32, tall as f32) - seen) / 2.0).floor();
        let (left, width) = (corner.x as usize, (seen.x as usize).min(wide));
        let (top, height) = (corner.y as usize, (seen.y as usize).min(tall));
        // The middle of each pixel, and how much of the next one it has.
        let columns: Vec<_> =
            (0..width).map(|one| Self::place((one as f32 + 0.5) * scale, part.x_range())).collect();
        let rows = out.chunks_exact_mut(wide).skip(top).take(height).enumerate();
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let mut rows: Vec<_> = rows.collect();
        let each = rows.len().div_ceil(threads).max(1);
        let pixels = image.pixels();
        let stride = image.width();
        std::thread::scope(|scope| {
            for rows in rows.chunks_mut(each) {
                let columns = &columns;
                scope.spawn(move || {
                    for (row, line) in rows {
                        let place = (*row as f32 + 0.5) * scale;
                        let (up, down, by) = Self::place(place, part.y_range());
                        let line = line.iter_mut().skip(left);
                        for (pixel, (before, after, part)) in line.zip(columns) {
                            let at = |x: usize, y: usize| {
                                pixels.get(y * stride + x).copied().unwrap_or_default()
                            };
                            let top = Self::mix(at(*before, up), at(*after, up), *part);
                            let bottom = Self::mix(at(*before, down), at(*after, down), *part);
                            *pixel = Self::mix(top, bottom, by);
                        }
                    }
                });
            }
        });
    }

    /// Nothing of what is beside the part gets in.
    fn place(at: f32, side: Rangef) -> (usize, usize, f32) {
        let most = (side.max - 1.0).max(side.min);
        let at = (side.min + at - 0.5).clamp(side.min, most);
        let before = at.floor();
        (before as usize, (before + 1.0).min(most) as usize, at - before)
    }

    /// With whole numbers, which is much faster.
    fn mix(one: Color32, other: Color32, part: f32) -> Color32 {
        if one == other {
            return one;
        }
        let part = (part * 256.0) as i32;
        let (one, other) = (one.to_array(), other.to_array());
        let side = |index: usize| {
            let (from, to) = (i32::from(one[index]), i32::from(other[index]));
            (from + (((to - from) * part) >> 8)) as u8
        };
        Color32::from_rgb(side(0), side(1), side(2))
    }
}
