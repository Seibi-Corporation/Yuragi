use egui::epaint::ImageDelta;
use egui::{Color32, ColorImage, ImageData, TextureFilter, TextureOptions, TextureWrapMode};

/// A texture that is kept in memory, to read its points.
#[derive(Debug, Clone)]
pub struct RasterTexture {
    image: ColorImage,
    options: TextureOptions,
}

impl RasterTexture {
    pub fn new(delta: &ImageDelta) -> Self {
        let ImageData::Color(image) = &delta.image;
        Self { image: (**image).clone(), options: delta.options }
    }

    /// Changes a part of it.
    pub fn change(&mut self, delta: &ImageDelta) {
        let Some([left, top]) = delta.pos else {
            *self = Self::new(delta);
            return;
        };
        let ImageData::Color(new) = &delta.image;
        let ([wide, _], width) = (new.resolution(), self.image.width());
        for (row, points) in new.pixels().chunks_exact(wide.max(1)).enumerate() {
            let start = (top + row) * width + left;
            if let Some(place) = self.image.pixels_mut().get_mut(start..start + wide) {
                place.copy_from_slice(points);
            }
        }
    }

    /// The color in a place that goes from 0 to 1 on each side.
    pub fn at(&self, [across, down]: [f32; 2]) -> [f32; 4] {
        let [width, height] = self.image.resolution();
        let place = [across * width as f32, down * height as f32];
        if self.options.magnification == TextureFilter::Nearest {
            return self.point(place[0].floor() as i64, place[1].floor() as i64);
        }
        let place = place.map(|one| one - 0.5);
        let corner = place.map(f32::floor);
        let part = [place[0] - corner[0], place[1] - corner[1]];
        let (x, y) = (corner[0] as i64, corner[1] as i64);
        let mix = |a: [f32; 4], b: [f32; 4], part: f32| -> [f32; 4] {
            std::array::from_fn(|index| (b[index] - a[index]).mul_add(part, a[index]))
        };
        let top = mix(self.point(x, y), self.point(x + 1, y), part[0]);
        let bottom = mix(self.point(x, y + 1), self.point(x + 1, y + 1), part[0]);
        mix(top, bottom, part[1])
    }

    fn point(&self, x: i64, y: i64) -> [f32; 4] {
        let [width, height] = self.image.resolution();
        let (x, y) = (self.wrapped(x, width), self.wrapped(y, height));
        let color = self.image.pixels().get(y * width + x).copied();
        color.unwrap_or(Color32::TRANSPARENT).to_array().map(f32::from)
    }

    /// What there is past the edges.
    fn wrapped(&self, at: i64, size: usize) -> usize {
        let size = (size as i64).max(1);
        let at = match self.options.wrap_mode {
            TextureWrapMode::ClampToEdge => at.clamp(0, size - 1),
            TextureWrapMode::Repeat => at.rem_euclid(size),
            TextureWrapMode::MirroredRepeat => {
                let place = at.rem_euclid(size * 2);
                if place < size { place } else { size * 2 - 1 - place }
            }
        };
        at as usize
    }
}
