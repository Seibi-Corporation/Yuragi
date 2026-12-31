//! The timeline while a person works on it: what moment is seen, and what is
//! being taken from one place to another.

use std::collections::{BTreeMap, BTreeSet};

use egui::Context;

use super::super::super::data::models::{
    Animation, Clip, Film, FilmGrip, FilmPiece, ObjectId, OwnAnimation, OwnId, Pose, Recipe,
};
use super::super::super::data::services::Tone;
use super::{Change, EditorState, StudioTab};
use crate::core::theme::YuragiMotion;

/// The timeline of the diagram, open or not.
#[derive(Debug, Default)]
pub struct Reel {
    pub is_open: bool,
    /// The moment that is seen, in seconds.
    pub time: f32,
    pub is_playing: bool,
    pub repeats: bool,
    /// It is presented step by step, and not as a video.
    pub is_live: bool,
    pub selected: Option<FilmPiece>,
    /// The objects whose values are in view, one under another.
    pub unfolded: BTreeSet<ObjectId>,
    /// The stretch that is seen, or nothing when it is all.
    pub(super) view: Option<[f32; 2]>,
    /// The piece that is taken, by where, and how all was before.
    pub(super) carried: Option<(FilmPiece, FilmGrip, Film)>,
}

impl EditorState {
    pub fn toggle_film(&mut self) {
        // There it has its own place.
        if self.studio.is_some() {
            self.open_tab(StudioTab::Assets);
            return;
        }
        self.finish_voice();
        self.reel.is_open = !self.reel.is_open;
        self.reel.is_playing = false;
        self.reel.selected = None;
    }

    /// Plays from here, or from the start when it was at the end.
    pub fn play_film(&mut self, is_playing: bool) {
        self.finish_voice();
        let is_at_end = self.reel.time >= self.diagram.film().seconds - Film::FRAME;
        if is_playing && is_at_end {
            self.reel.time = 0.0;
        }
        self.reel.is_playing = is_playing;
    }

    /// Goes to a moment, and stops there.
    pub fn go_to(&mut self, time: f32) {
        self.finish_voice();
        self.reel.is_playing = false;
        self.reel.time = Film::on_frame(time).clamp(0.0, self.diagram.film().seconds);
    }

    /// Lets the time of the timeline go on, and puts each object as it is then.
    pub(super) fn go_on_film(&mut self, ctx: &Context) {
        let is_seen = if self.player.is_some() { self.show.is_some() } else { self.reel.is_open };
        if !is_seen {
            self.stage.film = None;
            self.stage.tints.clear();
            self.stop_acting();
            match &self.player {
                Some(player) => self.room.buzz(&Tone::of(player)),
                None => self.room.settle(),
            }
            return;
        }
        if self.reel.is_playing {
            // A long pause of the window is not a jump of the film.
            let passed = ctx.input(|input| input.stable_dt).min(YuragiMotion::FILM_CLIP);
            self.reel.time += passed;
            let from = self.reel.time - passed;
            self.reel.time = self.show_until(from, self.reel.time);
            let film = self.diagram.film();
            if self.reel.time >= film.seconds {
                // While a voice is recorded, it does not start again.
                let repeats = self.reel.repeats && self.room.voice().is_none();
                self.reel.is_playing = repeats;
                let again = self.reel.time % film.seconds;
                self.reel.time = if repeats { again } else { film.seconds };
            }
            let to = self.reel.time;
            self.act(ctx, from, to);
            ctx.request_repaint();
        }
        self.reel.time = self.reel.time.min(self.diagram.film().seconds);
        self.act_until_moved();
        self.follow_sound(ctx);
        let time = self.reel.time;
        if self.reel.is_playing {
            self.follow_time();
        }
        let film = self.diagram.film();
        let objects = film.tracks.iter().map(|track| track.object);
        self.stage.tints =
            objects.filter_map(|object| Some((object, film.tint(object, time)?))).collect();
        self.stage.film = Some(self.poses_at(time, !self.reel.is_playing && self.show.is_none()));
    }

    /// How each object of the timeline is at a moment. While a person works on
    /// it, what is not there yet is seen a little, to be able to take it.
    #[must_use]
    pub fn poses_at(&self, time: f32, has_ghosts: bool) -> BTreeMap<ObjectId, Pose> {
        let film = self.diagram.film();
        let least = if has_ghosts { YuragiMotion::FILM_GHOST } else { 0.0 };
        let objects = film.tracks.iter().map(|track| track.object);
        let poses = objects.filter_map(|object| {
            let size = self.diagram.shape(object)?.frame.size();
            let pose = film.pose(object, time, size, self.diagram.animations())?;
            Some((object, Pose { opacity: pose.opacity.max(least), ..pose }))
        });
        poses.collect()
    }

