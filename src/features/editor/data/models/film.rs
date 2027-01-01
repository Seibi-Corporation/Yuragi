use std::collections::{BTreeMap, HashMap, HashSet};

use egui::Vec2;
use serde::{Deserialize, Serialize};

use super::{Animation, Beat, FilmLine, ObjectId, OwnAnimation, OwnId, Pose, Recipe, SoundClip};
use crate::core::theme::YuragiMotion;

/// A movement in its place of the timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    /// Never repeats in its track.
    pub id: u32,
    pub start: f32,
    pub animation: Animation,
    /// It goes backwards, to take the object out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub goes_out: bool,
}

impl Clip {
    #[must_use]
    pub const fn end(&self) -> f32 {
        self.start + self.animation.seconds
    }

    /// How the object is at a moment of the timeline. Before it starts, nobody
    /// notices it. After it ends, it stays as it ended.
    fn pose(&self, time: f32, own: &BTreeMap<OwnId, OwnAnimation>) -> Pose {
        if time < self.start {
            return Pose::STILL;
        }
        let along = ((time - self.start) / self.animation.seconds).min(1.0);
        if self.goes_out && self.animation.own().is_none() {
            return Pose::leaving(&self.animation, along);
        }
        let along = if self.goes_out { 1.0 - along } else { along };
        match self.animation.own() {
            Some(id) => {
                own.get(&id).map_or(Pose::STILL, |own| own.pose(self.animation.curve.at(along)))
            }
            None => Pose::of(&self.animation, along),
        }
    }
}

/// What happens to one object along the time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub object: ObjectId,
    /// When it appears, and when it leaves.
    pub start: f32,
    pub end: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clips: Vec<Clip>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<FilmLine>,
}

impl Track {
    #[must_use]
    pub fn clip(&self, id: u32) -> Option<&Clip> {
        self.clips.iter().find(|clip| clip.id == id)
    }

    fn next_id(&self) -> u32 {
        self.clips.iter().map(|clip| clip.id).max().map_or(0, |last| last.saturating_add(1))
    }
}

/// How a diagram goes from its first moment to its last one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Film {
    pub seconds: f32,
    #[serde(default)]
    pub tracks: Vec<Track>,
    /// Where it waits for who presents, in their order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stops: Vec<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beats: Vec<Beat>,
    /// The file keeps them apart, each sound once.
    #[serde(skip)]
    pub sounds: Vec<SoundClip>,
}

impl Default for Film {
    fn default() -> Self {
        Self {
            seconds: YuragiMotion::FILM_SECONDS,
            tracks: Vec::new(),
            stops: Vec::new(),
            beats: Vec::new(),
            sounds: Vec::new(),
        }
    }
}

impl Film {
    /// The objects that are used between two moments, in their order.
    #[must_use]
    pub fn used(&self, from: f32, to: f32) -> Vec<ObjectId> {
        let clips = self.tracks.iter().flat_map(|track| {
            let clips = track.clips.iter().filter(|clip| clip.animation.recipe == Recipe::Use);
            clips.map(|clip| (clip.start, track.object))
        });
        let mut used: Vec<_> = clips.filter(|(start, _)| (from..to).contains(start)).collect();
        used.sort_by(|one, other| one.0.total_cmp(&other.0));
        used.into_iter().map(|(_, object)| object).collect()
    }

