use std::path::{Path, PathBuf};

use egui::{Color32, ColorImage, Context, FullOutput, Pos2, Rect, Ui, Vec2};
use image::ExtendedColorType::Rgba8;
use image::ImageEncoder as _;
use image::codecs::png::PngEncoder;

use super::super::super::super::data::models::{Diagram, PageWay, Shape};
use super::super::super::state::{Camera, ExportKind, ExportOrder, VideoWork};
use super::super::drawing::canvas_overlay::picture_with_words;
use super::super::names::editor_names::shape_name;
use super::darkroom::{Darkroom, ExportLooks};
use super::film_camera::{FilmCamera, FilmOrder};
use super::web_camera::WebCamera;
use crate::core::errors::Failure;
use crate::core::l10n::YuragiTexts;
use crate::core::sheet::{
    LinkGoal, PdfSheet, Sheet, SheetLink, SheetReader, SvgSheet, Way, bounds_of,
};
use crate::core::storage::SafeFile;
use crate::core::theme::{YuragiColors, YuragiMotion, YuragiSizes, YuragiTheme};
use crate::core::video::Raster;

/// ExportLooks at a drawing that is still, without the grid or the handles of who
/// draws.
pub struct StillCamera {
    room: Darkroom,
    raster: Raster,
    is_clear: bool,
    texts: &'static YuragiTexts,
    /// The pages that will be sheets of the same file, and the one that is next.
    pages: Vec<u32>,
    here: Option<u32>,
}

/// A drawing in its page, and where it goes in it.
struct Placed<'a> {
    drawing: &'a Diagram,
    place: Rect,
    size: Vec2,
}

impl StillCamera {
    #[must_use]
    pub fn new(order: &ExportOrder, looks: &ExportLooks) -> Self {
        let room = Darkroom::new(looks, order.pages.iter().map(|(_, page)| page));
        // Nothing is on its way in a still picture.
        YuragiMotion::set_reduced(&room.ctx, true);
        let pages = order.ids.iter().zip(&order.pages);
        let pages = pages.filter(|(_, (_, page))| !page.shapes().is_empty());
        Self {
            room,
            raster: Raster::clear([0, 0]),
            is_clear: order.is_clear,
            texts: looks.texts,
            pages: pages.map(|(id, _)| *id).collect(),
            here: None,
        }
    }

    /// Writes it in another thread, so the person goes on.
    #[must_use]
    pub fn start(
        ctx: &Context,
        order: ExportOrder,
        looks: ExportLooks,
        path: PathBuf,
    ) -> VideoWork {
        if order.kind == ExportKind::Gif {
            let drawing = order.pages.into_iter().next().unwrap_or_default().1;
            return FilmCamera::start(ctx, FilmOrder::gif(drawing, looks, order.size), path);
        }
        VideoWork::begin(ctx, path, move |path, progress, tell| {
            let all = u32::try_from(order.pages.len()).unwrap_or(u32::MAX);
            Self::write(&order, &looks, path, &|done| {
                progress.tell(done, all);
                tell();
            })
        })
    }

    /// The picture for the clipboard.
    pub fn copy(order: &ExportOrder, looks: &ExportLooks) -> Result<ColorImage, Failure> {
        let (_, page) = order.pages.first().ok_or(Failure::ExportFailed)?;
        Self::new(order, looks).picture(page, order.size)
    }

    /// `tell` hears how many pages are ready.
    pub fn write(
        order: &ExportOrder,
        looks: &ExportLooks,
        path: &Path,
        tell: &dyn Fn(u32),
    ) -> Result<(), Failure> {
        if order.kind == ExportKind::Web {
            return SafeFile::write(path, WebCamera::write(order, looks, tell)?.as_bytes());
        }
        let mut camera = Self::new(order, looks);
        let (name, first) = order.pages.first().ok_or(Failure::ExportFailed)?;
        let file = match order.kind {
            ExportKind::Png | ExportKind::Gif => png(&camera.picture(first, order.size)?)?,
            ExportKind::Svg | ExportKind::Web => {
                SvgSheet::write(&camera.sheet(name, first)?)?.into_bytes()
            }
            ExportKind::Pdf => {
                let mut sheets = Vec::new();
                for ((done, index), (name, page)) in (1..).zip(0..).zip(&order.pages) {
                    // A page with nothing has nothing to show.
                    if !page.shapes().is_empty() {
                        camera.here = order.ids.get(index).copied();
                        sheets.push(camera.sheet(name, page)?);
                    }
                    tell(done);
                }
                PdfSheet::write(&sheets, name, looks.texts.export_language)?
            }
        };
        SafeFile::write(path, &file)
    }

