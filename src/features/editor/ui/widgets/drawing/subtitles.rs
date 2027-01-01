use egui::text::{LayoutJob, TextWrapping};
use egui::{Align, Painter, Rect, pos2, vec2};

use super::super::super::super::data::models::Film;
use crate::core::theme::{
    YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTheme,
    YuragiTypography,
};

/// The words of a beat, under the drawing. They are also in the videos.
pub struct Subtitles;

impl Subtitles {
    pub fn paint(painter: &Painter, film: &Film, time: f32, view: Rect) {
        let Some(beat) = film.beat_at(time).filter(|beat| !beat.words.trim().is_empty()) else {
            return;
        };
        // They come and go softly, and the last ones stay until the end.
        let is_last = beat.end() >= film.seconds;
        let left = if is_last { f32::INFINITY } else { beat.end() - time };
        let passed = if beat.start <= 0.0 { f32::INFINITY } else { time - beat.start };
        let seen = (passed.min(left) / YuragiMotion::BEAT_WORDS).clamp(0.0, 1.0);
        // As large as the picture asks, and never too small to be read.
        let scale = (view.height() / YuragiSizes::SUBTITLES_VIEW).clamp(0.5, 2.0);
        let size = YuragiTypography::TITLE_3.size * scale;
        let font = egui::FontId { size, ..YuragiTypography::TITLE_3.font() };
        let colors = YuragiColors::for_theme(YuragiTheme::Light).primary;
        let ink = colors.text;
        let mut words = LayoutJob::simple(
            beat.words.trim().to_owned(),
            font,
            ink,
            view.width() * YuragiSizes::SUBTITLES_WIDE,
        );
        words.halign = Align::Center;
        words.wrap = TextWrapping { max_rows: ROWS, ..words.wrap };
        let galley = painter.layout_job(words);
        let margin = vec2(YuragiSpacing::GAP_16, YuragiSpacing::GAP_8) * scale;
        let bottom = view.bottom() - view.height() * YuragiSizes::SUBTITLES_UP;
        let room = galley.size() + margin * 2.0;
        let corner = pos2(view.center().x - room.x / 2.0, bottom - room.y);
        let place = Rect::from_min_size(corner, room);
        let mut painter = painter.clone();
        painter.multiply_opacity(seen);
        // Dark and nearly solid: they are read over any drawing.
        let back = colors.rest.gamma_multiply(YuragiSizes::SUBTITLES_SOLID);
        painter.rect_filled(place, YuragiRadius::CONTROL, back);
        painter.galley(pos2(place.center().x, place.top() + margin.y), galley, ink);
    }
}

const ROWS: usize = 3;
