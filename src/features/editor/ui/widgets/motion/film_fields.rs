use egui::{Rect, Ui};

use super::super::super::super::data::models::{Animation, Film, FilmGrip, FilmPiece, Recipe};
use super::super::super::state::{CurveTarget, EditorState, LibraryState};
use super::animation_fields::{AnimationFields, MoveChoice, move_choices};
use super::film_values::FilmValues;
use super::move_picture::MovePicture;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiNumberField,
    YuragiSelect, YuragiText,
};

/// What can be set in the selected piece of the timeline, without dragging.
pub struct FilmFields;

impl FilmFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
        Self::piece(ui, texts, state, library);
        FilmValues::show(ui, texts, state);
    }

    fn piece(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
        let Some(piece) = state.reel.selected.filter(|_| state.reel.is_open) else { return };
        let is_shown = piece.object().is_some_and(|object| state.selection().contains(object));
        let Some((start, end)) = state.diagram().film().span(piece).filter(|_| is_shown) else {
            return;
        };
        YuragiText::new(texts.motion_film_piece, YuragiTypography::LABEL).show(ui);
        if matches!(piece, FilmPiece::Clip(..)) {
            movement(ui, texts, state, library);
        }
        if let FilmPiece::Point(..) = piece {
            FilmValues::curve(ui, texts, state, library);
            let mut time = start;
            let field = YuragiNumberField::new(texts.motion_film_at, ui.available_width());
            field.least(0.0).most(Film::LONGEST).decimals(2).show(ui, &mut time);
            if (time - start).abs() > Film::FRAME / 2.0 {
                state.nudge_piece(piece, FilmGrip::Whole, time - start);
            }
            remove(ui, texts, state, piece);
            return;
        }
        let width = (ui.available_width() - YuragiSpacing::GAP_8) / 2.0;
        let (mut from, mut to) = (start, end);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
            for (label, time) in
                [(texts.motion_film_from, &mut from), (texts.motion_film_to, &mut to)]
            {
                let field = YuragiNumberField::new(label, width).least(0.0).most(Film::LONGEST);
                field.decimals(2).show(ui, time);
            }
        });
        for (grip, by) in [(FilmGrip::Start, from - start), (FilmGrip::End, to - end)] {
            if by.abs() > Film::FRAME / 2.0 {
                state.nudge_piece(piece, grip, by);
            }
        }
        let was = state.diagram().film().seconds;
        let mut seconds = was;
        let field = YuragiNumberField::new(texts.motion_film_long, ui.available_width());
        field.least(Film::FRAME).most(Film::LONGEST).decimals(2).show(ui, &mut seconds);
        if (seconds - was).abs() > Film::FRAME / 2.0 {
            state.set_film_seconds(seconds);
        }
        remove(ui, texts, state, piece);
    }
}

fn remove(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, piece: FilmPiece) {
    ui.add_space(YuragiSpacing::GAP_4);
    let remove = YuragiButton::new(texts.motion_film_remove, YuragiButtonVariant::Text);
    if remove.show(ui).clicked() {
        state.remove_piece(piece);
    }
    ui.add_space(YuragiSpacing::GAP_12);
}

fn movement(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
    let Some((_, clip)) = state.selected_clip() else { return };
    let mut new = clip.clone();
    let mut choices = move_choices(texts, state.diagram(), library.animations());
    let using = MoveChoice::Recipe(Recipe::Use);
    choices.insert(0, YuragiChoice { value: using, label: texts.motion_use_move });
    let (diagram, kept_ones) = (state.diagram().clone(), library.animations());
    let picture = |ui: &Ui, place: Rect, one: MoveChoice| {
        MovePicture::choice(ui, place, one, &diagram, kept_ones);
    };
    let select = YuragiSelect::new(texts.editor_movement, &choices).pictures(&picture);
    let mut kept = None;
    match select.show(ui, MoveChoice::Recipe(new.animation.recipe)) {
        Some(MoveChoice::Recipe(recipe)) => new.animation = Animation { recipe, ..new.animation },
        Some(MoveChoice::Library(index)) => kept = library.animations().get(index),
        None => {}
    }
    let ways = [
        YuragiChoice { value: false, label: texts.motion_film_in },
        YuragiChoice { value: true, label: texts.motion_film_out },
    ];
    let group = YuragiChoiceGroup::new(texts.motion_film_way, &ways);
    if let Some(goes_out) = group.show(ui, new.goes_out) {
        new.goes_out = goes_out;
    }
    if AnimationFields::curve(ui, texts, library.curves(), &mut new.animation.curve)
        && let Some(piece) = state.reel.selected
    {
        state.edit_curve(CurveTarget::Film(piece), new.animation.curve);
    }
    if let Some(own) = kept {
        let id = state.keep_own(own);
        new.animation.recipe = Recipe::Own(id);
    }
    if state.selected_clip().is_some_and(|(_, clip)| *clip != new) {
        state.change_clip(|clip| *clip = new);
    }
}
