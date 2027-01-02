use egui::{Frame, ScrollArea, Ui};

use super::super::super::super::data::models::{Beat, Film, FilmGrip, FilmPiece};
use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiNumberField, YuragiText, YuragiTextField,
};
use crate::core::widgets::{YuragiScroll, YuragiScrollEdge};

/// What can be set in the selected beat.
pub struct BeatFields;

/// How many lines its words and its notes have room for.
const ROWS: [usize; 2] = [2, 3];

impl BeatFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let Some(beat) = state.selected_beat().cloned() else { return };
        // Room for the focus ring, which the edge of the scroll would cut.
        let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
        // In a very low window, a field of several lines would never be whole.
        let is_low = ui.available_height() < YuragiSizes::SEVERAL_LINES;
        let rows = if is_low { [1, 1] } else { ROWS };
        YuragiScroll::show_to(
            YuragiScrollEdge::Bottom,
            ScrollArea::vertical().auto_shrink(false),
            ui.available_height(),
            ui,
            |ui| {
                inset.show(ui, |ui| fields(ui, texts, state, &beat, rows));
            },
        );
    }
}

fn fields(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    beat: &Beat,
    rows: [usize; 2],
) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.beats_title, YuragiTypography::TITLE_3).show(ui);
    YuragiText::new(texts.beats_hint, YuragiTypography::CAPTION).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_8);
    let mut new = beat.clone();
    for (label, rows, text) in
        [(texts.beats_words, rows[0], &mut new.words), (texts.beats_note, rows[1], &mut new.note)]
    {
        let field = YuragiTextField::new(label);
        if rows > 1 { field.rows(rows) } else { field }.show(ui, text);
    }
    YuragiText::new(texts.beats_camera, YuragiTypography::LABEL).show(ui);
    let press = |ui: &mut Ui, words: &str, variant, icon| {
        YuragiButton::new(words, variant).icon(icon).show(ui).clicked()
    };
    if press(ui, texts.beats_look, YuragiButtonVariant::Secondary, YuragiIcons::FIT) {
        new.look_at(Some(state.camera.seen()));
    }
    if let Some(frame) = beat.frame() {
        if press(ui, texts.beats_go, YuragiButtonVariant::Text, YuragiIcons::SEARCH) {
            state.camera.glide(|camera| camera.film(frame));
        }
        if press(ui, texts.beats_still, YuragiButtonVariant::Text, YuragiIcons::CLOSE) {
            new.look_at(None);
        }
        let travel = YuragiNumberField::new(texts.beats_travel, ui.available_width());
        travel.least(0.0).most(Beat::LONGEST_TRAVEL).decimals(1).show(ui, &mut new.travel);
    }
    let half = (ui.available_width() - YuragiSpacing::GAP_8) / 2.0;
    let (mut from, mut to) = (beat.start, beat.end());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        for (label, time) in [(texts.motion_film_from, &mut from), (texts.motion_film_to, &mut to)]
        {
            let field = YuragiNumberField::new(label, half).least(0.0).most(Film::LONGEST);
            field.decimals(2).show(ui, time);
        }
    });
    let fits = new.words.len() <= Beat::MOST_WORDS && new.note.len() <= Beat::MOST_WORDS;
    if new != *beat && fits {
        state.change_beat(|beat| *beat = new);
    }
    let piece = FilmPiece::Beat(beat.id);
    for (grip, by) in [(FilmGrip::Whole, from - beat.start), (FilmGrip::End, to - beat.end())] {
        if by.abs() > Film::FRAME / 2.0 {
            state.nudge_piece(piece, grip, by);
        }
    }
    ui.add_space(YuragiSpacing::GAP_4);
    if press(ui, texts.beats_remove, YuragiButtonVariant::Text, YuragiIcons::DELETE) {
        state.remove_piece(piece);
    }
}
