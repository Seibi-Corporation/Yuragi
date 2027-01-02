use std::any::Any;

use egui::emath::TSTransform;
use egui::epaint::{ClippedShape, ColorMode, Primitive};
use egui::{ClippedPrimitive, Color32, Context, Pos2, Rect, Shape, Vec2};

use super::mark::{Mark, Patch, Sheet, Way};
use super::{reader_words, ways};
use crate::core::theme::YuragiSizes;
use crate::core::video::Raster;

/// Turns what the app painted into a sheet. What only the screen knows how to
/// paint goes as a small photo of it.
pub struct SheetReader<'a> {
    pub ctx: &'a Context,
    /// It has the letters and the photos already.
    pub raster: &'a Raster,
    /// The part that goes on the page.
    pub view: Rect,
}

/// Shapes that are painted together, because they touch.
#[derive(Default)]
struct Pile {
    clip: Option<Rect>,
    bounds: Option<Rect>,
    shapes: Vec<ClippedShape>,
}

impl SheetReader<'_> {
    #[must_use]
    pub fn read(&self, name: &str, shapes: Vec<ClippedShape>) -> Sheet {
        let size = self.view.size();
        let mut sheet = Sheet { name: name.to_owned(), size, marks: Vec::new(), links: Vec::new() };
        let mut pile = Pile::default();
        for one in shapes {
            self.add(&mut sheet, &mut pile, one.clip_rect, one.shape);
        }
        self.empty(&mut sheet, &mut pile);
        sheet
    }

    fn add(&self, sheet: &mut Sheet, pile: &mut Pile, clip: Rect, shape: Shape) {
        if let Shape::Vec(all) = shape {
            for one in all {
                self.add(sheet, pile, clip, one);
            }
            return;
        }
        let bounds = shape.visual_bounding_rect();
        if !bounds.is_positive() || !bounds.intersects(clip) || !bounds.intersects(self.view) {
            return;
        }
        let Some(marks) = marks(&shape) else {
            let touches = pile.bounds.is_some_and(|all| all.intersects(bounds));
            if !touches || pile.clip != Some(clip) {
                self.empty(sheet, pile);
            }
            pile.clip = Some(clip);
            pile.bounds = Some(pile.bounds.map_or(bounds, |all| all.union(bounds)));
            pile.shapes.push(ClippedShape {
                clip_rect: clip,
                shape,
                transform_after_tessellation: TSTransform::IDENTITY,
            });
            return;
        };
        self.empty(sheet, pile);
        let by = self.view.min.to_vec2();
        let clip = (!clip.contains_rect(bounds.intersect(self.view))).then(|| clip.translate(-by));
        sheet.marks.extend(marks.into_iter().map(|mark| (clip, moved(mark, -by))));
    }

    /// Paints the ones that wait.
    fn empty(&self, sheet: &mut Sheet, pile: &mut Pile) {
        let Pile { clip, bounds, shapes } = std::mem::take(pile);
        let (Some(clip), Some(bounds)) = (clip, bounds) else { return };
        let bounds = bounds.intersect(clip).intersect(self.view);
        if !bounds.is_positive() {
            return;
        }
        let most = YuragiSizes::PATCH_MOST / bounds.size().max_elem();
        let scale = YuragiSizes::PATCH_SCALE.min(most);
        let size = (bounds.size() * scale).ceil();
        let place = Rect::from_min_size(bounds.min, size / scale);
        let mut meshes = self.ctx.tessellate(shapes, scale);
        for one in &mut meshes {
            one.clip_rect = one.clip_rect.translate(-place.min.to_vec2());
            shift(one, -place.min.to_vec2());
        }
        let size = [size.x as usize, size.y as usize];
        let pixels = self.raster.patch(&meshes, size, scale);
        let place = place.translate(-self.view.min.to_vec2());
        sheet.marks.push((None, Mark::Patch(Patch { place, size, pixels })));
    }
}

fn shift(one: &mut ClippedPrimitive, by: Vec2) {
    if let Primitive::Mesh(mesh) = &mut one.primitive {
        mesh.translate(by);
    }
}

/// Nothing when it can only be painted.
fn marks(shape: &Shape) -> Option<Vec<Mark>> {
    let one = |way: Way| Some(vec![Mark::Way(way)]);
    match shape {
        Shape::Circle(circle) => one(ways::circle(circle)),
        Shape::Ellipse(ellipse) => one(ways::ellipse(ellipse)),
        Shape::LineSegment { points, stroke } => one(ways::line(*points, *stroke)),
        Shape::Path(path) => match path.stroke.color {
            ColorMode::Solid(color) => one(ways::path(path, color)),
            ColorMode::UV(_) => None,
        },
        Shape::Rect(frame) if frame.blur_width <= 0.0 && frame.brush.is_none() => {
            Some(ways::boxes(frame).into_iter().map(Mark::Way).collect())
        }
        Shape::QuadraticBezier(curve) => solid(&curve.stroke.color)
            .map(|color| (curve.stroke.width, color).into())
            .and_then(|line| one(ways::curve(&curve.points, curve.closed, curve.fill, line))),
        Shape::CubicBezier(curve) => solid(&curve.stroke.color)
            .map(|color| (curve.stroke.width, color).into())
            .and_then(|line| one(ways::curve(&curve.points, curve.closed, curve.fill, line))),
        Shape::Text(text) => Some(reader_words::read(text)?.into_iter().map(Mark::Words).collect()),
        Shape::Callback(own) => {
            let own: &(dyn Any + Send + Sync) = own.callback.as_ref();
            own.downcast_ref::<Way>().map(|way| vec![Mark::Way(way.clone())])
        }
        _ => None,
    }
}

const fn solid(color: &ColorMode) -> Option<Color32> {
    match color {
        ColorMode::Solid(color) => Some(*color),
        ColorMode::UV(_) => None,
    }
}

fn moved(mark: Mark, by: Vec2) -> Mark {
    match mark {
        Mark::Way(way) => Mark::Way(way.moved(by)),
        Mark::Words(mut words) => {
            words.start += by;
            words.turn.1 += by;
            Mark::Words(words)
        }
        Mark::Patch(mut patch) => {
            patch.place = patch.place.translate(by);
            Mark::Patch(patch)
        }
    }
}

/// What all of them take, to know how large the page is.
#[must_use]
pub fn bounds_of(shapes: &[ClippedShape]) -> Option<Rect> {
    let each = shapes.iter().map(|one| one.shape.visual_bounding_rect());
    let each = each.filter(|rect| rect.is_finite() && rect.min.x <= rect.max.x);
    each.reduce(Rect::union).filter(|all| all.min != Pos2::ZERO || all.is_positive())
}
