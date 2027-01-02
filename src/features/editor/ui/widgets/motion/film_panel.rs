use egui::{Align, Layout, Rect, ScrollArea, Sense, Ui, pos2, vec2};

use super::super::super::super::data::models::Recipe;
use super::super::super::state::{EditorState, LibraryState};
use super::super::names::help::ToolButton;
use super::animation_fields::{MoveChoice, move_choices};
use super::film_ruler::FilmRuler;
use super::film_tracks::FilmTracks;
use super::film_zoom::FilmZoom;
use super::move_picture::MovePicture;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::{
    YuragiColors, YuragiIcons, YuragiMotion, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::YuragiScroll;
use crate::core::widgets::{YuragiChoice, YuragiIconButton, YuragiSelect, YuragiText};

/// The timeline of the diagram: a track for each object, with its movements.
pub struct FilmPanel;

impl FilmPanel {
    /// As tall as its tracks, up to a part of the window.
    #[must_use]
    pub fn height(state: &EditorState, window: f32) -> f32 {
        let film = state.diagram().film();
        let unfolded = film.tracks.iter().filter(|one| state.reel.unfolded.contains(&one.object));
        let lines: usize = unfolded.map(|track| track.lines.len()).sum();
        let count = |rows: usize| f32::from(u16::try_from(rows).unwrap_or(u16::MAX));
        let sounds = film.sound_rows().len() + usize::from(state.room.voice().is_some());
        let sounds = sounds + usize::from(!film.beats.is_empty());
        let rows = count(film.tracks.len().max(usize::from(sounds == 0))) * YuragiSizes::FILM_ROW
            + count(lines + sounds) * YuragiSizes::FILM_LINE;
        let least = YuragiSizes::CONTROL
            + YuragiSizes::FILM_RULER
            + YuragiSpacing::GAP_16 * 2.0
            + YuragiSpacing::GAP_12
            + YuragiSizes::FILM_ZOOM
            + YuragiSpacing::GAP_8;
        (least + rows).min(window * YuragiSizes::FILM_MOST)
    }

    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
        header(ui, texts, state, library);
        if state.diagram().film().is_empty() && state.room.voice().is_none() {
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
        let [start, end] = state.film_view();
        let ruler = FilmRuler {
            area: Rect::from_min_max(pos2(left, row.top()), pos2(right, row.bottom())),
            start,
            seconds: end - start,
        };
        wheel(ui, state, &ruler);
        ruler.show(ui, texts, state);
        let below = YuragiSizes::FILM_ZOOM + YuragiSpacing::GAP_8;
        let bottom = ui.max_rect().bottom() - below;
        let room = ui.available_height() - below;
        // In a short window the bar goes after the tracks, or they would not fit.
        let is_short = room < YuragiSizes::FILM_ROW + YuragiSpacing::GAP_16 * 2.0;
        let (bottom, room) = if is_short { (bottom + below, room + below) } else { (bottom, room) };
        let wide = ruler.area.x_range();
        let scroll = ScrollArea::vertical().auto_shrink(false).min_scrolled_height(0.0);
        YuragiScroll::show(scroll.max_height(room), ui, |ui| {
            // Room for the focus ring between the numbers and the first bar.
            ui.add_space(YuragiSpacing::GAP_4);
            FilmTracks { ruler }.show(ui, texts, state);
            ui.add_space(YuragiSpacing::GAP_8);
            if is_short {
                FilmZoom::show(ui, texts, state, wide);
                ui.add_space(YuragiSpacing::GAP_8);
            }
        });
        ruler.moment(ui, state.reel.time, bottom);
        if !is_short {
            ui.add_space(YuragiSpacing::GAP_4);
            FilmZoom::show(ui, texts, state, wide);
        }
    }
}

/// The wheel with Ctrl looks closer where the pointer is. To the sides, or with
/// Shift, it goes along.
fn wheel(ui: &Ui, state: &mut EditorState, ruler: &FilmRuler) {
    let room = Rect::from_x_y_ranges(ruler.area.x_range(), ui.max_rect().y_range());
    if !ui.rect_contains_pointer(room) {
        return;
    }
    let Some(pointer) = ui.input(|input| input.pointer.hover_pos()) else { return };
    let (zoom, along) = ui.input(|input| (input.zoom_delta(), input.smooth_scroll_delta().x));
    if (zoom - 1.0).abs() > YuragiMotion::FILM_ZOOM / 2.0 {
        state.zoom_film(ruler.time(pointer.x), zoom);
    }
    if along.abs() > 0.0 {
        let by = along / ruler.scale();
        let [from, to] = state.film_view();
        state.set_film_view([from - by, to - by]);
    }
}

/// Minutes, seconds and hundredths.
pub fn clock(time: f32) -> String {
    let hundredths = (time * f32::from(100_u8)).round() as u32;
    let two = |number: u32| [number / 10, number % 10].map(|digit| digit.to_string()).concat();
    let (minutes, seconds) = (hundredths / 6000, hundredths / 100 % 60);
    [two(minutes), ':'.to_string(), two(seconds), '.'.to_string(), two(hundredths % 100)].concat()
}

/// The first moment, to play, to repeat, and what time it is.
pub fn transport(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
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
}

pub fn times(ui: &mut Ui, texts: &YuragiTexts, state: &EditorState) {
    let [now, all] = [state.reel.time, state.diagram().film().seconds].map(clock);
    let times = texts.motion_film_times(&now, &all);
    YuragiText::new(&times, YuragiTypography::LABEL).show(ui);
}

fn header(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
    let window = ui.available_width();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_4;
        // In the studio they are under the canvas.
        let is_alone = state.studio().is_none();
        if is_alone {
            transport(ui, texts, state);
        }
        sounds(ui, texts, state);
        if is_alone {
            beat_button(ui, texts, state);
            // Apart, or its letters would touch the ring of the one beside.
            ui.add_space(YuragiSpacing::GAP_4);
            if window < YuragiSizes::FILM_TIMES {
                YuragiText::new(&clock(state.reel.time), YuragiTypography::LABEL).show(ui);
            } else {
                times(ui, texts, state);
            }
            ui.add_space(YuragiSpacing::GAP_8);
        } else {
            ui.add_space(YuragiSpacing::GAP_4);
        }
        if state.selected_shapes().next().is_some() {
            add(ui, texts, state, library);
        }
        if is_alone {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = texts.studio_title;
                let studio = ToolButton::new(YuragiIcons::STUDIO, label, YuragiAction::Studio);
                if studio.show(ui, texts).clicked() {
                    state.toggle_studio();
                }
                video_button(ui, texts, state);
            });
        }
    });
}

