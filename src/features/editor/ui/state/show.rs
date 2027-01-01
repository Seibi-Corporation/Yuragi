//! To present the diagram: the canvas alone, with its film, its sounds and its
//! parts that answer.

use super::super::super::data::models::PageWay;
use super::{EditorState, ShowInk};

/// The diagram while it is presented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Show {
    /// It waits in each stop for who presents. If not, it goes on alone, as a
    /// video.
    pub is_live: bool,
    /// The window was not of the whole screen before.
    pub gives_back_window: bool,
}

/// Where the timeline was, to go back to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Before {
    time: f32,
    is_open: bool,
}

impl EditorState {
    #[must_use]
    pub const fn show(&self) -> Option<&Show> {
        self.show.as_ref()
    }

    /// Starts from the first moment.
    pub fn start_show(&mut self, gives_back_window: bool) {
        self.finish_voice();
        self.before_show = Some(Before { time: self.reel.time, is_open: self.reel.is_open });
        self.start_test();
        self.show = Some(Show { is_live: self.reel.is_live, gives_back_window });
        self.reel.time = 0.0;
        self.reel.is_playing = true;
        self.fits_soon = true;
        (self.filmed, self.ink) = (None, ShowInk::default());
    }

    /// Goes back to where the person was drawing.
    pub fn stop_show(&mut self) -> Option<Show> {
        let show = self.show.take()?;
        self.stop_test();
        self.room.hush();
        self.ink = ShowInk::default();
        self.reel.is_playing = false;
        if let Some(before) = self.before_show.take() {
            (self.reel.time, self.reel.is_open) = (before.time, before.is_open);
        }
        self.fits_soon = true;
        Some(show)
    }

    /// What comes next. While something moves, it ends at once; while it waits,
    /// it goes on.
    pub fn go_next(&mut self) {
        let film = self.diagram.film();
        if self.reel.time >= film.seconds {
            self.turn_in_use(PageWay::Next);
            return;
        }
        if self.reel.is_playing {
            self.reel.time = film.next_stop(self.reel.time);
        }
        self.reel.is_playing = !self.reel.is_playing;
    }

    /// Back to the stop before, and it waits there.
    pub fn go_back(&mut self) {
        if self.reel.time <= 0.0 && self.turn_in_use(PageWay::Before) {
            return;
        }
        self.reel.time = self.diagram.film().last_stop(self.reel.time);
        self.reel.is_playing = false;
    }

    /// Goes on, or waits, wherever it is.
    pub fn pause_show(&mut self) {
        if !self.reel.is_playing && self.reel.time >= self.diagram.film().seconds {
            self.reel.time = 0.0;
        }
        self.reel.is_playing = !self.reel.is_playing;
    }

    /// The moment that the film reaches: a stop is not passed when it is live.
    pub(super) fn show_until(&mut self, from: f32, to: f32) -> f32 {
        if !self.show.is_some_and(|show| show.is_live) {
            return to;
        }
        let film = self.diagram.film();
        let stop = film.next_stop(from);
        if to < stop || stop >= film.seconds {
            return to;
        }
        self.reel.is_playing = false;
        stop
    }

    /// Puts a stop at this moment, or takes it out.
    pub fn toggle_stop(&mut self) {
        let time = self.reel.time;
        self.edit_film(None, |film| film.toggle_stop(time));
    }
}
