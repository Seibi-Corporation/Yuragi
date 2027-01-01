//! The beats of a presentation: what is looked at, what is read under it, and
//! what who presents has to remember.

use egui::{Rect, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};

use super::{Film, FilmGrip};
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiCanvas, YuragiMotion};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Beat {
    /// Never repeats in its timeline.
    pub id: u32,
    pub start: f32,
    pub seconds: f32,
    /// The part of the diagram that fills the view: left, top, width and
    /// height. Without one, the camera stays where it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<[f32; 4]>,
    /// How long the camera takes to arrive.
    #[serde(default)]
    pub travel: f32,
    /// What is read under the drawing.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub words: String,
    /// Only for who presents.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

impl Beat {
    pub const MOST_WORDS: usize = 2000;
    pub const LONGEST_TRAVEL: f32 = YuragiMotion::LONGEST;

    #[must_use]
    pub const fn end(&self) -> f32 {
        self.start + self.seconds
    }

    #[must_use]
    pub fn frame(&self) -> Option<Rect> {
        let [left, top, wide, tall] = self.view?;
        Some(Rect::from_min_size(pos2(left, top), vec2(wide, tall)))
    }

    pub fn look_at(&mut self, frame: Option<Rect>) {
        self.view = frame.map(|frame| [frame.min.x, frame.min.y, frame.width(), frame.height()]);
    }

    #[must_use]
    pub fn in_one_line(&self) -> String {
        self.words.chars().map(|one| if one.is_whitespace() { ' ' } else { one }).collect()
    }

    fn is_right(&self) -> bool {
        const FARTHEST: f32 = YuragiCanvas::FARTHEST;
        (0.0..=Film::LONGEST).contains(&self.start)
            && (Film::FRAME / 2.0..=Film::LONGEST).contains(&self.seconds)
            && (0.0..=Self::LONGEST_TRAVEL).contains(&self.travel)
            && self.words.len() <= Self::MOST_WORDS
            && self.note.len() <= Self::MOST_WORDS
            && self.view.is_none_or(|[left, top, wide, tall]| {
                let is_near = |side: f32| side.abs() <= FARTHEST;
                is_near(left)
                    && is_near(top)
                    && [wide, tall]
                        .iter()
                        .all(|side| (YuragiCanvas::SMALLEST..=FARTHEST).contains(side))
            })
    }
}

/// From one view to another. The point that both see in the same place does
/// not move, so it looks like one movement and not two.
fn between(from: Rect, to: Rect, done: f32) -> Rect {
    let size = vec2(
        from.width() * (to.width() / from.width()).powf(done),
        from.height() * (to.height() / from.height()).powf(done),
    );
    let (one, two) = (from.size().length(), to.size().length());
    let is_same = (two - one).abs() < one * YuragiCanvas::SAME_PLACE;
    let along = if is_same { done } else { (size.length() - one) / (two - one) };
    // On a long way it goes back a little, to see where it goes.
    let way = from.center().distance(to.center()) / one.max(two).max(1.0) - 1.0;
    let back = way.clamp(0.0, 1.0) * YuragiMotion::BEAT_BACK * (1.0 - (2.0 * done - 1.0).powi(2));
    Rect::from_center_size(from.center().lerp(to.center(), along), size * (1.0 + back))
}

impl Film {
    #[must_use]
    pub fn beat(&self, id: u32) -> Option<&Beat> {
        self.beats.iter().find(|beat| beat.id == id)
    }

    pub fn beat_mut(&mut self, id: u32) -> Option<&mut Beat> {
        self.beats.iter_mut().find(|beat| beat.id == id)
    }

    /// A new one at a moment, until the next one. The one that was there ends.
    pub fn add_beat(&mut self, start: f32, view: Option<Rect>) -> Option<u32> {
        let start = Self::on_frame(start).clamp(0.0, Self::LONGEST - Self::FRAME);
        if self.seconds - start < YuragiMotion::BEAT_LEAST {
            // At the end, it is one more.
            self.make_room(start + YuragiMotion::BEAT_SECONDS);
        }
        let is_taken = self.beats.iter().any(|beat| (beat.start - start).abs() < Self::FRAME / 2.0);
        if is_taken || self.beats.len() >= Self::MOST_CLIPS {
            return None;
        }
        let next = self.beats.iter().map(|beat| beat.start).find(|next| *next > start);
        let end = next.unwrap_or(self.seconds);
        for beat in self.beats.iter_mut().filter(|beat| beat.start < start) {
            beat.seconds = beat.seconds.min(start - beat.start);
        }
        let id = self.beats.iter().map(|beat| beat.id).max().map_or(0, |id| id.saturating_add(1));
        let mut beat = Beat {
            id,
            start,
            seconds: (end - start).max(Self::FRAME),
            view: None,
            travel: YuragiMotion::BEAT_TRAVEL,
            words: String::new(),
            note: String::new(),
        };
        beat.look_at(view);
        self.beats.push(beat);
        self.beats.sort_by(|one, other| one.start.total_cmp(&other.start));
        Some(id)
    }

    pub(super) fn carry_beat(&mut self, id: u32, grip: FilmGrip, by: f32) {
        let Some(beat) = self.beat_mut(id) else { return };
        let (start, end) = (beat.start, beat.end());
        match grip {
            FilmGrip::Whole => {
                let last = (Self::LONGEST - beat.seconds).max(0.0);
                beat.start = Self::on_frame(start + by).clamp(0.0, last);
            }
            FilmGrip::Start => {
                beat.start = Self::on_frame(start + by).clamp(0.0, end - Self::FRAME);
                beat.seconds = end - beat.start;
            }
            FilmGrip::End => {
                let end = Self::on_frame(end + by).clamp(start + Self::FRAME, Self::LONGEST);
                beat.seconds = end - start;
            }
        }
        let end = beat.end();
        self.seconds = self.seconds.max(end);
        self.beats.sort_by(|one, other| one.start.total_cmp(&other.start));
    }

    /// The one of a moment. When two are at once, the one that began last.
    #[must_use]
    pub fn beat_at(&self, time: f32) -> Option<&Beat> {
        // The last picture is still of the one that reaches the end.
        let time = time.min(self.seconds - Self::FRAME / 2.0);
        self.beats.iter().rev().find(|beat| (beat.start..beat.end()).contains(&time))
    }

    /// The camera has somewhere to go.
    #[must_use]
    pub fn has_views(&self) -> bool {
        self.beats.iter().any(|beat| beat.view.is_some())
    }

    /// The one that comes after a moment.
    #[must_use]
    pub fn next_beat(&self, time: f32) -> Option<&Beat> {
        self.beats.iter().find(|beat| beat.start > time)
    }

    /// What the camera sees at a moment, when a beat says it. `home` is what it
    /// saw before the first one.
    #[must_use]
    pub fn view_at(&self, time: f32, home: Rect) -> Option<Rect> {
        let begun = self.beats.iter().filter(|beat| beat.start <= time);
        let mut views = begun.filter_map(|beat| Some((beat, beat.frame()?)));
        let mut seen = None;
        let mut next = views.next();
        while let Some((beat, frame)) = next {
            next = views.next();
            // One that came too soon is left on the way.
            let until = next.map_or(time, |(next, _)| next.start);
            let part = (until - beat.start) / beat.travel.max(f32::EPSILON);
            let done = YuragiCurve::EASE_IN_OUT.at(part.clamp(0.0, 1.0));
            seen = Some(between(seen.unwrap_or(home), frame, done));
        }
        seen
    }

    pub(super) fn has_right_beats(&self) -> bool {
        let mut ids: Vec<_> = self.beats.iter().map(|beat| beat.id).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.len() == self.beats.len()
            && ids.len() <= Self::MOST_CLIPS
            && self.beats.is_sorted_by(|one, other| one.start <= other.start)
            && self.beats.iter().all(Beat::is_right)
    }
}

/// As large as it fits in a place, whole.
#[must_use]
pub fn fitted(frame: Rect, view: Vec2) -> Rect {
    let scale = (frame.size() / view.max(Vec2::splat(1.0))).max_elem();
    Rect::from_center_size(frame.center(), view * scale)
}
