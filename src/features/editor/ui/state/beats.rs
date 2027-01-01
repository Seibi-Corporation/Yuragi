//! The beats while they are made, and while they are presented.

use egui::Rect;

use super::super::super::data::models::{Beat, FilmPiece, fitted};
use super::{Change, EditorState};

impl EditorState {
    /// A new one at this moment, that looks at what is in view now.
    pub fn add_beat(&mut self) {
        let (time, seen) = (self.reel.time, self.camera.seen());
        if let Some(id) = self.edit_film(None, |film| film.add_beat(time, Some(seen))) {
            self.select_piece(Some(FilmPiece::Beat(id)));
        } else if let Some(id) = self.diagram.film().beat_at(time).map(|beat| beat.id) {
            // There is one at this moment: that is the one that the person wants.
            self.select_piece(Some(FilmPiece::Beat(id)));
        }
    }

    #[must_use]
    pub fn selected_beat(&self) -> Option<&Beat> {
        let Some(FilmPiece::Beat(id)) = self.reel.selected else { return None };
        self.diagram.film().beat(id)
    }

    /// The panel of a beat is in view: there is nothing else selected.
    #[must_use]
    pub fn shows_beat(&self) -> bool {
        self.reel.is_open && self.selection.is_empty() && self.selected_beat().is_some()
    }

    pub fn change_beat(&mut self, edit: impl FnOnce(&mut Beat)) {
        let Some(FilmPiece::Beat(id)) = self.reel.selected else { return };
        self.edit_film(Some(Change::Film), |film| {
            if let Some(beat) = film.beat_mut(id) {
                edit(beat);
            }
        });
    }

    /// The camera goes where the beats say, while nobody takes it to another
    /// place.
    pub(super) fn follow_beats(&mut self) {
        if self.show.is_none() || self.fits_soon || !self.diagram.film().has_views() {
            return;
        }
        let time = self.reel.time;
        let size = self.camera.view().size();
        // A window that changes its size, or a moment that changed.
        if self.filmed == Some((time, size)) {
            return;
        }
        self.filmed = Some((time, size));
        let Some(bounds) = self.diagram.bounds() else { return };
        let mut home = self.camera;
        home.fit(bounds);
        let home = home.seen();
        let seen = self.diagram.film().view_at(time, home);
        self.camera.film(fitted(seen.unwrap_or(home), size));
    }

    /// The part that a beat shows, to see it while it is drawn.
    #[must_use]
    pub fn beat_frame(&self) -> Option<Rect> {
        if !self.reel.is_open || self.show.is_some() {
            return None;
        }
        self.selected_beat()?.frame()
    }
}
