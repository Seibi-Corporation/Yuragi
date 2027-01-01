use image::imageops::FilterType;
use image::{DynamicImage, Rgba, RgbaImage};
use vtracer::{ColorImage, Config};

use super::super::SvgReader;
use crate::core::errors::Failure;

/// Turns a picture of few colors, as a logo, into an SVG.
pub struct ImageTracer;

impl ImageTracer {
    /// A larger picture only makes more points.
    const LARGEST: u32 = 512;
    /// How different a color can be, to still be the background.
    const NEAR: u8 = 36;
    /// The bits of each color that count, and how different two parts are.
    const PRECISION: i32 = 6;
    const APART: i32 = 24;

    /// Gives the SVG of a file: as it is, or drawn from its points.
    pub fn read(bytes: &[u8]) -> Result<String, Failure> {
        if let Ok(text) = std::str::from_utf8(bytes)
            && SvgReader::is_svg(text)
        {
            SvgReader::read(text)?;
            return Ok(text.to_owned());
        }
        let picture = image::load_from_memory(bytes).map_err(|_| Failure::NotPicture)?;
        Self::trace(&picture)
    }

    fn trace(picture: &DynamicImage) -> Result<String, Failure> {
        let largest = picture.width().max(picture.height());
        let mut points = if largest > Self::LARGEST {
            picture.resize(Self::LARGEST, Self::LARGEST, FilterType::Lanczos3).into_rgba8()
        } else {
            picture.to_rgba8()
        };
        clear_background(&mut points, Self::NEAR);
        let (width, height) = (points.width() as usize, points.height() as usize);
        let image = ColorImage { pixels: points.into_raw(), width, height };
        let config = Config {
            color_precision: Self::PRECISION,
            layer_difference: Self::APART,
            ..Config::default()
        };
        let svg = config.build().and_then(|pipeline| pipeline.to_svg(&image));
        let svg = svg.map_err(|_| Failure::NotPicture)?;
        SvgReader::read(&svg)?;
        Ok(svg)
    }
}

/// A logo often comes over a square of one color. From the edges to the first
/// other color, it goes away.
fn clear_background(points: &mut RgbaImage, near: u8) {
    let (width, height) = points.dimensions();
    if width == 0 || height == 0 {
        return;
    }
    let corners = [(0, 0), (width - 1, 0), (0, height - 1), (width - 1, height - 1)];
    let [back, others @ ..] = corners.map(|(x, y)| *points.get_pixel(x, y));
    let is_back = |one: &Rgba<u8>| one.0.iter().zip(back.0).all(|(a, b)| a.abs_diff(b) <= near);
    if back.0[3] == 0 || !others.iter().all(is_back) {
        return;
    }
    let edges = (0..width).flat_map(|x| [(x, 0), (x, height - 1)]);
    let mut waiting: Vec<_> =
        edges.chain((0..height).flat_map(|y| [(0, y), (width - 1, y)])).collect();
    while let Some((x, y)) = waiting.pop() {
        let point = points.get_pixel_mut(x, y);
        if point.0[3] == 0 || !is_back(point) {
            continue;
        }
        *point = Rgba([0; 4]);
        let beside = [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)];
        waiting.extend(beside.into_iter().filter(|(x, y)| *x < width && *y < height));
    }
}
