use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use super::super::super::super::data::models::{Clip, FilmPiece, ObjectId, Recipe, Track};
use super::super::super::state::EditorState;
use super::super::names::editor_names::{recipe_name, short_name};
use super::film_beats::FilmBeats;
use super::film_curves::{FilmCurves, property_name};
use super::film_panel::clock;
use super::film_pieces::FilmPieces;
use super::film_ruler::FilmRuler;
use super::film_sounds::FilmSounds;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiIcons, YuragiRadius, YuragiSizes,
    YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{YuragiFocusRing, YuragiIconButton, YuragiText};

/// One row for each object, with its bar and its movements.
pub struct FilmTracks {
    pub ruler: FilmRuler,
}

impl FilmTracks {
    pub fn show(&self, ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        FilmBeats { tracks: self }.show(ui, texts, state);
        for track in state.diagram().film().tracks.clone() {
            let size = vec2(ui.available_width(), YuragiSizes::FILM_ROW);
            let (row, _) = ui.allocate_exact_size(size, Sense::hover());
            self.row(ui, texts, state, &track, row);
            if state.reel.unfolded.contains(&track.object) {
                self.lines(ui, texts, state, &track);
            }
        }
        FilmSounds { tracks: self }.show(ui, texts, state);
        if ui.input(|input| input.pointer.any_released()) && state.carried_piece().is_some() {
            state.leave_piece();
        }
    }

    /// The values of an object, one under another.
    fn lines(&self, ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, track: &Track) {
        let Some(shape) = state.diagram().shape(track.object) else { return };
        let name = short_name(shape, texts);
        for line in &track.lines {
            let size = vec2(ui.available_width(), YuragiSizes::FILM_LINE);
            let (row, _) = ui.allocate_exact_size(size, Sense::hover());
            let muted = YuragiColors::of(ui.ctx()).muted;
            let names = row.with_max_x(row.left() + YuragiSizes::FILM_NAMES);
            let names = names.with_min_x(names.left() + UNFOLD);
            let mut label = in_names(ui, names);
            let words = property_name(line.property, texts);
            YuragiText::new(words, YuragiTypography::CAPTION)
                .color(muted)
                .truncated()
                .show(&mut label);
            let divider = Stroke::new(YuragiBorders::THIN, YuragiColors::of(ui.ctx()).divider);
            ui.painter().hline(row.x_range(), row.bottom(), divider);
            let inner = self.in_times(ui, row);
            let curves = FilmCurves { ruler: self.ruler, object: track.object, name: &name };
            curves.show(&inner, texts, state, line, row);
        }
    }

