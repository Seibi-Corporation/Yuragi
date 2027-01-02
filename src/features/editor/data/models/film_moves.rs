//! Taking the pieces of a timeline from one place to another.

use super::{Animation, Film, FilmProperty, ObjectId, SoundClip};

/// Something of a timeline that can be taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FilmPiece {
    /// The bar that says when an object is seen.
    Bar(ObjectId),
    Clip(ObjectId, u32),
    /// The value of a property at a moment.
    Point(ObjectId, FilmProperty, u32),
    Sound(u32),
    Beat(u32),
}

impl FilmPiece {
    /// Whose it is. A sound and a beat are of nobody.
    #[must_use]
    pub const fn object(self) -> Option<ObjectId> {
        match self {
            Self::Bar(object) | Self::Clip(object, _) | Self::Point(object, ..) => Some(object),
            Self::Sound(_) | Self::Beat(_) => None,
        }
    }
}

/// By where it is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FilmGrip {
    Whole,
    Start,
    End,
}

impl Film {
    /// When a piece starts and ends.
    #[must_use]
    pub fn span(&self, piece: FilmPiece) -> Option<(f32, f32)> {
        if let FilmPiece::Sound(id) = piece {
            return self.sound(id).map(|clip| (clip.start, clip.end()));
        }
        if let FilmPiece::Beat(id) = piece {
            return self.beat(id).map(|beat| (beat.start, beat.end()));
        }
        let track = self.track(piece.object()?)?;
        match piece {
            FilmPiece::Sound(_) | FilmPiece::Beat(_) => None,
            FilmPiece::Bar(_) => Some((track.start, track.end)),
            FilmPiece::Clip(_, id) => track.clip(id).map(|clip| (clip.start, clip.end())),
            FilmPiece::Point(_, property, id) => {
                track.line(property)?.point(id).map(|point| (point.time, point.time))
            }
        }
    }

    /// Takes a piece this many seconds away, as far as it can go. What goes
    /// past the end makes the timeline longer.
    pub fn carry(&mut self, piece: FilmPiece, grip: FilmGrip, by: f32) {
        if let FilmPiece::Point(object, property, id) = piece {
            self.carry_point((object, property, id), by);
            return;
        }
        if let FilmPiece::Sound(id) = piece {
            self.carry_sound(id, grip, by);
            return;
        }
        if let FilmPiece::Beat(id) = piece {
            self.carry_beat(id, grip, by);
            return;
        }
        let Some(object) = piece.object() else { return };
        let Some((start, end)) = self.span(piece) else { return };
        let (long, before) = (end - start, start);
        let (least, most) = match piece {
            FilmPiece::Bar(_) => (Self::FRAME, Self::LONGEST),
            _ => (Animation::SHORTEST, Animation::LONGEST),
        };
        let (start, end) = match grip {
            FilmGrip::Whole => {
                let start = Self::on_frame(start + by).clamp(0.0, Self::LONGEST - long);
                (start, start + long)
            }
            FilmGrip::Start => {
                let start = Self::on_frame(start + by);
                (start.clamp((end - most).max(0.0), end - least), end)
            }
            FilmGrip::End => {
                let end = Self::on_frame(end + by);
                (start, end.clamp(start + least, (start + most).min(Self::LONGEST)))
            }
        };
        let was = self.track(object).map_or(0.0, |track| track.start);
        let Some(track) = self.track_mut(object) else { return };
        match piece {
            FilmPiece::Bar(_) => {
                (track.start, track.end) = (start, end);
                if grip == FilmGrip::Whole {
                    for clip in &mut track.clips {
                        clip.start = Self::on_frame((clip.start + start - was).max(0.0));
                    }
                    for point in track.lines.iter_mut().flat_map(|line| &mut line.points) {
                        point.time = Self::on_frame((point.time + start - was).max(0.0));
                    }
                }
            }
            FilmPiece::Point(..) | FilmPiece::Sound(_) | FilmPiece::Beat(_) => {}
            FilmPiece::Clip(_, id) => {
                // The one that brings the object in goes with the start of its
                // bar, or the object would be seen before it comes.
                let brings_in = (was - before).abs() < Self::FRAME / 2.0;
                if let Some(clip) = track.clips.iter_mut().find(|clip| clip.id == id) {
                    clip.start = start;
                    clip.animation.seconds = end - start;
                }
                // It is seen while it moves.
                track.clips.sort_by(|a, b| a.start.total_cmp(&b.start));
                if brings_in && let Some(first) = track.clips.first() {
                    track.start = first.start;
                }
                track.start = track.start.min(start);
                track.end = track.end.max(end);
            }
        }
        self.seconds = self.seconds.max(end);
    }

