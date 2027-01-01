use egui::{Painter, Pos2, Rect, Ui, Vec2};
use serde::Serialize;

use super::super::super::super::data::models::{Connector, Diagram, ObjectId, Shape};
use super::super::super::super::data::services::Lanes;
use super::super::super::state::{Camera, ExportOrder};
use super::super::drawing::canvas_overlay::picture_with_words;
use super::super::painters::connector_painter::{ConnectorPainter, line_color};
use super::darkroom::{Darkroom, ExportLooks};
use super::web_things::{WebAnimation, WebPage, WebTeller};
use crate::core::errors::Failure;
use crate::core::sheet::{SheetReader, SvgSheet, Way, WebSheet};
use crate::core::theme::{YuragiColors, YuragiMotion, YuragiSizes, YuragiTheme};
use crate::core::video::Raster;

/// Everything that the page knows.
#[derive(Serialize)]
struct WebBook {
    pages: Vec<WebPage>,
    animations: Vec<WebAnimation>,
    first: usize,
    words: WebWords,
}

#[derive(Serialize)]
struct WebWords {
    play: &'static str,
    pause: &'static str,
}

/// Writes a document as one page of the internet, that works without the app.
pub struct WebCamera {
    room: Darkroom,
    raster: Raster,
    /// The corner of what is painted, and how large the page is.
    corner: Pos2,
    size: Vec2,
    names: usize,
}

impl WebCamera {
    /// `tell` hears how many pages are ready.
    pub fn write(
        order: &ExportOrder,
        looks: &ExportLooks,
        tell: &dyn Fn(u32),
    ) -> Result<String, Failure> {
        let room = Darkroom::new(looks, order.pages.iter().map(|(_, page)| page));
        YuragiMotion::set_reduced(&room.ctx, true);
        let mut camera = Self {
            room,
            raster: Raster::clear([0, 0]),
            corner: Pos2::ZERO,
            size: Vec2::splat(1.0),
            names: 0,
        };
        let (name, _) = order.pages.first().ok_or(Failure::ExportFailed)?;
        let mut teller = WebTeller::new(looks.texts);
        let mut pages = Vec::new();
        for (index, (name, page)) in order.pages.iter().enumerate() {
            let id = order.ids.get(index).copied().unwrap_or_default();
            pages.push(teller.page(&mut camera, id, name, page)?);
            tell(u32::try_from(index + 1).unwrap_or(u32::MAX));
        }
        let words =
            WebWords { play: looks.texts.motion_film_play, pause: looks.texts.motion_film_pause };
        let animations = teller.animations;
        let book = WebBook { pages, animations, first: order.first, words };
        let book = serde_json::to_string(&book).map_err(|_| Failure::ExportFailed)?;
        let back = order.pages.first().map(|(_, page)| page.background);
        let colors = back.map_or_else(
            || YuragiColors::for_theme(looks.theme),
            |color| color.scope(&camera.room.ctx, || YuragiColors::of(&camera.room.ctx)),
        );
        Ok(WebSheet { name, language: looks.texts.export_language, colors, book: &book }.write())
    }

    /// From now on, this part of the diagram is the page.
    pub(super) fn look_at(&mut self, view: Rect) {
        (self.corner, self.size) = (view.min, view.size());
        self.raster.resize([0, 0]);
    }

    /// An object by itself, where it is.
    pub(super) fn thing(&mut self, page: &Diagram, shape: &Shape) -> Result<String, Failure> {
        let mut alone = page.only(&[shape.id]);
        let Some(own) = alone.shapes().first().map(|own| own.id) else {
            return Ok(String::new());
        };
        if let Some(seen) = alone.shape_mut(own) {
            *seen = Shape { id: own, ..shape.clone() };
        }
        let place = shape.frame.translate(-self.corner.to_vec2());
        self.code(page, |painter, theme| picture_with_words(painter, &alone, place, theme))
    }

    /// Only one of the connectors, with the rest of the page around it.
    pub(super) fn line(&mut self, page: &Diagram, id: ObjectId) -> Result<String, Failure> {
        let Some(bounds) = page.bounds() else { return Ok(String::new()) };
        let view = bounds.translate(-self.corner.to_vec2());
        let lanes = Lanes::of(page, |shape| shape.frame);
        self.code(page, |painter, theme| {
            let camera = Camera::picture(view, bounds);
            let end = |id| page.shape(id).filter(|shape| !shape.is_away());
            let Some(one) = page.connector(id) else { return };
            if let (Some(from), Some(to)) = (end(one.from), end(one.to)) {
                let route = lanes.route(one, (from, from.frame), (to, to.frame));
                let color = line_color(one, theme);
                ConnectorPainter { painter, camera: &camera, color }.show(one, &route);
            }
        })
    }

    /// The color of the words and the lines of a page.
    pub(super) fn ink(&self, page: &Diagram, one: &Connector) -> String {
        let ctx = &self.room.ctx;
        let ink = || line_color(one, YuragiTheme::current(ctx));
        WebSheet::color(page.background.scope(ctx, ink))
    }

    fn code(
        &mut self,
        page: &Diagram,
        paint: impl Fn(&Painter, YuragiTheme),
    ) -> Result<String, Failure> {
        let step = f64::from(YuragiMotion::DARKROOM);
        let background = page.background;
        let size = self.size;
        let shoot = |room: &Darkroom| {
            room.run(size, YuragiSizes::PATCH_SCALE, [step, step], |ui: &mut Ui| {
                let ctx = ui.ctx().clone();
                background.scope(&ctx, || {
                    let painter = ui.painter().with_clip_rect(Rect::EVERYTHING);
                    paint(&painter, YuragiTheme::current(&ctx));
                });
            })
        };
        while !self.room.is_ready() {}
        // The letters that are new come with the first picture.
        let mut made = shoot(&self.room);
        self.raster.paint(&mut made.textures_delta, &[], 1.0);
        Way::use_in(&self.room.ctx, true);
        let mut made = shoot(&self.room);
        Way::use_in(&self.room.ctx, false);
        self.raster.paint(&mut made.textures_delta, &[], 1.0);
        let view = Rect::from_min_size(Pos2::ZERO, size);
        let reader = SheetReader { ctx: &self.room.ctx, raster: &self.raster, view };
        self.names += 1;
        let part = format!("-{}-", self.names);
        SvgSheet::part(&reader.read("", made.shapes), &part)
    }
}
