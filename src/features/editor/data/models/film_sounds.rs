use std::sync::Arc;

use super::{Film, FilmGrip, FilmPiece, Sound};
use crate::core::theme::YuragiMotion;

/// A sound in its place of the timeline: all of it, or a stretch.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundClip {
    /// Never repeats in the timeline.
    pub id: u32,
    pub name: String,
    pub sound: Sound,
    pub start: f32,
    /// How much of the sound is cut before.
    pub from: f32,
    pub seconds: f32,
    /// In parts of a hundred of how it came.
    pub volume: f32,
    /// How long it takes to come and to go away.
    pub comes: f32,
    pub goes: f32,
    pub is_muted: bool,
    /// The seconds of the sound where it is tapped with the foot, when they
    /// are in view.
    pub pulses: Option<Arc<[f32]>>,
}

impl SoundClip {
    pub const LOUDEST: f32 = YuragiMotion::HUNDRED * 2.0;
    pub const MOST_NAME: usize = 256;

    #[must_use]
    pub const fn end(&self) -> f32 {
        self.start + self.seconds
    }

    /// The moments of the timeline where its pulses are heard.
    pub fn taps(&self) -> impl Iterator<Item = f32> + '_ {
        let all = self.pulses.iter().flat_map(|pulses| pulses.iter());
        let within = self.from..self.from + self.seconds;
        all.filter(move |pulse| within.contains(pulse)).map(|pulse| pulse - self.from + self.start)
    }

    /// How loud it is at a moment, where one is as it came.
    #[must_use]
    pub fn gain(&self, time: f64) -> f32 {
        let along = (time - f64::from(self.start)) as f32;
        if self.is_muted || along < 0.0 || along >= self.seconds {
            return 0.0;
        }
        // A cut in the middle of a wave would be heard as a click.
        let ramp = |long: f32, passed: f32| (passed / long.max(YuragiMotion::SOUND_EDGE)).min(1.0);
        let left = self.seconds - along;
        self.volume / YuragiMotion::HUNDRED * ramp(self.comes, along) * ramp(self.goes, left)
    }

    pub(super) fn is_right(&self) -> bool {
        let long = self.sound.seconds() + Film::FRAME;
        self.name.len() <= Self::MOST_NAME
            && (0.0..=Film::LONGEST).contains(&self.start)
            && (0.0..=long).contains(&self.from)
            && (Film::FRAME / 2.0..=long).contains(&self.seconds)
            && self.from + self.seconds <= long + Film::FRAME
            && (0.0..=Self::LOUDEST).contains(&self.volume)
            && (0.0..=long).contains(&self.comes)
            && (0.0..=long).contains(&self.goes)
    }
}

impl Film {
    #[must_use]
    pub fn sound(&self, id: u32) -> Option<&SoundClip> {
        self.sounds.iter().find(|clip| clip.id == id)
    }

    pub fn sound_mut(&mut self, id: u32) -> Option<&mut SoundClip> {
        self.sounds.iter_mut().find(|clip| clip.id == id)
    }

    fn next_sound(&self) -> u32 {
        let last = self.sounds.iter().map(|clip| clip.id).max();
        last.map_or(0, |last| last.saturating_add(1))
    }

    /// Puts a whole sound at a moment. The timeline gets longer if it has to.
    pub fn add_sound(&mut self, name: String, sound: Sound, start: f32) -> Option<u32> {
        let start = Self::on_frame(start).clamp(0.0, Self::LONGEST - Self::FRAME);
        let seconds = sound.seconds().min(Self::LONGEST - start);
        if self.sounds.len() >= Self::MOST_CLIPS || seconds < Self::FRAME {
            return None;
        }
        let id = self.next_sound();
        self.sounds.push(SoundClip {
            id,
            name,
            sound,
            start,
            from: 0.0,
            seconds,
            volume: YuragiMotion::HUNDRED,
            comes: 0.0,
            goes: 0.0,
            is_muted: false,
            pulses: None,
        });
        self.make_room(start + seconds);
        Some(id)
    }

    /// The first picture that is not before a moment.
    fn after(time: f32) -> f32 {
        let near = Self::on_frame(time);
        if near < time - f32::EPSILON * time.max(1.0) { near + Self::FRAME } else { near }
    }

    /// Makes the timeline as long as something that ends then.
    pub(super) fn make_room(&mut self, end: f32) {
        let was = self.seconds;
        self.seconds = was.max(Self::after(end)).min(Self::LONGEST);
        for track in self.tracks.iter_mut().filter(|track| track.end >= was) {
            track.end = self.seconds;
        }
    }

