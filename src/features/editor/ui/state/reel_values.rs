//! The values of the objects along the time, and the stretch that is seen.

use super::super::super::data::models::{Film, FilmPiece, FilmPoint, FilmProperty, ObjectId};
use super::{Change, EditorState};
use crate::core::theme::{YuragiMotion, YuragiSwatch};

impl EditorState {
    /// What a property of an object is at the moment that is seen.
    #[must_use]
    pub fn film_value(&self, object: ObjectId, property: FilmProperty) -> f32 {
        let track = self.diagram.film().track(object);
        track.and_then(|track| track.value(property, self.reel.time)).unwrap_or_else(|| {
            if property != FilmProperty::Color {
                return property.rest();
            }
            // Its own color.
            let own = self.diagram.shape(object).map(|shape| shape.swatch);
            let place = YuragiSwatch::ALL.iter().position(|swatch| Some(*swatch) == own);
            f32::from(u8::try_from(place.unwrap_or_default()).unwrap_or_default())
        })
    }

    /// Gives a value to an object at a moment, and shows its line.
    pub fn set_film_value(
        &mut self,
        object: ObjectId,
        property: FilmProperty,
        time: f32,
        value: f32,
    ) {
        let new = self.edit_film(Some(Change::Film), |film| {
            film.add_track(object, 0.0);
            film.track_mut(object)?.set_value(property, time, value)
        });
        if let Some(id) = new {
            self.reel.selected = Some(FilmPiece::Point(object, property, id));
            self.reel.unfolded.insert(object);
        }
    }

    /// The selected point, and whose it is.
    #[must_use]
    pub fn selected_point(&self) -> Option<(FilmProperty, FilmPoint)> {
        let Some(FilmPiece::Point(object, property, id)) = self.reel.selected else {
            return None;
        };
        let line = self.diagram.film().track(object)?.line(property)?;
        line.point(id).map(|point| (property, *point))
    }

    /// Changes the value or the curve of a point.
    pub fn change_point(&mut self, piece: FilmPiece, edit: impl FnOnce(&mut FilmPoint)) {
        let FilmPiece::Point(object, property, id) = piece else { return };
        self.edit_film(Some(Change::Film), |film| {
            let line = film.track_mut(object).and_then(|track| track.line_mut(property));
            if let Some(point) = line.and_then(|line| line.point_mut(id)) {
                edit(point);
                point.value = property.within(point.value);
            }
        });
    }

    /// The film as it was before the drag that is going on, or as it is.
    #[must_use]
    pub fn film_before(&self) -> &Film {
        self.reel.carried.as_ref().map_or(self.diagram.film(), |(_, _, film)| film)
    }

    /// The stretch that is seen, from one second to another.
    #[must_use]
    pub fn film_view(&self) -> [f32; 2] {
        let all = self.diagram.film().seconds;
        let [from, to] = self.reel.view.unwrap_or([0.0, all]);
        let long = (to - from).clamp(YuragiMotion::FILM_LEAST_VIEW.min(all), all);
        let from = from.clamp(0.0, all - long);
        [from, from + long]
    }

    pub fn set_film_view(&mut self, [from, to]: [f32; 2]) {
        self.reel.view = Some([from, to]);
        let [from, to] = self.film_view();
        let is_all = to - from >= self.diagram.film().seconds;
        self.reel.view = (!is_all).then_some([from, to]);
    }

    /// Looks closer, or from farther away. This moment stays in its place.
    pub fn zoom_film(&mut self, moment: f32, times: f32) {
        let [from, to] = self.film_view();
        let least = YuragiMotion::FILM_LEAST_VIEW;
        let long = ((to - from) / times).clamp(least, self.diagram.film().seconds.max(least));
        let along = (moment - from) / (to - from);
        let from = moment - long * along;
        self.set_film_view([from, from + long]);
    }

    /// Moves the stretch only as much as it takes to see a moment.
    pub fn reveal_moment(&mut self, moment: f32) {
        let [from, to] = self.film_view();
        if moment < from {
            self.set_film_view([moment, moment + to - from]);
        } else if moment > to {
            self.set_film_view([moment - (to - from), moment]);
        }
    }

    /// While it plays, the next stretch comes when this one ends.
    pub(super) fn follow_time(&mut self) {
        let [from, to] = self.film_view();
        let time = self.reel.time;
        if time > to || time < from {
            self.set_film_view([time, time + to - from]);
        }
    }
}
