//! What is seen in a scene, one by one.

use egui::{Align2, FontId, Galley, Painter, Rect, Stroke, StrokeKind, Vec2};

use super::super::super::data::models::Label;
use super::super::super::data::services::{Figure, Mood};
use super::scene_painter::ScenePainter;
use super::thing_painter::{ThingLook, ThingPainter};
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiRadius, YuragiSwatch, YuragiSwatchColors, YuragiTypography,
};

/// A token at a moment.
pub(super) struct Seen {
    pub key: u32,
    pub frame: Rect,
    pub figure: Figure,
    pub words: String,
    pub colors: YuragiSwatchColors,
    pub opacity: f32,
    /// Its drawing, as it was and as it will be, and how far it is.
    pub drawn: Option<(Label, [Mood; 2], f32)>,
}

impl Seen {
    /// Where the lines arrive: of a drawing, not its name nor its sides.
    pub fn body(&self) -> Rect {
        if self.figure != Figure::Picture {
            return self.frame;
        }
        let bottom = egui::lerp(self.frame.y_range(), YuragiCanvas::THING_TALL);
        let drawing = self.frame.with_max_y(bottom);
        let wide = drawing.height() * YuragiCanvas::THING_WIDE;
        Rect::from_center_size(drawing.center(), Vec2::new(wide, drawing.height()))
    }

    /// The same, for a line that goes up or down: its name is in the way.
    pub fn column(&self) -> Rect {
        Rect::from_x_y_ranges(self.body().x_range(), self.frame.y_range())
    }
}

impl ScenePainter<'_> {
    pub(super) fn token(&self, one: &Seen) {
        let mut painter = self.painter.clone();
        painter.multiply_opacity(one.opacity);
        let scale = self.scale();
        let line = Stroke::new((scale / 2.0).clamp(1.0, 2.0), one.colors.outline);
        let radius = YuragiRadius::CONTROL.min(scale * 2.0);
        match one.figure {
            Figure::Box => {
                painter.rect(one.frame, radius, one.colors.fill, line, StrokeKind::Inside);
            }
            Figure::Round => {
                let radius = one.frame.size().min_elem() / 2.0;
                painter.circle(one.frame.center(), radius, one.colors.fill, line);
            }
            Figure::Frame => {
                painter.rect_stroke(one.frame, radius, line, StrokeKind::Inside);
            }
            Figure::Pill => {
                let radius = one.frame.height() / 2.0;
                painter.rect(one.frame, radius, one.colors.fill, line, StrokeKind::Inside);
            }
            Figure::Picture => self.thing(&painter, one),
            Figure::Words => {}
        }
        self.words(&painter, one);
    }

    /// The drawing of a place. What happens to it changes its colors little by
    /// little.
    fn thing(&self, painter: &Painter, one: &Seen) {
        let Some((label, moods, done)) = one.drawn else { return };
        let bottom = egui::lerp(one.frame.y_range(), YuragiCanvas::THING_TALL);
        let place = one.frame.with_max_y(bottom);
        // Behind it, so that the lines that arrive are not seen through.
        painter.rect_filled(one.body(), 0.0, self.background);
        let look = |mood: Mood| match mood {
            Mood::Rest => ThingLook::Own,
            Mood::Faint => {
                let line = YuragiColors::of(painter.ctx()).divider;
                ThingLook::Faint { line, paper: self.background }
            }
            mood => ThingLook::Tinted(swatch(mood)),
        };
        let [was, will] = moods.map(look);
        if was != will && done < 1.0 {
            ThingPainter::paint(painter, label, place, was);
        }
        let mut painter = painter.clone();
        painter.multiply_opacity(if was == will { 1.0 } else { done });
        ThingPainter::paint(&painter, label, place, will);
    }

    fn words(&self, painter: &Painter, one: &Seen) {
        if one.words.is_empty() {
            return;
        }
        let scale = self.scale();
        // Under its drawing, or in the middle.
        let (place, [wide, tall]) = match one.figure {
            Figure::Picture => {
                let top = egui::lerp(one.frame.y_range(), YuragiCanvas::THING_TALL);
                (one.frame.with_min_y(top), [1.0, 1.0])
            }
            _ => (one.frame, YuragiCanvas::TOKEN_WORDS),
        };
        let room = place.size() * Vec2::new(wide, tall);
        let most = room.y.min(YuragiCanvas::TOKEN_TALL * scale).round();
        let lay_out = |words: &str, size: f32| {
            let font = FontId { size, ..YuragiTypography::LABEL.font() };
            painter.layout_no_wrap(words.to_owned(), font, one.colors.text)
        };
        let fit = |words: &str| {
            let galley = lay_out(words, most);
            let part = (room / galley.size()).min_elem().min(1.0);
            if part < 1.0 { lay_out(words, (most * part).floor().max(1.0)) } else { galley }
        };
        if most < YuragiCanvas::TEXT_VISIBLE {
            return;
        }
        let mut galley = fit(&one.words);
        // Two lines, when that makes the words larger.
        let words = (one.figure != Figure::Picture).then_some(&one.words);
        if let Some((first, rest)) = words.and_then(|words| words.rsplit_once(' ')) {
            let two = fit(&[first, rest].join("\n"));
            let size = |galley: &Galley| {
                galley.job.sections.first().map_or(0.0, |one| one.format.font_id.size)
            };
            if size(&two) > size(&galley) {
                galley = two;
            }
        }
        let corner = Align2::CENTER_CENTER.anchor_size(place.center(), galley.size()).min;
        painter.galley(corner, galley, one.colors.text);
    }
}

/// The color of each mood.
pub(super) const fn swatch(mood: Mood) -> YuragiSwatch {
    match mood {
        Mood::Rest | Mood::Faint => YuragiSwatch::Paper,
        Mood::Look => YuragiSwatch::Amber,
        Mood::Move => YuragiSwatch::Vermilion,
        Mood::Done => YuragiSwatch::Green,
        Mood::Pick => YuragiSwatch::Blue,
    }
}
