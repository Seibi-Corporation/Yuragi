use egui::{Align2, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::super::super::super::data::models::{Beat, FilmPiece};
use super::super::super::state::EditorState;
use super::film_panel::clock;
use super::film_pieces::FilmPieces;
use super::film_tracks::{FilmTracks, in_names};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::{YuragiFocusRing, YuragiText};

/// The row of the beats, each one with its words.
pub struct FilmBeats<'a> {
    pub tracks: &'a FilmTracks,
}

impl FilmBeats<'_> {
    pub fn show(&self, ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let beats = state.diagram().film().beats.clone();
        if beats.is_empty() {
            return;
        }
        let colors = YuragiColors::of(ui.ctx());
        let size = vec2(ui.available_width(), YuragiSizes::FILM_LINE);
        let (row, _) = ui.allocate_exact_size(size, Sense::hover());
        let names = row.with_max_x(row.left() + YuragiSizes::FILM_NAMES);
        let mut label = in_names(ui, names);
        YuragiText::new(texts.beats_title, YuragiTypography::LABEL).truncated().show(&mut label);
        let line = Stroke::new(YuragiBorders::THIN, colors.divider);
        ui.painter().hline(row.x_range(), row.bottom(), line);
        let inner = self.tracks.in_times(ui, row);
        for (index, beat) in beats.iter().enumerate() {
            self.beat(&inner, texts, state, (index + 1, beat), row);
        }
    }

    fn beat(
        &self,
        ui: &Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        (number, beat): (usize, &Beat),
        row: egui::Rect,
    ) {
        let colors = YuragiColors::of(ui.ctx());
        let ruler = &self.tracks.ruler;
        let place = self.tracks.place(row, beat.start, beat.end(), YuragiSpacing::GAP_4);
        // Apart from the next one, or it would be under its ring.
        let apart = YuragiSpacing::GAP_8.min(place.width() / 2.0);
        let place = place.with_max_x(place.right() - apart);
        let piece = FilmPiece::Beat(beat.id);
        let number = number.to_string();
        let said = texts.beats_one(&number, &clock(beat.start), &clock(beat.end()));
        let response = FilmPieces::interact(ui, place, piece, &said, state);
        let is_selected = state.reel.selected == Some(piece);
        let (fill, text) = if response.hovered() {
            (colors.hover, colors.text)
        } else {
            (colors.warning.fill, colors.warning.text)
        };
        let edge = if is_selected {
            Stroke::new(YuragiCanvas::CONNECTOR, colors.selection)
        } else {
            Stroke::new(YuragiBorders::THIN, colors.border)
        };
        let painter = ruler.painter(ui);
        painter.rect(place, YuragiRadius::CONTROL, fill, edge, StrokeKind::Inside);
        let inside = painter
            .with_clip_rect(place.shrink(YuragiSpacing::GAP_4).intersect(painter.clip_rect()));
        // What is read under the drawing says which one it is, or its number.
        let words = if beat.words.is_empty() { number } else { beat.in_one_line() };
        let left = place.left().max(ruler.area.left()) + YuragiSpacing::GAP_8;
        let font = YuragiTypography::CAPTION.font();
        inside.text(pos2(left, place.center().y), Align2::LEFT_CENTER, words, font, text);
        FilmPieces::answer(ui, ruler, &response, place, piece, state);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    }
}
