use egui::{Align2, Painter, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::super::super::super::data::models::{FilmPiece, SoundClip};
use super::super::super::state::EditorState;
use super::film_panel::clock;
use super::film_pieces::FilmPieces;
use super::film_tracks::{FilmTracks, in_names};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes,
    YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{YuragiFocusRing, YuragiText};

/// The rows of the sounds, each one with its wave.
pub struct FilmSounds<'a> {
    pub tracks: &'a FilmTracks,
}

impl FilmSounds<'_> {
    pub fn show(&self, ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        for (index, ids) in state.diagram().film().sound_rows().iter().enumerate() {
            let name = texts.motion_sound_row(&(index + 1).to_string());
            let row = self.row(ui, &name, false);
            let inner = self.tracks.in_times(ui, row);
            for id in ids {
                let clip = state.diagram().film().sound(*id).cloned();
                if let Some(clip) = clip {
                    self.clip(&inner, texts, state, &clip, row);
                }
            }
        }
        if state.room.voice().is_some() {
            let row = self.row(ui, texts.motion_voice_name, true);
            self.voice(ui, state, row);
            // What is being recorded stays in view.
            ui.scroll_to_rect(row, None);
        }
    }

    fn row(&self, ui: &mut Ui, name: &str, is_live: bool) -> Rect {
        let colors = YuragiColors::of(ui.ctx());
        let size = vec2(ui.available_width(), YuragiSizes::FILM_LINE);
        let (row, _) = ui.allocate_exact_size(size, Sense::hover());
        let mut names = row.with_max_x(row.left() + YuragiSizes::FILM_NAMES);
        if is_live {
            let radius = YuragiSpacing::GAP_4;
            let dot = pos2(names.left() + YuragiSpacing::GAP_8, names.center().y);
            ui.painter().circle_filled(dot, radius, colors.selection);
            names.min.x += YuragiSpacing::GAP_16;
        }
        let mut label = in_names(ui, names);
        YuragiText::new(name, YuragiTypography::LABEL).truncated().show(&mut label);
        let line = Stroke::new(YuragiBorders::THIN, colors.divider);
        ui.painter().hline(row.x_range(), row.bottom(), line);
        row
    }

    fn clip(
        &self,
        ui: &Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        clip: &SoundClip,
        row: Rect,
    ) {
        let colors = YuragiColors::of(ui.ctx());
        let ruler = &self.tracks.ruler;
        let place = self.tracks.place(row, clip.start, clip.end(), YuragiSpacing::GAP_4);
        let piece = FilmPiece::Sound(clip.id);
        let words = texts.motion_sound_clip(&clip.name, &clock(clip.start), &clock(clip.end()));
        let response = FilmPieces::interact(ui, place, piece, &words, state);
        let is_selected = state.reel.selected == Some(piece);
        let fill = if response.hovered() {
            colors.info.fill.gamma_multiply(HOVER)
        } else {
            colors.info.fill
        };
        let (thick, edge) = if is_selected {
            (YuragiCanvas::CONNECTOR, colors.selection)
        } else {
            (YuragiBorders::THIN, colors.border)
        };
        let painter = ruler.painter(ui);
        painter.rect_filled(place, YuragiRadius::CONTROL, fill);
        let inside = painter.with_clip_rect(place.shrink(thick).intersect(painter.clip_rect()));
        // The name goes over, and the wave under it.
        let title = YuragiTypography::CAPTION;
        let ink = if clip.is_muted { colors.muted } else { colors.info.text };
        let wave = place.with_min_y(place.top() + title.line).shrink2(vec2(0.0, thick * 2.0));
        self.wave(&inside, wave, ink, |from, to| {
            let time = |time: f32| time - clip.start + clip.from;
            let loud = clip.gain(f64::from((from + to) / 2.0).max(f64::from(clip.start)));
            let loud = if clip.is_muted { clip.volume / YuragiMotion::HUNDRED } else { loud };
            clip.sound.peak(time(from), time(to)).map(|end| end * loud)
        });
        for tap in clip.taps() {
            let line = Stroke::new(YuragiCanvas::CONNECTOR, colors.selection);
            inside.vline(ruler.x(tap), wave.y_range(), line);
        }
        // It is read also when its start is out of view.
        let left = place.left().max(ruler.area.left()) + YuragiSpacing::GAP_8;
        let words = pos2(left, place.top() + title.line / 2.0 + thick);
        inside.text(words, Align2::LEFT_CENTER, &clip.name, title.font(), colors.info.text);
        let edge = Stroke::new(thick, edge);
        painter.rect_stroke(place, YuragiRadius::CONTROL, edge, egui::StrokeKind::Inside);
        FilmPieces::answer(ui, ruler, &response, place, piece, state);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    }

    /// The voice grows while it is said.
    fn voice(&self, ui: &Ui, state: &EditorState, row: Rect) {
        let Some(voice) = state.room.voice() else { return };
        let colors = YuragiColors::of(ui.ctx());
        let painter = self.tracks.ruler.painter(ui);
        let end = voice.start + voice.seconds();
        let place = self.tracks.place(row, voice.start, end, YuragiSpacing::GAP_4);
        painter.rect_filled(place, YuragiRadius::CONTROL, colors.accent.rest);
        let inside = painter.with_clip_rect(place.intersect(painter.clip_rect()));
        self.wave(&inside, place.shrink(YuragiSpacing::GAP_4), colors.accent.text, |from, to| {
            let peak = voice.peak(from - voice.start, to - voice.start);
            [-peak, peak]
        });
    }

    /// A line for each little stretch, from its lowest to its highest.
    fn wave(
        &self,
        painter: &Painter,
        place: Rect,
        ink: egui::Color32,
        peak: impl Fn(f32, f32) -> [f32; 2],
    ) {
        let ruler = &self.tracks.ruler;
        let seen = place.x_range().intersection(ruler.area.x_range());
        let half = place.height() / 2.0;
        // In the same places when the timeline goes along, or it would tremble.
        let mut index = (ruler.x_from_start(seen.min) / YuragiSizes::WAVE_STEP).ceil();
        loop {
            let x = ruler.x(0.0) + index * YuragiSizes::WAVE_STEP;
            if x >= seen.max {
                break;
            }
            let ends = peak(ruler.time(x), ruler.time(x + YuragiSizes::WAVE_STEP));
            let [low, high] = ends.map(|end| place.center().y - end.clamp(-1.0, 1.0) * half);
            // Silence is a thin line too.
            let least = YuragiBorders::THIN / 2.0;
            let line = Stroke::new(YuragiSizes::WAVE_LINE, ink);
            painter.vline(x, (high - least)..=(low + least), line);
            index += 1.0;
        }
    }
}

/// How much paler it gets under the pointer.
const HOVER: f32 = YuragiMotion::SOUND_SOFT;
