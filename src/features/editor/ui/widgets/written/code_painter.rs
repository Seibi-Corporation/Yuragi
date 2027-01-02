use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Color32, FontId, Galley, Painter, Rect, Ui, Vec2, pos2, vec2};

use super::super::super::super::data::models::Shape;
use super::super::super::super::data::services::{CodeWord, CodeWords};
use crate::core::theme::{YuragiCanvas, YuragiColors, YuragiSwatch, YuragiTheme, YuragiTypography};

/// How large a figure has to be for its code, at 100 %.
pub fn size(code: &str) -> Vec2 {
    let lines = CodeWords::lines(code);
    let longest = lines.iter().map(|line| line.chars().count()).max().unwrap_or_default();
    let count = |one: usize| f32::from(u16::try_from(one).unwrap_or(u16::MAX));
    let margin = Vec2::splat(2.0 * YuragiCanvas::TEXT_MARGIN);
    let wide = count(longest) * YuragiCanvas::CODE_LETTER;
    vec2(wide, count(lines.len().max(1)) * YuragiTypography::CODE.line) + margin
}

/// The color of each kind of word. If it is not read well over the figure, it
/// has the one of the rest.
fn color(word: CodeWord, shape: &Shape, theme: YuragiTheme) -> Color32 {
    let own = shape.swatch.colors(theme);
    let swatch = match word {
        CodeWord::Plain => return own.text,
        CodeWord::Order => YuragiSwatch::Vermilion,
        CodeWord::Value => YuragiSwatch::Green,
        CodeWord::Kind => YuragiSwatch::Blue,
        CodeWord::Note => YuragiSwatch::Amber,
    };
    let wanted = swatch.colors(theme).outline;
    let is_read = YuragiColors::contrast(wanted, own.fill) >= YuragiCanvas::READABLE;
    if is_read { wanted } else { own.text }
}

fn font(zoom: f32) -> FontId {
    let mut font = YuragiTypography::CODE.font();
    font.size *= zoom;
    font
}

/// The same as `paint`, for the field where it is written.
pub fn lay_out(ui: &Ui, shape: &Shape, code: &str, zoom: f32) -> Arc<Galley> {
    let theme = YuragiTheme::current(ui.ctx());
    let format = |color| TextFormat {
        font_id: font(zoom),
        line_height: Some(YuragiTypography::CODE.line * zoom),
        color,
        valign: Align::Center,
        ..TextFormat::default()
    };
    let mut job = LayoutJob::default();
    let lines: Vec<_> = code.split('\n').map(str::to_owned).collect();
    for (row, pieces) in CodeWords::read(&lines).into_iter().enumerate() {
        if row > 0 {
            job.append("\n", 0.0, format(color(CodeWord::Plain, shape, theme)));
        }
        for (word, text) in pieces {
            job.append(text, 0.0, format(color(word, shape, theme)));
        }
    }
    if job.text.is_empty() {
        job.append("", 0.0, format(color(CodeWord::Plain, shape, theme)));
    }
    ui.painter().layout_job(job)
}

pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) {
    let theme = YuragiTheme::current(painter.ctx());
    let painter = painter.with_clip_rect(frame.intersect(painter.clip_rect()));
    let font = font(zoom);
    let line = YuragiTypography::CODE.line * zoom;
    let start = frame.min + Vec2::splat(YuragiCanvas::TEXT_MARGIN * zoom);
    let lines = CodeWords::lines(&shape.text);
    for (row, pieces) in CodeWords::read(&lines).into_iter().enumerate() {
        let mut x = start.x;
        let y = start.y + row as f32 * line;
        if y > frame.bottom() {
            break;
        }
        // Each piece apart, so that it keeps its color in every file.
        for (word, text) in pieces {
            let color = color(word, shape, theme);
            let galley = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
            let wide = galley.size().x;
            let place = pos2(x, y + (line - galley.size().y) / 2.0);
            if !text.trim().is_empty() {
                painter.galley(place, galley, color);
            }
            x += wide;
        }
    }
}
