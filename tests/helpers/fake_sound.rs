use std::cell::RefCell;
use std::rc::Rc;

use yuragi::core::errors::Failure;
use yuragi::core::platform::{Microphone, SoundFormat, SoundSource, Speaker};
use yuragi::features::editor::SoundRoom;

/// Speakers and a microphone that live in the test.
#[derive(Clone, Default)]
pub struct FakeSound {
    pub source: Rc<RefCell<Option<SoundSource>>>,
    /// How many times the speakers were asked.
    pub plays: Rc<RefCell<u32>>,
    /// What the microphone will hear.
    pub voice: Rc<RefCell<Vec<f32>>>,
    pub listens: Rc<RefCell<bool>>,
    /// Nothing is plugged in.
    pub broken: bool,
}

impl FakeSound {
    pub const RATE: u32 = 8000;

    pub fn room(&self) -> SoundRoom {
        SoundRoom::new(Box::new(self.clone()), Box::new(self.clone()))
    }

    /// Hears the speakers for a while.
    pub fn hear(&self, samples: usize) -> Vec<f32> {
        self.hear_at(samples, Self::RATE)
    }

    /// The same with better speakers, for a video.
    pub fn hear_at(&self, samples: usize, rate: u32) -> Vec<f32> {
        let mut out = vec![0.0; samples];
        if let Some(source) = self.source.borrow_mut().as_mut() {
            source(&mut out, SoundFormat { rate, sides: 1 });
        }
        out
    }
}

impl Speaker for FakeSound {
    fn play(&mut self, source: SoundSource) -> Result<(), Failure> {
        *self.plays.borrow_mut() += 1;
        if self.broken {
            return Err(Failure::NoSpeaker);
        }
        *self.source.borrow_mut() = Some(source);
        Ok(())
    }

    fn stop(&mut self) {
        *self.source.borrow_mut() = None;
    }
}

impl Microphone for FakeSound {
    fn start(&mut self) -> Result<u32, Failure> {
        if self.broken {
            return Err(Failure::NoMicrophone);
        }
        *self.listens.borrow_mut() = true;
        Ok(Self::RATE)
    }

    fn heard(&mut self) -> Vec<f32> {
        self.voice.take()
    }

    fn stop(&mut self) {
        *self.listens.borrow_mut() = false;
    }
}
