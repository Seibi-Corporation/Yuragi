use std::f32::consts::TAU;
use std::sync::Arc;

use egui::{Context, FontId, Id, Painter, Rect, Stroke, Vec2, pos2};

use super::super::super::super::data::models::{Diagram, Shape, Tech, TechMove};
use super::super::super::super::data::services::{LogoPack, TechPlaces, picture_of};
use super::super::drawing::canvas_overlay::picture;
use super::super::names::tech_names::tech_sign;
use super::thing_painter::{ThingLook, ThingPainter};
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiMotion, YuragiSwatch, YuragiSwatchColors, YuragiTheme,
    YuragiTypography,
};

/// The logos of the person.
#[derive(Clone, Default)]
struct Pack(Option<Arc<LogoPack>>);

/// A logo that was drawn already, or that the pack does not have.
type Kept = Option<Arc<Diagram>>;

/// Paints the card of a technology: its logo, or the sign of its kind.
pub struct TechPainter;

impl TechPainter {
    pub fn use_pack(ctx: &Context, pack: Option<Arc<LogoPack>>) {
        ctx.data_mut(|data| data.insert_temp(Id::unique("yuragi_logo_pack"), Pack(pack)));
    }

    pub fn pack(ctx: &Context) -> Option<Arc<LogoPack>> {
        ctx.data(|data| data.get_temp::<Pack>(Id::unique("yuragi_logo_pack")))?.0
    }

    /// From now on the cards move, or rest.
    pub fn set_alive(ctx: &Context, is_alive: bool) {
        ctx.data_mut(|data| data.insert_temp(Id::unique("yuragi_tech_alive"), is_alive));
    }

    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect) {
        let Some(tech) = &shape.tech else { return };
        let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
        let zoom = frame.size().min_elem() / YuragiCanvas::TECH[0];
        let places = TechPlaces::of(tech, frame);
        let is_tinted = !tech.has_card && shape.swatch != YuragiSwatch::Paper;
        let look = if is_tinted { ThingLook::Tinted(shape.swatch) } else { ThingLook::Own };
        Self::logo(painter, tech, places.drawing, colors, look);
        // Without its box, the words are on the canvas.
        let ink = if tech.has_card { colors.text } else { YuragiColors::of(painter.ctx()).text };
        let font = YuragiTypography::LABEL.font();
        let font = FontId { size: font.size * zoom, ..font };
        if font.size < YuragiCanvas::TEXT_VISIBLE {
            return;
        }
        let words = painter.layout(tech.name.clone(), font, ink, places.name.width());
        let top = places.name.center().y - words.size().y / 2.0;
        let corner = pos2(frame.center().x - words.size().x / 2.0, top);
        if is_tinted && tech.thing.is_none() {
            // A logo keeps its colors: the one of the person goes under its name.
            let line = pos2(corner.x, corner.y + words.size().y);
            let size = Vec2::new(words.size().x, YuragiCanvas::OUTLINE * 2.0 * zoom);
            painter.rect_filled(Rect::from_min_size(line, size), 0.0, colors.outline);
        }
        painter.galley(corner, words, ink);
    }

    /// Only its logo, as it is now.
    pub fn logo(
        painter: &Painter,
        tech: &Tech,
        place: Rect,
        colors: YuragiSwatchColors,
        look: ThingLook,
    ) {
        let ctx = painter.ctx();
        let theme = YuragiTheme::current(ctx);
        let sign = tech.thing.unwrap_or(tech_sign(tech.kind));
        let ink = picture_of(sign).swatch.colors(theme).outline;
        let is_alive = ctx.data(|data| {
            data.get_temp::<bool>(Id::unique("yuragi_tech_alive")).unwrap_or_default()
        });
        let mut now = place;
        if is_alive && tech.movement != TechMove::Still && !YuragiMotion::is_reduced(ctx) {
            let time = ctx.input(|input| input.time) / YuragiMotion::TECH_TURN;
            // Each one in its own moment, as leaves.
            let across = place.center().x + place.center().y;
            let apart = f64::from(across / YuragiCanvas::TECH[0]);
            let part = (time + apart).rem_euclid(1.0) as f32;
            now = moved(
                painter,
                tech.movement,
                place,
                part,
                Stroke::new(place.size().min_elem() * YuragiCanvas::TECH_LINE, ink),
            );
            ctx.request_repaint();
        }
        match Self::drawn(ctx, tech, colors) {
            Some(logo) => picture(painter, &logo, now, theme),
            None => ThingPainter::paint(painter, sign, now, look),
        }
    }

    /// The parts of its drawing, as they are seen with a color.
    pub fn parts(ctx: &Context, tech: &Tech, swatch: YuragiSwatch) -> Arc<Diagram> {
        let theme = YuragiTheme::current(ctx);
        let paper = YuragiSwatch::Paper.colors(theme);
        Self::drawn(ctx, tech, paper).unwrap_or_else(|| {
            let is_own = tech.has_card || swatch == YuragiSwatch::Paper;
            let look = if is_own { ThingLook::Own } else { ThingLook::Tinted(swatch) };
            let sign = tech.thing.unwrap_or(tech_sign(tech.kind));
            Arc::new(ThingPainter::draw(sign, look, theme))
        })
    }

    fn drawn(ctx: &Context, tech: &Tech, colors: YuragiSwatchColors) -> Kept {
        // What has a drawing of the app is not a technology.
        let pack = Self::pack(ctx).filter(|_| tech.thing.is_none())?;
        let ink = colors.text.to_array();
        let id = Id::unique(("yuragi_logo", &tech.name, ink, Arc::as_ptr(&pack) as usize));
        if let Some(kept) = ctx.data(|data| data.get_temp::<Kept>(id)) {
            return kept;
        }
        let logo = pack.find(&tech.name).and_then(|logo| logo.draw(colors.text, colors.fill));
        let logo = logo.map(Arc::new);
        ctx.data_mut(|data| data.insert_temp(id, logo.clone()));
        logo
    }
}

/// Where the logo is at a part of its turn, with what goes around it.
fn moved(painter: &Painter, movement: TechMove, place: Rect, part: f32, line: Stroke) -> Rect {
    let reach = YuragiMotion::TECH_REACH;
    let side = place.size().min_elem();
    let wave = (part * TAU).sin();
    let up = |by: f32| place.translate(Vec2::new(0.0, -by * place.height()));
    match movement {
        TechMove::Float => up(wave * reach),
        TechMove::Bounce => up(wave.abs() * 2.0 * reach),
        TechMove::Beat => place.scale_from_center(1.0 + wave.max(0.0).powi(2) * 2.0 * reach),
        TechMove::Orbit => {
            const DOTS: [f32; 3] = [0.0, 1.0, 2.0];
            for dot in DOTS {
                let angle = (part + dot / DOTS.len() as f32) * TAU;
                let center = place.center() + Vec2::angled(angle) * side * YuragiCanvas::TECH_ORBIT;
                painter.circle_filled(center, line.width * 2.0, line.color);
            }
            place
        }
        TechMove::Waves => {
            for late in [0.0, 0.5] {
                let part = (part + late).rem_euclid(1.0);
                let radius = side * egui::lerp(0.5..=YuragiCanvas::TECH_ORBIT, part);
                let color = line.color.gamma_multiply(1.0 - part);
                painter.circle_stroke(place.center(), radius, Stroke::new(line.width, color));
            }
            place
        }
        TechMove::Still => place,
    }
}
