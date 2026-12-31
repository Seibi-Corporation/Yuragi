use std::f32::consts::{PI, TAU};

use super::super::models::{ReadyNoise, Sound};
use super::SoundReader;
use super::tricks::chance;

/// Makes the short sounds that come with the app, from waves and noise.
pub struct NoiseMaker;

impl NoiseMaker {
    pub const RATE: u32 = 44_100;

    #[must_use]
    pub fn make(kind: ReadyNoise) -> Sound {
        let seconds = match kind {
            ReadyNoise::Tick | ReadyNoise::Click => 0.05,
            ReadyNoise::Typing => 0.07,
            ReadyNoise::Pop | ReadyNoise::Drop => 0.16,
            ReadyNoise::Clack => 0.24,
            ReadyNoise::Zap => 0.3,
            ReadyNoise::Whoosh | ReadyNoise::Wrong | ReadyNoise::Slide => 0.45,
            ReadyNoise::Success => 0.7,
            ReadyNoise::Magic | ReadyNoise::Steam => 1.0,
            ReadyNoise::Ding | ReadyNoise::Boom => 1.3,
            ReadyNoise::Motor => 1.2,
        };
        let rate = Self::RATE as f32;
        let count = (seconds * rate) as usize;
        let mut voice = Voice::default();
        let samples: Vec<f32> = (0..count)
            .map(|index| {
                let time = index as f32 / rate;
                // No sound begins or ends with a click.
                let edge = (time / 0.002).min((seconds - time) / 0.012).clamp(0.0, 1.0);
                voice.at(kind, time, seconds, index) * edge
            })
            .collect();
        // All of them are heard as loud.
        let loudest = samples.iter().fold(0.001_f32, |most, one| most.max(one.abs()));
        let samples: Vec<_> = samples.into_iter().map(|one| one / loudest * 0.7).collect();
        SoundReader::from_voice(&samples, Self::RATE)
    }

    /// A note of a block, as a small music box. The one in the middle is the A
    /// that orchestras tune with.
    #[must_use]
    pub fn note(step: u8) -> Sound {
        let hertz = 440.0 * 2.0_f32.powf((f32::from(step) - 12.0) / 12.0);
        let rate = Self::RATE as f32;
        let samples = (0..(1.1 * rate) as usize).map(|index| {
            let time = index as f32 / rate;
            let edge = (time / 0.004).min((1.1 - time) / 0.05).clamp(0.0, 1.0);
            let wave = |times: f32| (time * hertz * times * TAU).sin();
            let body = wave(1.0) + 0.35 * wave(2.0) + 0.12 * wave(4.0) * (-time * 14.0).exp();
            body * (-time * 4.5).exp() * edge * 0.5
        });
        SoundReader::from_voice(&samples.collect::<Vec<_>>(), Self::RATE)
    }
}

/// What a sound remembers from one sample to the next.
#[derive(Default)]
struct Voice {
    turn: [f32; 4],
    low: [f32; 2],
}

impl Voice {
    /// A wave whose tone can change.
    fn wave(&mut self, index: usize, hertz: f32) -> f32 {
        let turn = &mut self.turn[index];
        *turn = (*turn + hertz / NoiseMaker::RATE as f32).fract();
        (*turn * TAU).sin()
    }

    /// Noise without what is over a tone.
    fn hiss(&mut self, index: usize, sample: usize, hertz: f32) -> f32 {
        let white = chance(sample, index + 5) * 2.0 - 1.0;
        let part = 1.0 - (-TAU * hertz / NoiseMaker::RATE as f32).exp();
        let low = &mut self.low[index];
        *low += (white - *low) * part;
        *low
    }

