//! Taking the pieces of a timeline from one place to another.

use super::{Animation, Film, ObjectId};

/// Something of a timeline that can be taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FilmPiece {
    /// The bar that says when an object is seen.
    Bar(ObjectId),
    Clip(ObjectId, u32),
}

impl FilmPiece {
    #[must_use]
    pub const fn object(self) -> ObjectId {
        match self {
            Self::Bar(object) | Self::Clip(object, _) => object,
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
        let track = self.track(piece.object())?;
        match piece {
            FilmPiece::Bar(_) => Some((track.start, track.end)),
            FilmPiece::Clip(_, id) => track.clip(id).map(|clip| (clip.start, clip.end())),
        }
    }

    /// Takes a piece this many seconds away, as far as it can go. What goes
    /// past the end makes the timeline longer.
    pub fn carry(&mut self, piece: FilmPiece, grip: FilmGrip, by: f32) {
        let Some((start, end)) = self.span(piece) else { return };
        let (long, before) = (end - start, start);
        let (least, most) = match piece {
            FilmPiece::Bar(_) => (Self::FRAME, Self::LONGEST),
            FilmPiece::Clip(..) => (Animation::SHORTEST, Animation::LONGEST),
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
        let was = self.track(piece.object()).map_or(0.0, |track| track.start);
        let Some(track) = self.track_mut(piece.object()) else { return };
        match piece {
            FilmPiece::Bar(_) => {
                (track.start, track.end) = (start, end);
                if grip == FilmGrip::Whole {
                    for clip in &mut track.clips {
                        clip.start = Self::on_frame((clip.start + start - was).max(0.0));
                    }
                }
            }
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

    /// The same distance, or a little more or less to end right beside
    /// something else. `near` is how far that can be.
    #[must_use]
    pub fn beside(&self, piece: FilmPiece, grip: FilmGrip, by: f32, near: f32, now: f32) -> f32 {
        let Some((start, end)) = self.span(piece) else { return by };
        let mut places = vec![0.0, now, self.seconds];
        for track in &self.tracks {
            // The ones that go with it are no place to stop.
            let goes_along = piece == FilmPiece::Bar(track.object);
            if !goes_along {
                places.extend([track.start, track.end]);
                let others = track.clips.iter();
                let others = others.filter(|clip| piece != FilmPiece::Clip(track.object, clip.id));
                places.extend(others.flat_map(|clip| [clip.start, clip.end()]));
            }
        }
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
        }
    }

    /// Puts the same movement right after itself. Returns the new one.
    pub fn repeat(&mut self, piece: FilmPiece) -> Option<FilmPiece> {
        let FilmPiece::Clip(object, id) = piece else { return None };
        let clip = self.track(object)?.clip(id)?.clone();
        let new = self.add_clip(object, clip.animation, clip.end())?;
        let track = self.track_mut(object)?;
        let copy = track.clips.iter_mut().find(|one| one.id == new)?;
        copy.goes_out = clip.goes_out;
        Some(FilmPiece::Clip(object, new))
    }
}
