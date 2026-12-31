use std::collections::HashMap;
use std::ops::Range;

use egui::epaint::Primitive;
use egui::{ClippedPrimitive, Color32, Rect, TextureId, TexturesDelta};

use super::raster_texture::RasterTexture;
use super::raster_triangle::{Band, paint};

/// Paints what the app draws, without a window and without the graphics card.
/// The same drawing always gives the same picture.
#[derive(Debug, Default)]
pub struct Raster {
    textures: HashMap<TextureId, RasterTexture>,
    pixels: Vec<Color32>,
    width: usize,
}

impl Raster {
    #[must_use]
    pub fn new([width, height]: [usize; 2]) -> Self {
        let pixels = vec![Color32::BLACK; width * height];
        Self { textures: HashMap::new(), pixels, width }
    }

    /// One after another, by rows.
    #[must_use]
    pub fn pixels(&self) -> &[Color32] {
        &self.pixels
    }

    /// Paints a picture. `scale` is how many pixels each point has.
    pub fn paint(&mut self, changes: &mut TexturesDelta, meshes: &[ClippedPrimitive], scale: f32) {
        for (id, all) in &changes.set {
            for one in all {
                match self.textures.get_mut(id) {
                    Some(texture) => texture.change(one),
                    None => {
                        self.textures.insert(*id, RasterTexture::new(one));
                    }
                }
            }
        }
        self.pixels.fill(Color32::BLACK);
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let height = self.pixels.len() / self.width.max(1);
        let rows = height.div_ceil(threads).max(1);
        let (width, textures) = (self.width.max(1), &self.textures);
        std::thread::scope(|scope| {
            for (index, pixels) in self.pixels.chunks_mut(rows * width).enumerate() {
                scope.spawn(move || {
                    let mut band = Band { pixels, width, top: index * rows };
                    for one in meshes {
                        paint_mesh(&mut band, one, scale, textures);
                    }
                });
            }
        });
        for id in &changes.free {
            self.textures.remove(id);
        }
        changes.clear();
    }
}

fn paint_mesh(
    band: &mut Band<'_>,
    one: &ClippedPrimitive,
    scale: f32,
    textures: &HashMap<TextureId, RasterTexture>,
) {
    // The canvas has nothing that only a graphics card can paint.
    let Primitive::Mesh(mesh) = &one.primitive else { return };
    let Some(texture) = textures.get(&mesh.texture_id) else { return };
    let [columns, rows] = inside(one.clip_rect, scale);
    for corners in mesh.triangles() {
        let corners = corners.map(|index| mesh.vertices.get(index as usize));
        if let [Some(a), Some(b), Some(c)] = corners {
            paint(band, [&columns, &rows], [a, b, c], scale, texture);
        }
    }
}

/// The pixels of a rectangle.
fn inside(rect: Rect, scale: f32) -> [Range<usize>; 2] {
    let at = |place: f32| (place * scale).round().max(0.0) as usize;
    [at(rect.left())..at(rect.right()), at(rect.top())..at(rect.bottom())]
}