/// Keeps what is seen as a moment.
pub fn beat_button(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    if YuragiIconButton::new(YuragiIcons::BEAT, texts.beats_add).show(ui).clicked() {
        state.add_beat();
    }
}

/// Opens the window that makes a video.
pub fn video_button(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let video = ToolButton::new(YuragiIcons::VIDEO, texts.video_title, YuragiAction::Video);
    if video.show(ui, texts).clicked() {
        state.video.open();
    }
}

fn add(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
    let film = state.diagram().film();
    let is_new = state.selected_shapes().any(|shape| film.track(shape.id).is_none());
    if is_new {
        let add = YuragiIconButton::new(YuragiIcons::PLUS, texts.motion_film_add);
        if add.show(ui).clicked() {
            state.add_to_film();
        }
        ui.add_space(YuragiSpacing::GAP_4);
    }
    add_clip(ui, texts, state, library);
}

/// To bring a sound, and to record a voice.
fn sounds(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    if YuragiIconButton::new(YuragiIcons::SOUND, texts.motion_sound_add).show(ui).clicked() {
        state.room.want();
    }
    let is_live = state.room.voice().is_some();
    let words = if is_live { texts.motion_voice_stop } else { texts.motion_voice_start };
    let icon = if is_live { YuragiIcons::STOP } else { YuragiIcons::MICROPHONE };
    if YuragiIconButton::new(icon, words).selected(is_live).show(ui).clicked() {
        if is_live {
            state.finish_voice();
        } else {
            state.record_voice(texts.motion_voice_name);
        }
    }
}

/// A list that adds what is chosen, and goes back to its name.
fn add_clip(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
    let mut choices = vec![YuragiChoice { value: None, label: texts.motion_film_add_clip }];
    let using = MoveChoice::Recipe(Recipe::Use);
    choices.push(YuragiChoice { value: Some(using), label: texts.motion_use_move });
    let moves = move_choices(texts, state.diagram(), library.animations());
    choices.extend(
        moves.into_iter().map(|one| YuragiChoice { value: Some(one.value), label: one.label }),
    );
    let (diagram, kept) = (state.diagram().clone(), library.animations());
    let picture = |ui: &Ui, place: Rect, one: Option<MoveChoice>| {
        if let Some(one) = one {
            MovePicture::choice(ui, place, one, &diagram, kept);
        }
    };
    let select = YuragiSelect::new(texts.motion_film_add_clip, &choices).pictures(&picture);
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
