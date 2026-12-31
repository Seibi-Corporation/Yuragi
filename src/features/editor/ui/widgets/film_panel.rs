use egui::{Rect, ScrollArea, Sense, Ui, pos2, vec2};

use super::super::state::{EditorState, LibraryState};
use super::animation_fields::{MoveChoice, move_choices};
use super::film_ruler::FilmRuler;
use super::film_tracks::FilmTracks;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiIconButton, YuragiSelect, YuragiText,
};

/// The timeline of the diagram: a track for each object, with its movements.
pub struct FilmPanel;

impl FilmPanel {
    /// As tall as its tracks, up to a part of the window.
    #[must_use]
    pub fn height(state: &EditorState, window: f32) -> f32 {
        let rows = state.diagram().film().tracks.len().max(1);
        let rows = f32::from(u16::try_from(rows).unwrap_or(u16::MAX));
        let all = YuragiSizes::CONTROL
            + YuragiSizes::FILM_RULER
            + rows * YuragiSizes::FILM_ROW
            + YuragiSpacing::GAP_16 * 2.0
            + YuragiSpacing::GAP_12;
        all.min(window * YuragiSizes::FILM_MOST)
    }

    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
        header(ui, texts, state, library);
        ui.add_space(YuragiSpacing::GAP_4);
        if state.diagram().film().is_empty() {
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::body(texts.motion_film_empty).color(muted).show(ui);
            return;
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let size = vec2(ui.available_width(), YuragiSizes::FILM_RULER);
        let (row, _) = ui.allocate_exact_size(size, Sense::hover());
        // Room at both ends for the pieces and for the knob of the moment.
        let left = row.left() + YuragiSizes::FILM_NAMES + YuragiSizes::FILM_EDGE;
        let right = row.right() - YuragiSpacing::GAP_16;
        let ruler = FilmRuler {
            area: Rect::from_min_max(pos2(left, row.top()), pos2(right, row.bottom())),
            seconds: state.diagram().film().seconds,
        };
        ruler.show(ui, texts, state);
        let bottom = ui.max_rect().bottom();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            // Room for the focus ring between the numbers and the first bar.
            ui.add_space(YuragiSpacing::GAP_4);
            FilmTracks { ruler }.show(ui, texts, state);
            ui.add_space(YuragiSpacing::GAP_8);
        });
        ruler.moment(ui, state.reel.time, bottom);
    }
}

/// Minutes, seconds and hundredths.
pub fn clock(time: f32) -> String {
    let hundredths = (time * f32::from(100_u8)).round() as u32;
    let two = |number: u32| [number / 10, number % 10].map(|digit| digit.to_string()).concat();
    let (minutes, seconds) = (hundredths / 6000, hundredths / 100 % 60);
    [two(minutes), ':'.to_string(), two(seconds), '.'.to_string(), two(hundredths % 100)].concat()
}

fn header(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        if YuragiIconButton::new(YuragiIcons::START, texts.motion_film_start).show(ui).clicked() {
            state.go_to(0.0);
        }
        let is_playing = state.reel.is_playing;
        let (icon, words) = if is_playing {
            (YuragiIcons::PAUSE, texts.motion_film_pause)
        } else {
            (YuragiIcons::PLAY, texts.motion_film_play)
        };
        if YuragiIconButton::new(icon, words).show(ui).clicked() {
            state.play_film(!is_playing);
        }
        let repeat = YuragiIconButton::new(YuragiIcons::REPEAT, texts.motion_film_repeat);
        if repeat.selected(state.reel.repeats).show(ui).clicked() {
            state.reel.repeats = !state.reel.repeats;
        }
        let [now, all] = [state.reel.time, state.diagram().film().seconds].map(clock);
        let times = texts.motion_film_times(&now, &all);
        YuragiText::new(&times, YuragiTypography::LABEL).show(ui);
        if state.selected_shapes().next().is_none() {
            return;
        }
        let film = state.diagram().film();
        let is_new = state.selected_shapes().any(|shape| film.track(shape.id).is_none());
        if is_new {
            let add = YuragiButton::new(texts.motion_film_add, YuragiButtonVariant::Secondary);
            if add.compact().show(ui).clicked() {
                state.add_to_film();
            }
        }
        add_clip(ui, texts, state, library);
    });
}

/// A list that adds what is chosen, and goes back to its name.
fn add_clip(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
    let mut choices = vec![YuragiChoice { value: None, label: texts.motion_film_add_clip }];
    let moves = move_choices(texts, state.diagram(), library.animations());
    choices.extend(
        moves.into_iter().map(|one| YuragiChoice { value: Some(one.value), label: one.label }),
    );
    let select = YuragiSelect::new(texts.motion_film_add_clip, &choices);
    match select.inline().show(ui, None).flatten() {
        Some(MoveChoice::Recipe(recipe)) => state.add_clip(recipe),
        Some(MoveChoice::Library(index)) => {
            if let Some(own) = library.animations().get(index) {
                state.add_own_clip(own);
            }
        }
        None => {}
    }
}
