use egui::{Frame, ScrollArea, Ui};

use super::super::super::super::data::models::{Film, FilmGrip, FilmPiece, SoundClip};
use super::super::super::super::data::services::PulseFinder;
use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiCheck, YuragiNumberField, YuragiText, YuragiTextField,
};
use crate::core::widgets::{YuragiScroll, YuragiScrollEdge};

/// What can be set in the selected sound.
pub struct SoundFields;

impl SoundFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let Some(clip) = state.selected_sound().cloned() else { return };
        // Room for the focus ring, which the edge of the scroll would cut.
        let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
        YuragiScroll::show_to(
            YuragiScrollEdge::Bottom,
            ScrollArea::vertical().auto_shrink(false),
            ui.available_height(),
            ui,
            |ui| {
                inset.show(ui, |ui| fields(ui, texts, state, &clip));
            },
        );
    }
}

fn fields(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, clip: &SoundClip) {
    YuragiText::new(texts.motion_sound_title, YuragiTypography::TITLE_3).show(ui);
    ui.add_space(YuragiSpacing::GAP_8);
    let mut new = clip.clone();
    YuragiTextField::new(texts.motion_sound_name).show(ui, &mut new.name);
    let wide = ui.available_width();
    let volume = YuragiNumberField::new(texts.motion_sound_volume, wide).least(0.0);
    volume.most(SoundClip::LOUDEST).show(ui, &mut new.volume);
    let half = (wide - YuragiSpacing::GAP_8) / 2.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        let fades =
            [(texts.motion_sound_comes, &mut new.comes), (texts.motion_sound_goes, &mut new.goes)];
        for (label, time) in fades {
            let field = YuragiNumberField::new(label, half).least(0.0).most(clip.seconds);
            field.decimals(2).show(ui, time);
        }
    });
    let (mut from, mut to) = (clip.start, clip.end());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        for (label, time) in [(texts.motion_film_from, &mut from), (texts.motion_film_to, &mut to)]
        {
            let field = YuragiNumberField::new(label, half).least(0.0).most(Film::LONGEST);
            field.decimals(2).show(ui, time);
        }
    });
    ui.add_space(YuragiSpacing::GAP_4);
    let press =
        |ui: &mut Ui, words: &str, variant| YuragiButton::new(words, variant).show(ui).clicked();
    let mute = if clip.is_muted { texts.motion_sound_unmute } else { texts.motion_sound_mute };
    if press(ui, mute, YuragiButtonVariant::Secondary) {
        new.is_muted = !clip.is_muted;
    }
    if new != *clip && new.name.len() <= SoundClip::MOST_NAME {
        state.change_sound(|clip| *clip = new);
    }
    let piece = FilmPiece::Sound(clip.id);
    for (grip, by) in [(FilmGrip::Whole, from - clip.start), (FilmGrip::End, to - clip.end())] {
        if by.abs() > Film::FRAME / 2.0 {
            state.nudge_piece(piece, grip, by);
        }
    }
    rhythm(ui, texts, state, clip);
    if press(ui, texts.motion_sound_cut, YuragiButtonVariant::Secondary) {
        state.cut_sound();
    }
    if press(ui, texts.motion_sound_repeat, YuragiButtonVariant::Secondary) {
        state.repeat_piece(piece);
    }
    if press(ui, texts.motion_film_remove, YuragiButtonVariant::Text) {
        state.remove_piece(piece);
    }
}

/// Where the song is tapped with the foot, and who goes with it.
fn rhythm(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, clip: &SoundClip) {
    if YuragiCheck::new(texts.motion_rhythm, clip.pulses.is_some()).show(ui).clicked() {
        state.turn_rhythm();
    }
    let Some(pulses) = &clip.pulses else { return };
    let words = PulseFinder::pace(pulses).map_or_else(
        || texts.motion_rhythm_none.to_owned(),
        |pace| texts.motion_rhythm_pace(&pace.round().to_string()),
    );
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(&words, YuragiTypography::CAPTION).color(muted).show(ui);
    if pulses.is_empty() {
        return;
    }
    for (words, is_each) in [(texts.motion_rhythm_near, false), (texts.motion_rhythm_each, true)] {
        if YuragiButton::new(words, YuragiButtonVariant::Secondary).show(ui).clicked() {
            state.follow_rhythm(is_each);
        }
    }
    ui.add_space(YuragiSpacing::GAP_4);
}