    /// Between the points at its sides: two at once would be a jump.
    fn carry_point(&mut self, (object, property, id): (ObjectId, FilmProperty, u32), by: f32) {
        let most = self.seconds;
        let Some(line) = self.track_mut(object).and_then(|track| track.line_mut(property)) else {
            return;
        };
        let Some(index) = line.points.iter().position(|point| point.id == id) else { return };
        let before = index.checked_sub(1).map(|index| line.points[index].time + Self::FRAME);
        let after = line.points.get(index + 1).map(|point| point.time - Self::FRAME);
        let (least, most) = (before.unwrap_or(0.0), after.unwrap_or(most));
        if least <= most {
            let time = Self::on_frame(line.points[index].time + by);
            line.points[index].time = time.clamp(least, most);
        }
    }

    /// The same distance, or a little more or less to end right beside
    /// something else. `near` is how far that can be.
    #[must_use]
    pub fn beside(&self, piece: FilmPiece, grip: FilmGrip, by: f32, near: f32, now: f32) -> f32 {
        let Some((start, end)) = self.span(piece) else { return by };
        let mut places = vec![0.0, now, self.seconds];
        for track in &self.tracks {
            // The ones that go with it are no place to stop.
            let goes_along = piece == FilmPiece::Bar(track.object);
            let lines = track.lines.iter().filter(|_| !goes_along);
            places.extend(lines.flat_map(|line| {
                let is_other = move |id| piece != FilmPiece::Point(track.object, line.property, id);
                let others = line.points.iter().filter(move |point| is_other(point.id));
                others.map(|point| point.time)
            }));
            if !goes_along {
                places.extend([track.start, track.end]);
                let others = track.clips.iter();
                let others = others.filter(|clip| piece != FilmPiece::Clip(track.object, clip.id));
                places.extend(others.flat_map(|clip| [clip.start, clip.end()]));
            }
        }
        let others = self.sounds.iter().filter(|clip| piece != FilmPiece::Sound(clip.id));
        places.extend(others.flat_map(|clip| [clip.start, clip.end()]));
        // And on the rhythm of a song.
        places.extend(
            self.sounds
                .iter()
                .filter(|clip| piece != FilmPiece::Sound(clip.id))
                .flat_map(SoundClip::taps),
        );
        let others = self.beats.iter().filter(|beat| piece != FilmPiece::Beat(beat.id));
        places.extend(others.flat_map(|beat| [beat.start, beat.end()]));
        let edges: &[f32] = match grip {
            FilmGrip::Whole => &[start, end],
            FilmGrip::Start => &[start],
            FilmGrip::End => &[end],
        };
        let steps = edges.iter().flat_map(|edge| places.iter().map(move |place| place - edge));
        let nearest = steps.min_by(|a, b| (a - by).abs().total_cmp(&(b - by).abs()));
        nearest.filter(|step| (step - by).abs() <= near).unwrap_or(by)
    }

    /// Takes a piece out. The bar takes its movements with it.
    pub fn remove(&mut self, piece: FilmPiece) {
        match piece {
            FilmPiece::Bar(object) => self.tracks.retain(|track| track.object != object),
            FilmPiece::Clip(object, id) => {
                if let Some(track) = self.track_mut(object) {
                    track.clips.retain(|clip| clip.id != id);
                }
            }
            FilmPiece::Sound(id) => self.sounds.retain(|clip| clip.id != id),
            FilmPiece::Beat(id) => self.beats.retain(|beat| beat.id != id),
            // Without points, the property is as always.
            FilmPiece::Point(object, property, id) => {
                if let Some(track) = self.track_mut(object) {
                    if let Some(line) = track.line_mut(property) {
                        line.points.retain(|point| point.id != id);
                    }
                    track.lines.retain(|line| !line.points.is_empty());
                }
            }
        }
    }

    /// Puts the same movement right after itself. Returns the new one.
    pub fn repeat(&mut self, piece: FilmPiece) -> Option<FilmPiece> {
        if let FilmPiece::Sound(id) = piece {
            return self.repeat_sound(id).map(FilmPiece::Sound);
        }
        let FilmPiece::Clip(object, id) = piece else { return None };
        let clip = self.track(object)?.clip(id)?.clone();
        let new = self.add_clip(object, clip.animation, clip.end())?;
        let track = self.track_mut(object)?;
        let copy = track.clips.iter_mut().find(|one| one.id == new)?;
        copy.goes_out = clip.goes_out;
        Some(FilmPiece::Clip(object, new))
    }
}