    /// Each point of it, with `scale` pixels for each point of the drawing.
    pub fn picture(&mut self, drawing: &Diagram, scale: f32) -> Result<ColorImage, Failure> {
        let placed = self.place(drawing)?;
        let scale = scale.min(YuragiSizes::EXPORT_MOST / placed.size.max_elem());
        let size = pixels(placed.size, scale);
        self.raster.resize(size);
        let mut made = self.shoot(&placed, scale, !self.is_clear);
        let meshes = self.room.ctx.tessellate(made.shapes, scale);
        self.raster.paint(&mut made.textures_delta, &meshes, scale);
        Ok(ColorImage::new(size, self.raster.pixels().to_vec()))
    }

    /// Its lines and words, for other programs.
    pub fn sheet(&mut self, name: &str, drawing: &Diagram) -> Result<Sheet, Failure> {
        let placed = self.place(drawing)?;
        Way::use_in(&self.room.ctx, true);
        let mut made = self.shoot(&placed, YuragiSizes::PATCH_SCALE, !self.is_clear);
        Way::use_in(&self.room.ctx, false);
        self.raster.paint(&mut made.textures_delta, &[], 1.0);
        let view = Rect::from_min_size(Pos2::ZERO, placed.size);
        let reader = SheetReader { ctx: &self.room.ctx, raster: &self.raster, view };
        let mut sheet = reader.read(name, made.shapes);
        sheet.links = self.links(&placed);
        Ok(sheet)
    }

    /// The connectors and the words can go out of the figures: first it is
    /// painted once, to know how much it takes.
    fn place<'a>(&mut self, drawing: &'a Diagram) -> Result<Placed<'a>, Failure> {
        let size = drawing.bounds().ok_or(Failure::ExportFailed)?.size();
        let mut placed = Placed { drawing, place: Rect::from_min_size(Pos2::ZERO, size), size };
        self.raster.resize([0, 0]);
        let seen = loop {
            let mut made = self.shoot(&placed, 1.0, false);
            self.raster.paint(&mut made.textures_delta, &[], 1.0);
            if self.room.is_ready() {
                // The photos that came now are not in this one yet.
                let mut made = self.shoot(&placed, 1.0, false);
                self.raster.paint(&mut made.textures_delta, &[], 1.0);
                break bounds_of(&made.shapes);
            }
        };
        let seen = seen.map_or(placed.place, |seen| seen.union(placed.place));
        let view = seen.expand(YuragiSizes::EXPORT_MARGIN).round();
        placed.place = placed.place.translate(-view.min.to_vec2());
        placed.size = view.size();
        Ok(placed)
    }

    /// The figures that take somewhere else, and where.
    fn links(&self, placed: &Placed<'_>) -> Vec<SheetLink> {
        let Some(bounds) = placed.drawing.bounds() else { return Vec::new() };
        let camera = Camera::picture(placed.place, bounds);
        let link = |shape: &Shape| {
            let page = || self.page(placed.drawing.link_of(shape.id)?.1).map(LinkGoal::Sheet);
            let goal = shape.address().map(LinkGoal::Web).or_else(page)?;
            let place = camera.rect_to_screen(shape.frame);
            Some(SheetLink { place, name: shape_name(shape, self.texts), goal })
        };
        let shapes = placed.drawing.shapes().iter().filter(|shape| !shape.is_away());
        shapes.filter_map(|shape| link(shape)).collect()
    }

    fn page(&self, way: PageWay) -> Option<usize> {
        let place = |id: u32| self.pages.iter().position(|page| *page == id);
        let here = place(self.here?)?;
        match way {
            PageWay::To(id) => place(id),
            PageWay::Next => Some(here + 1).filter(|next| *next < self.pages.len()),
            PageWay::Before => here.checked_sub(1),
        }
    }

    fn shoot(&self, placed: &Placed<'_>, scale: f32, has_background: bool) -> FullOutput {
        let step = f64::from(YuragiMotion::DARKROOM);
        self.room.run(placed.size, scale, [step, step], |ui: &mut Ui| {
            let ctx = ui.ctx().clone();
            placed.drawing.background.scope(&ctx, || {
                let painter = ui.painter().with_clip_rect(Rect::EVERYTHING);
                if has_background {
                    let page = Rect::from_min_size(Pos2::ZERO, placed.size);
                    painter.rect_filled(page, 0.0, YuragiColors::of(&ctx).background);
                }
                let theme = YuragiTheme::current(&ctx);
                picture_with_words(&painter, placed.drawing, placed.place, theme);
            });
        })
    }
}

fn pixels(size: Vec2, scale: f32) -> [usize; 2] {
    let size = (size * scale).round().max(Vec2::splat(1.0));
    [size.x as usize, size.y as usize]
}

fn png(picture: &ColorImage) -> Result<Vec<u8>, Failure> {
    let mut file = Vec::new();
    let points = picture.pixels().iter().flat_map(Color32::to_srgba_unmultiplied);
    let points: Vec<u8> = points.collect();
    let [wide, tall] = picture.resolution().map(|side| u32::try_from(side).unwrap_or(u32::MAX));
    let made = PngEncoder::new(&mut file).write_image(&points, wide, tall, Rgba8);
    made.map_err(|_| Failure::ExportFailed)?;
    Ok(file)
}