    /// What is out of the stretch is not seen, but for a little room for the
    /// points and the rings at its ends.
    pub fn in_times(&self, ui: &mut Ui, row: Rect) -> Ui {
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(row));
        let room = self.ruler.area.expand(YuragiSpacing::GAP_16).x_range();
        let clip = Rect::from_x_y_ranges(room, ui.clip_rect().y_range());
        inner.set_clip_rect(clip.intersect(ui.clip_rect()));
        inner
    }

    fn row(
        &self,
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        track: &Track,
        row: Rect,
    ) {
        let colors = YuragiColors::of(ui.ctx());
        let Some(shape) = state.diagram().shape(track.object) else { return };
        let name = short_name(shape, texts);
        let mut names = row.with_max_x(row.left() + YuragiSizes::FILM_NAMES);
        if !track.lines.is_empty() {
            unfold(ui, texts, state, (track.object, &name), names);
            names.min.x += UNFOLD;
        }
        let mut label = in_names(ui, names);
        YuragiText::new(&name, YuragiTypography::LABEL).truncated().show(&mut label);
        let line = Stroke::new(YuragiBorders::THIN, colors.divider);
        ui.painter().hline(row.x_range(), row.bottom(), line);

        let ui = &self.in_times(ui, row);
        let bar = self.place(row, track.start, track.end, YuragiSpacing::GAP_4 / 2.0);
        let piece = FilmPiece::Bar(track.object);
        let words = texts.motion_film_bar(&name, &clock(track.start), &clock(track.end));
        let response = FilmPieces::interact(ui, bar, piece, &words, state);
        let is_selected = state.reel.selected == Some(piece);
        let edge = if is_selected { colors.selection } else { colors.border };
        let fill = if response.hovered() { colors.hover } else { colors.background };
        let thick = if is_selected { YuragiCanvas::CONNECTOR } else { YuragiBorders::THIN };
        let edge = Stroke::new(thick, edge);
        self.ruler.painter(ui).rect(bar, YuragiRadius::CONTROL, fill, edge, StrokeKind::Inside);
        FilmPieces::answer(ui, &self.ruler, &response, bar, piece, state);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);

        for clip in &track.clips {
            self.clip(ui, texts, state, (track, &name), clip, row);
        }
    }

    /// Where a stretch of time is in a row.
    pub fn place(&self, row: Rect, start: f32, end: f32, gap: f32) -> Rect {
        let (left, right) = (self.ruler.x(start), self.ruler.x(end));
        // A very short one can still be taken.
        let right = right.max(left + YuragiSizes::FILM_EDGE);
        Rect::from_x_y_ranges(left..=right, (row.top() + gap)..=(row.bottom() - gap))
    }

    fn clip(
        &self,
        ui: &Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        (track, name): (&Track, &str),
        clip: &Clip,
        row: Rect,
    ) {
        let colors = YuragiColors::of(ui.ctx());
        let gap = (YuragiSizes::FILM_ROW - YuragiSizes::FILM_CLIP) / 2.0;
        let place = self.place(row, clip.start, clip.end(), gap);
        let piece = FilmPiece::Clip(track.object, clip.id);
        let own = clip.animation.own().and_then(|id| state.diagram().animations().get(&id));
        let movement = match (own, clip.animation.recipe) {
            (Some(own), Recipe::Own(_)) => own.name.clone(),
            (_, recipe) => recipe_name(recipe, texts).to_owned(),
        };
        let movement = if clip.goes_out { texts.motion_film_goes_out(&movement) } else { movement };
        let words = texts.motion_film_clip(&movement, name, &clock(clip.start), &clock(clip.end()));
        let response = FilmPieces::interact(ui, place, piece, &words, state);
        let is_selected = state.reel.selected == Some(piece);
        let (fill, text) = if is_selected {
            (colors.accent.rest, colors.accent.text)
        } else if response.hovered() {
            (colors.primary.hover, colors.primary.text)
        } else {
            (colors.primary.rest, colors.primary.text)
        };
        let painter = self.ruler.painter(ui);
        painter.rect_filled(place, YuragiRadius::CONTROL / 2.0, fill);
        let painter = painter.with_clip_rect(place.intersect(painter.clip_rect()));
        // A small slope says if it comes in or goes out, besides the words.
        let (low, high) = (place.bottom() - YuragiCanvas::LIGHT_GAP * 2.0, place.top());
        let high = high + YuragiCanvas::LIGHT_GAP * 2.0;
        let (from, to) = if clip.goes_out { (high, low) } else { (low, high) };
        let left = place.left() + YuragiSpacing::GAP_4;
        let wide = YuragiSizes::FILM_EDGE;
        let slope = [pos2(left, from), pos2(left + wide, to)];
        if place.width() >= wide * 2.0 {
            painter.line_segment(slope, Stroke::new(YuragiCanvas::CONNECTOR, text));
        }
        let words = pos2(left + wide + YuragiSpacing::GAP_4, place.center().y);
        let font = YuragiTypography::CAPTION.font();
        painter.text(words, Align2::LEFT_CENTER, movement, font, text);
        FilmPieces::answer(ui, &self.ruler, &response, place, piece, state);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL / 2.0);
    }
}

/// The room of what shows the values, with the one of its focus ring.
const UNFOLD: f32 = YuragiSizes::CONTROL_SMALL + YuragiSpacing::GAP_8;

/// A name in its column, in the middle of its row.
pub fn in_names(ui: &mut Ui, place: Rect) -> Ui {
    let mut label = ui.new_child(egui::UiBuilder::new().max_rect(place).layout(*ui.layout()));
    label.set_clip_rect(place.intersect(ui.clip_rect()));
    label.add_space((place.height() - YuragiTypography::LABEL.line) / 2.0);
    label
}

/// Shows the values of an object, or hides them.
fn unfold(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    (object, name): (ObjectId, &str),
    place: Rect,
) {
    let is_open = state.reel.unfolded.contains(&object);
    let icon = if is_open { YuragiIcons::EXPAND } else { YuragiIcons::FOLDED };
    let size = Vec2::splat(YuragiSizes::CONTROL_SMALL);
    let center = pos2(place.left() + size.x / 2.0, place.center().y);
    let place = Rect::from_center_size(center, size);
    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(place));
    let words = texts.motion_film_unfold(name);
    let button = YuragiIconButton::new(icon, &words).small();
    if button.show(&mut ui).clicked() {
        if is_open {
            state.reel.unfolded.remove(&object);
        } else {
            state.reel.unfolded.insert(object);
        }
    }
}
