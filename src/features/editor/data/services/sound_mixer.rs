use super::super::models::{Sound, SoundClip};
use crate::core::platform::SoundFormat;
use crate::core::theme::YuragiMotion;

/// All the sounds of a timeline, heard together.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoundMixer {
    pub clips: Vec<SoundClip>,
}

impl SoundMixer {
    /// Fills what the speakers ask for, from a moment of the timeline on.
    /// Gives the moment that comes after.
    pub fn fill(&self, time: f64, format: SoundFormat, out: &mut [f32]) -> f64 {
        let step = 1.0 / f64::from(format.rate.max(1));
        let mut time = time;
        for frame in out.chunks_mut(format.sides.max(1)) {
            for (side, sample) in frame.iter_mut().enumerate() {
                *sample = self.at(time, side);
            }
            time += step;
        }
        time
    }

    /// What is heard at a moment by a side.
    #[must_use]
    pub fn at(&self, time: f64, side: usize) -> f32 {
        let heard = self.clips.iter().map(|clip| {
            let gain = clip.gain(time);
            if gain <= 0.0 {
                return 0.0;
            }
            let place = time - f64::from(clip.start) + f64::from(clip.from);
            clip.sound.wave().at(place, side) * gain
        });
        soft(heard.sum())
    }
}

/// A short sound that began because something happened.
#[derive(Debug, Clone)]
pub struct Shot {
    pub sound: Sound,
    /// Where one is as it came.
    pub gain: f32,
    pub along: f64,
}

impl Shot {
    /// Adds the ones that are heard now, and forgets the ones that ended.
    pub fn fill(shots: &mut Vec<Self>, format: SoundFormat, out: &mut [f32]) {
        let step = 1.0 / f64::from(format.rate.max(1));
        for frame in out.chunks_mut(format.sides.max(1)) {
            for (side, sample) in frame.iter_mut().enumerate() {
                let heard =
                    shots.iter().map(|shot| shot.sound.wave().at(shot.along, side) * shot.gain);
                *sample = soft(*sample + heard.sum::<f32>());
            }
            for shot in &mut *shots {
                shot.along += step;
            }
        }
        shots.retain(|shot| shot.along < f64::from(shot.sound.seconds()));
    }
}

/// What is too loud gets closer and closer to the limit, without breaking.
pub(super) fn soft(sample: f32) -> f32 {
    let limit = YuragiMotion::SOUND_SOFT;
    let over = sample.abs() - limit;
    if over <= 0.0 {
        return sample;
    }
    let room = 1.0 - limit;
    (limit + room * (over / room).tanh()).copysign(sample)
}