    pub(super) fn edit_film<R>(
        &mut self,
        change: Option<Change>,
        edit: impl FnOnce(&mut Film) -> R,
    ) -> R {
        self.change(change, |diagram| {
            let mut film = diagram.film().clone();
            let result = edit(&mut film);
            diagram.set_film(film);
            result
        })
    }

    /// Gives a track to what is selected. It is seen from this moment on.
    pub fn add_to_film(&mut self) {
        let ids: Vec<_> = self.selected_shapes().map(|shape| shape.id).collect();
        let time = self.reel.time;
        self.edit_film(None, |film| {
            for id in &ids {
                film.add_track(*id, time);
            }
        });
        self.reel.selected = ids.first().map(|id| FilmPiece::Bar(*id));
    }

    /// Adds a movement at this moment to what is selected.
    pub fn add_clip(&mut self, recipe: Recipe) {
        let ids: Vec<_> = self.selected_shapes().map(|shape| shape.id).collect();
        let animation = Animation::new(recipe, YuragiMotion::FILM_CLIP);
        let time = self.reel.time;
        let new = self.edit_film(None, |film| {
            let new = ids.iter().map(|id| Some((*id, film.add_clip(*id, animation, time)?)));
            new.collect::<Vec<_>>()
        });
        let first = new.into_iter().flatten().next();
        self.reel.selected = first.map(|(object, id)| FilmPiece::Clip(object, id));
    }

    /// The same with one that the person keeps, which goes to the diagram.
    pub fn add_own_clip(&mut self, own: &OwnAnimation) {
        let id = self.keep_own(own);
        self.add_clip(Recipe::Own(id));
    }

    pub fn keep_own(&mut self, own: &OwnAnimation) -> OwnId {
        self.change(None, |diagram| diagram.keep_animation(own))
    }

    pub fn select_piece(&mut self, piece: Option<FilmPiece>) {
        if let Some(piece) = piece {
            self.select(piece.object());
        }
        self.reel.selected = piece;
    }

    /// The selected movement.
    #[must_use]
    pub fn selected_clip(&self) -> Option<(ObjectId, &Clip)> {
        let Some(FilmPiece::Clip(object, id)) = self.reel.selected else { return None };
        Some((object, self.diagram.film().track(object)?.clip(id)?))
    }

    /// Changes the selected movement.
    pub fn change_clip(&mut self, edit: impl FnOnce(&mut Clip)) {
        let Some(FilmPiece::Clip(object, id)) = self.reel.selected else { return };
        self.edit_film(Some(Change::Film), |film| {
            let clip = film
                .track_mut(object)
                .and_then(|track| track.clips.iter_mut().find(|clip| clip.id == id));
            if let Some(clip) = clip {
                edit(clip);
            }
        });
    }

    pub fn set_film_seconds(&mut self, seconds: f32) {
        self.edit_film(Some(Change::Film), |film| {
            // What reached the end still does.
            let was = film.seconds;
            film.seconds = seconds.clamp(Film::FRAME, Film::LONGEST);
            for track in &mut film.tracks {
                if track.end >= was && track.start < film.seconds {
                    track.end = film.seconds;
                }
            }
        });
    }

    /// Starts taking a piece.
    pub fn take_piece(&mut self, piece: FilmPiece, grip: FilmGrip) {
        self.close_step();
        self.reel.is_playing = false;
        self.reel.carried = Some((piece, grip, self.diagram.film().clone()));
    }

    /// Takes it this many seconds away from where it was. `near` is how far it
    /// can jump to be right beside something else.
    pub fn carry_piece(&mut self, by: f32, near: f32) {
        let Some((piece, grip, before)) = self.reel.carried.clone() else { return };
        let by = before.beside(piece, grip, by, near, self.reel.time);
        self.edit_film(Some(Change::Film), |film| {
            *film = before;
            film.carry(piece, grip, by);
        });
    }

    pub fn leave_piece(&mut self) {
        self.reel.carried = None;
        self.close_step();
    }

    #[must_use]
    pub fn carried_piece(&self) -> Option<(FilmPiece, FilmGrip)> {
        self.reel.carried.as_ref().map(|(piece, grip, _)| (*piece, *grip))
    }

    /// Takes a piece some seconds away with the keys.
    pub fn nudge_piece(&mut self, piece: FilmPiece, grip: FilmGrip, by: f32) {
        self.edit_film(Some(Change::Film), |film| film.carry(piece, grip, by));
    }

    pub fn remove_piece(&mut self, piece: FilmPiece) {
        self.edit_film(None, |film| film.remove(piece));
        self.reel.selected = None;
    }

    /// The same movement again, right after.
    pub fn repeat_piece(&mut self, piece: FilmPiece) {
        let new = self.edit_film(None, |film| film.repeat(piece));
        self.reel.selected = new.or(self.reel.selected);
    }
}