    fn at(&mut self, kind: ReadyNoise, time: f32, seconds: f32, index: usize) -> f32 {
        let fall = |speed: f32| (-time * speed).exp();
        let after = |start: f32, speed: f32| {
            if time < start { 0.0 } else { (-(time - start) * speed).exp() }
        };
        let along = time / seconds;
        let swell = (along * PI).sin();
        match kind {
            ReadyNoise::Tick => self.wave(0, 2400.0) * fall(160.0),
            ReadyNoise::Click => {
                self.wave(0, 1500.0) * fall(130.0) + self.hiss(0, index, 9000.0) * fall(320.0)
            }
            ReadyNoise::Typing => {
                let body = self.wave(0, 320.0) * fall(90.0) * 0.6;
                body + self.hiss(0, index, 5200.0) * (fall(260.0) + after(0.03, 300.0) * 0.5)
            }
            ReadyNoise::Clack => {
                // It lets go, and it hits at the other side.
                let hit = after(0.07, 38.0);
                let go = self.hiss(0, index, 3800.0) * fall(220.0) * 0.5;
                let metal =
                    self.wave(0, 1180.0) * hit * 0.35 + self.wave(1, 2090.0) * hit * hit * 0.2;
                go + metal
                    + self.wave(2, 170.0) * hit
                    + self.hiss(1, index, 2600.0) * after(0.07, 120.0)
            }
            ReadyNoise::Pop => self.wave(0, 260.0 + 900.0 * along) * fall(26.0),
            ReadyNoise::Drop => self.wave(0, 520.0 + 1500.0 * along * along) * fall(24.0),
            ReadyNoise::Ding => {
                let one = self.wave(0, 1046.5) * fall(3.4);
                one + self.wave(1, 2093.0 * 1.003) * fall(5.5) * 0.4
                    + self.wave(2, 3135.9 * 1.01) * fall(9.0) * 0.22
            }
            ReadyNoise::Whoosh => self.hiss(0, index, 400.0 + 3600.0 * swell) * swell.powi(2),
            ReadyNoise::Steam => self.hiss(0, index, 7000.0) * swell.powf(0.6) * fall(1.2),
            ReadyNoise::Boom => {
                let deep = self.wave(0, 38.0 + 90.0 * fall(9.0)) * fall(3.6);
                deep + self.hiss(0, index, 300.0 + 2600.0 * fall(7.0)) * fall(4.4) * 1.6
            }
            ReadyNoise::Zap => {
                let jump = chance(index / 260, 9);
                let buzz = self.wave(0, 300.0 + 2600.0 * jump).signum() * 0.4;
                (buzz + self.hiss(0, index, 8000.0))
                    * fall(9.0)
                    * (0.35 + 0.65 * chance(index / 400, 2))
            }
            ReadyNoise::Slide => self.wave(0, 300.0 * (2.2 * along).exp2()) * swell.sqrt(),
            ReadyNoise::Magic => {
                let step = ((time / 0.07) as usize).min(9);
                let notes = [0.0, 4.0, 7.0, 12.0, 16.0, 19.0, 24.0, 28.0, 31.0, 36.0_f32];
                let hertz = 523.25 * (notes[step] / 12.0).exp2();
                let start = step as f32 * 0.07;
                let ring = (-(time - start) * 7.0).exp();
                (self.wave(0, hertz) + self.wave(1, hertz * 2.0) * 0.3) * ring * fall(0.8)
            }
            ReadyNoise::Success => {
                let note = |start: f32| after(start, 5.0) * ((time - start) / 0.01).clamp(0.0, 1.0);
                let (one, two, three) = (note(0.0), note(0.11), note(0.22));
                self.wave(0, 523.25) * one
                    + self.wave(1, 659.25) * two
                    + self.wave(2, 783.99) * three
            }
            ReadyNoise::Wrong => {
                let hertz = if time < 0.18 { 196.0 } else { 146.8 };
                let step = if (0.15..0.19).contains(&time) { 0.0 } else { 1.0 };
                let one = self.wave(0, hertz);
                (one + self.wave(1, hertz * 3.0) / 3.0 + self.wave(2, hertz * 5.0) / 5.0) * step
            }
            ReadyNoise::Motor => {
                let speed = 46.0 + 40.0 * swell;
                let beat = self.wave(0, speed);
                let body =
                    beat + self.wave(1, speed * 2.0) * 0.5 + self.wave(2, speed * 5.0) * 0.18;
                (body + self.hiss(0, index, 900.0) * (0.5 + beat * 0.5)) * swell.sqrt()
            }
        }
    }
}