    /// The rows of the sounds. Two that are heard at once go in two rows.
    #[must_use]
    pub fn sound_rows(&self) -> Vec<Vec<u32>> {
        let mut rows: Vec<Vec<&SoundClip>> = Vec::new();
        for clip in &self.sounds {
            let is_free = |row: &&mut Vec<&SoundClip>| {
                let apart = |one: &&SoundClip| clip.end() <= one.start || one.end() <= clip.start;
                row.iter().all(apart)
            };
            match rows.iter_mut().find(is_free) {
                Some(row) => row.push(clip),
                None => rows.push(vec![clip]),
            }
        }
        for row in &mut rows {
            row.sort_by(|a, b| a.start.total_cmp(&b.start));
        }
        rows.iter().map(|row| row.iter().map(|clip| clip.id).collect()).collect()
    }

    /// Cuts a sound in two at a moment. Gives the number of the second part.
    pub fn cut_sound(&mut self, id: u32, time: f32) -> Option<u32> {
        let new = self.next_sound();
        let is_full = self.sounds.len() >= Self::MOST_CLIPS;
        let clip = self.sound_mut(id)?;
        let first = Self::on_frame(time) - clip.start;
        if is_full || first < Self::FRAME || clip.seconds - first < Self::FRAME {
            return None;
        }
        let second = SoundClip {
            id: new,
            start: clip.start + first,
            from: clip.from + first,
            seconds: clip.seconds - first,
            comes: 0.0,
            ..clip.clone()
        };
        clip.seconds = first;
        clip.goes = 0.0;
        self.sounds.push(second);
        Some(new)
    }

    pub(super) fn carry_sound(&mut self, id: u32, grip: FilmGrip, by: f32) {
        let Some(clip) = self.sound_mut(id) else { return };
        let (start, end) = (clip.start, clip.end());
        match grip {
            FilmGrip::Whole => {
                let last = (Self::LONGEST - clip.seconds).max(0.0);
                clip.start = Self::on_frame(start + by).clamp(0.0, last);
            }
            FilmGrip::Start => {
                // Before its first sample there is nothing to hear.
                let least = (start - clip.from).max(0.0);
                clip.start = Self::on_frame(start + by).clamp(least, end - Self::FRAME);
                clip.from += clip.start - start;
                clip.seconds = end - clip.start;
            }
            FilmGrip::End => {
                let most = (start - clip.from + clip.sound.seconds()).min(Self::LONGEST);
                clip.seconds = Self::on_frame(end + by).min(most).max(start + Self::FRAME) - start;
            }
        }
        let end = clip.end();
        self.make_room(end);
    }

    pub(super) fn repeat_sound(&mut self, id: u32) -> Option<u32> {
        let clip = self.sound(id)?.clone();
        if self.sounds.len() >= Self::MOST_CLIPS || clip.end() + clip.seconds > Self::LONGEST {
            return None;
        }
        let id = self.next_sound();
        let start = Self::after(clip.end());
        self.sounds.push(SoundClip { id, start, ..clip });
        let end = self.sounds.last().map_or(0.0, SoundClip::end);
        self.make_room(end);
        Some(id)
    }

    /// Each movement that comes while a sound is heard goes to its rhythm: to
    /// the pulse that is nearest, or one to each pulse, in their order.
    pub fn follow_taps(&mut self, id: u32, is_each: bool) {
        let taps: Vec<_> = self.sound(id).map(|clip| clip.taps().collect()).unwrap_or_default();
        let (Some(first), Some(last)) = (taps.first().copied(), taps.last().copied()) else {
            return;
        };
        let mut moves: Vec<_> = self
            .tracks
            .iter()
            .flat_map(|track| track.clips.iter().map(|clip| (clip.start, track.object, clip.id)))
            .filter(|(start, ..)| *start <= last)
            .collect();
        moves.sort_by(|one, other| one.0.total_cmp(&other.0));
        let nearest = |time: f32| {
            let near = taps.iter().enumerate();
            let near = near.min_by(|a, b| (a.1 - time).abs().total_cmp(&(b.1 - time).abs()));
            near.map_or(0, |(index, _)| index)
        };
        let begins = moves.first().map_or(0, |(start, ..)| nearest(start.max(first)));
        for (index, (start, object, clip)) in moves.into_iter().enumerate() {
            let place = if is_each { begins + index } else { nearest(start) };
            let Some(tap) = taps.get(place) else { break };
            self.carry(FilmPiece::Clip(object, clip), FilmGrip::Whole, tap - start);
        }
    }

    pub(super) fn has_right_sounds(&self) -> bool {
        let mut ids: Vec<_> = self.sounds.iter().map(|clip| clip.id).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.len() == self.sounds.len()
            && ids.len() <= Self::MOST_CLIPS
            && self.sounds.iter().all(SoundClip::is_right)
    }
}
