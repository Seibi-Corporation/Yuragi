use egui::epaint::TextShape;
use egui::{Color32, Vec2};

use super::mark::{Letter, Words};
use crate::core::theme::YuragiWeight;

/// The lines of a text. Nothing when one of its letters is a picture.
pub(super) fn read(text: &TextShape) -> Option<Vec<Words>> {
    let galley = &text.galley;
    let mut glyphs = galley.rows.iter().flat_map(|row| &row.row.glyphs);
    if glyphs.any(|glyph| glyph.is_color) {
        return None;
    }
    // All the texts of a drawing have one look.
    let format = galley.job.sections.first().map(|section| &section.format)?;
    let own = if format.color == Color32::PLACEHOLDER { text.fallback_color } else { format.color };
    let color = text.override_text_color.unwrap_or(own).gamma_multiply(text.opacity_factor);
    let weight = YuragiWeight::of(&format.font_id.family);
    let lines = galley.rows.iter().filter_map(|row| {
        let glyphs = &row.row.glyphs;
        let from = glyphs.iter().position(|glyph| !glyph.chr.is_whitespace())?;
        let to = glyphs.iter().rposition(|glyph| !glyph.chr.is_whitespace())?;
        let glyphs = glyphs.get(from..=to)?;
        let (first, last) = (glyphs.first()?, glyphs.last()?);
        let letters = glyphs
            .iter()
            .map(|glyph| Letter { sign: glyph.chr, at: glyph.pos.x - first.pos.x })
            .collect();
        let start = text.pos + row.pos.to_vec2() + first.pos.to_vec2();
        Some(Words {
            letters,
            start,
            width: last.pos.x + last.advance_width - first.pos.x,
            size: format.font_id.size,
            weight,
            color,
            turn: (text.angle, text.pos + Vec2::ZERO),
        })
    });
    Some(lines.collect())
}
