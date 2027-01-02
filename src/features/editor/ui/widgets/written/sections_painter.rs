use egui::text::{LayoutJob, TextWrapping};
use egui::{Painter, Rect, Stroke, pos2, vec2};

use super::super::super::super::data::models::{Shape, ShapeKind};
use super::super::super::super::data::services::Sections;
use crate::core::theme::{YuragiCanvas, YuragiHand, YuragiTheme, YuragiTypography};

/// The words of a class or a table: its name in the middle, and its parts one
/// under another, with a line between them.
pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) {
    let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
    let painter = painter.with_clip_rect(frame.intersect(painter.clip_rect()));
    let mut font = YuragiHand::font(painter.ctx(), YuragiTypography::BODY.font());
    font.size *= zoom;
    let line = YuragiTypography::BODY.line * zoom;
    let edge = YuragiCanvas::SECTION * zoom;
    let margin = YuragiCanvas::TEXT_MARGIN * zoom;
    let stroke = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5), colors.outline);
    let mut y = frame.top();
    for (index, part) in Sections::of(&shape.text).into_iter().enumerate() {
        let lines = f32::from(u16::try_from(part.len()).unwrap_or(u16::MAX));
        let bottom = y + lines * line + 2.0 * edge;
        let is_name = index == 0;
        // The name of a table is over a band, with the colors the other way.
        let is_band = is_name && shape.kind == ShapeKind::Table;
        let color = if is_band { colors.fill } else { colors.text };
        if is_band {
            let band = frame.with_max_y(bottom.min(frame.bottom()));
            painter.rect_filled(band.shrink(stroke.width / 2.0), 0.0, colors.text);
        }
        if !is_name {
            painter.hline(frame.x_range(), y, stroke);
        }
        for (row, words) in part.into_iter().enumerate() {
            let mut job = LayoutJob::simple_singleline(words.to_owned(), font.clone(), color);
            job.wrap = TextWrapping::truncate_at_width(frame.width() - 2.0 * margin);
            let words = painter.layout_job(job);
            let left = if is_name {
                frame.center().x - words.size().x / 2.0
            } else {
                frame.left() + margin
            };
            let top = y + edge + row as f32 * line;
            let place = pos2(left, top) + vec2(0.0, (line - words.size().y) / 2.0);
            painter.galley(place, words, color);
        }
        y = bottom;
    }
}