    pub const LONGEST: f32 = YuragiMotion::FILM_LONGEST;
    /// The least that something is seen: one picture.
    pub const FRAME: f32 = 1.0 / YuragiMotion::FILM_FRAMES;
    pub const MOST_CLIPS: usize = 256;

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.tracks.is_empty() && self.sounds.is_empty() && self.beats.is_empty()
    }

    #[must_use]
    pub fn track(&self, object: ObjectId) -> Option<&Track> {
        self.tracks.iter().find(|track| track.object == object)
    }

    pub fn track_mut(&mut self, object: ObjectId) -> Option<&mut Track> {
        self.tracks.iter_mut().find(|track| track.object == object)
    }

    /// How an object is at a moment. `None` when the timeline says nothing of
    /// it. All its movements go together. `size` is the one of the object.
    #[must_use]
    pub fn pose(
        &self,
        object: ObjectId,
        time: f32,
        size: Vec2,
        own: &BTreeMap<OwnId, OwnAnimation>,
    ) -> Option<Pose> {
        let track = self.track(object)?;
        if time < track.start || (time >= track.end && track.end < self.seconds) {
            return Some(Pose { opacity: 0.0, ..Pose::STILL });
        }
        let poses = track.clips.iter().map(|clip| clip.pose(time, own));
        Some(poses.fold(track.lines_pose(time, size), Pose::with))
    }

    /// Gives a track to an object that has none.
    pub fn add_track(&mut self, object: ObjectId, start: f32) {
        if self.track(object).is_none() {
            // At the very end there is no room for anything.
            let start = if start > self.seconds - Self::FRAME { 0.0 } else { start };
            let start = Self::on_frame(start);
            let end = self.seconds;
            self.tracks.push(Track { object, start, end, clips: vec![], lines: vec![] });
        }
    }

    /// Adds a movement, and the track if it had none. Returns its number.
    pub fn add_clip(&mut self, object: ObjectId, animation: Animation, start: f32) -> Option<u32> {
        self.add_track(object, start);
        let last = (self.seconds - animation.seconds).max(0.0);
        let track = self.track_mut(object)?;
        if track.clips.len() >= Self::MOST_CLIPS {
            return None;
        }
        let id = track.next_id();
        let start = Self::on_frame(start.max(track.start).min(last));
        track.clips.push(Clip { id, start, animation, goes_out: false });
        track.clips.sort_by(|a, b| a.start.total_cmp(&b.start));
        Some(id)
    }

    /// The nearest picture.
    #[must_use]
    pub fn on_frame(time: f32) -> f32 {
        (time * YuragiMotion::FILM_FRAMES).round() / YuragiMotion::FILM_FRAMES
    }

    pub(super) fn forget(&mut self, ids: &HashSet<ObjectId>) {
        self.tracks.retain(|track| !ids.contains(&track.object));
    }

    pub(super) fn own(&self) -> impl Iterator<Item = OwnId> {
        let clips = self.tracks.iter().flat_map(|track| &track.clips);
        clips.filter_map(|clip| clip.animation.own())
    }

    /// Takes the tracks of another one, whose objects have new numbers here.
    pub(super) fn insert(
        &mut self,
        other: &Self,
        ids: &HashMap<ObjectId, ObjectId>,
        own: impl Fn(OwnId) -> OwnId + Copy,
    ) {
        for track in &other.tracks {
            let Some(object) = ids.get(&track.object) else { continue };
            let mut track = Track { object: *object, ..track.clone() };
            for clip in &mut track.clips {
                clip.animation = clip.animation.renumbered(own);
            }
            self.seconds = self.seconds.max(track.end);
            self.tracks.push(track);
        }
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(
        &self,
        is_shape: impl Fn(ObjectId) -> bool,
        own: &BTreeMap<OwnId, OwnAnimation>,
    ) -> bool {
        let mut seen = HashSet::new();
        (Self::FRAME..=Self::LONGEST).contains(&self.seconds)
            && self.has_right_sounds()
            && self.has_right_stops()
            && self.has_right_beats()
            && self.tracks.iter().all(|track| {
                let mut ids = HashSet::new();
                is_shape(track.object)
                    && seen.insert(track.object)
                    && track.start >= 0.0
                    && track.start < track.end
                    && track.end <= Self::LONGEST
                    && track.clips.len() <= Self::MOST_CLIPS
                    && track.lines.windows(2).all(|pair| pair[0].property < pair[1].property)
                    && track.lines.iter().all(FilmLine::is_right)
                    && track.clips.iter().all(|clip| {
                        ids.insert(clip.id)
                            && (0.0..=Self::LONGEST).contains(&clip.start)
                            && clip.animation.is_right()
                            && clip.animation.own().is_none_or(|id| own.contains_key(&id))
                    })
            })
    }
}
