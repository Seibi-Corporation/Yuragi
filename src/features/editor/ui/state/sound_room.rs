use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};

use egui::Context;

use super::super::super::data::models::{ObjectId, ReadyNoise, Sound, SoundClip};
use super::super::super::data::services::{Shot, SoundMixer, SoundReader, Tone, ToneMixer};
use crate::core::errors::Failure;
use crate::core::platform::{Microphone, SoundFormat, Speaker};
use crate::core::theme::YuragiMotion;

/// What is heard now, and where it goes. The speakers read it from their own
/// thread.
#[derive(Debug, Default)]
pub(super) struct Tape {
    mixer: SoundMixer,
    time: f64,
    buzzers: ToneMixer,
    pub(super) shots: Vec<Shot>,
}

/// A voice while it is recorded.
#[derive(Debug, Default)]
pub struct Voice {
    pub name: String,
    /// The moment of the timeline where it starts.
    pub start: f32,
    pub rate: u32,
    pub samples: Vec<f32>,
}

impl Voice {
    #[must_use]
    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / self.rate.max(1) as f32
    }

    /// The loudest between two moments of it.
    #[must_use]
    pub fn peak(&self, from: f32, to: f32) -> f32 {
        let place =
            |time: f32| ((time.max(0.0) * self.rate as f32) as usize).min(self.samples.len());
        let samples = &self.samples[place(from)..place(to).max(place(from))];
        samples.iter().fold(0.0, |most: f32, sample| most.max(sample.abs()))
    }
}

struct Arriving {
    /// The piece that plays it. If not, it goes to the timeline.
    block: Option<ObjectId>,
    name: String,
    /// The moment where it goes.
    time: f32,
    sound: Receiver<Result<Sound, Failure>>,
}

/// A sound that was read.
pub struct Arrived {
    pub block: Option<ObjectId>,
    pub name: String,
    /// The moment of the timeline where it goes.
    pub time: f32,
    pub sound: Sound,
}

/// The speakers and the microphone, and the sounds on their way.
#[derive(Default)]
pub struct SoundRoom {
    speaker: Option<Box<dyn Speaker>>,
    microphone: Option<Box<dyn Microphone>>,
    pub(super) tape: Arc<Mutex<Tape>>,
    pub(super) is_on: bool,
    /// The speakers did not answer: they are not asked again in each picture.
    pub(super) is_broken: bool,
    voice: Option<Voice>,
    arriving: Vec<Arriving>,
    is_wanted: bool,
    /// The piece that asked for a sound.
    wanted_by: Option<ObjectId>,
    /// The sounds of the app that were already used.
    pub(super) ready: BTreeMap<ReadyNoise, Sound>,
    pub(super) notes: BTreeMap<u8, Sound>,
    failure: Option<Failure>,
}

impl fmt::Debug for SoundRoom {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct(stringify!(SoundRoom)).field(stringify!(voice), &self.voice).finish()
    }
}

impl SoundRoom {
    #[must_use]
    pub fn new(speaker: Box<dyn Speaker>, microphone: Box<dyn Microphone>) -> Self {
        Self { speaker: Some(speaker), microphone: Some(microphone), ..Self::default() }
    }

    /// One that only sounds.
    #[must_use]
    pub fn silent_of_voice(speaker: Box<dyn Speaker>) -> Self {
        Self { speaker: Some(speaker), ..Self::default() }
    }

    /// A person wants to choose a sound.
    pub const fn want(&mut self) {
        self.is_wanted = true;
        self.wanted_by = None;
    }

    /// The same, for a piece of a rule.
    pub const fn want_for(&mut self, block: ObjectId) {
        self.is_wanted = true;
        self.wanted_by = Some(block);
    }

    /// Says it once, to who opens the window of files.
    pub fn take_wish(&mut self) -> bool {
        std::mem::take(&mut self.is_wanted)
    }

    /// What went wrong, once.
    pub const fn take_failure(&mut self) -> Option<Failure> {
        self.failure.take()
    }

    #[must_use]
    pub const fn voice(&self) -> Option<&Voice> {
        self.voice.as_ref()
    }

    /// It goes to the timeline, or to the piece that asked for it.
    pub fn bring_wanted(&mut self, ctx: &Context, path: PathBuf, time: f32) {
        let block = self.wanted_by.take();
        self.bring(ctx, path, time);
        if let Some(last) = self.arriving.last_mut() {
            last.block = block;
        }
    }

    /// Reads a file apart, so a long song does not stop what moves.
    pub fn bring(&mut self, ctx: &Context, path: PathBuf, time: f32) {
        let (sender, sound) = channel();
        let name = path.file_stem().map(|name| name.to_string_lossy().into_owned());
        self.arriving.push(Arriving { block: None, name: name.unwrap_or_default(), time, sound });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            // It only fails when the diagram was closed: nobody waits for it.
            let _ = sender.send(SoundReader::file(&path));
            ctx.request_repaint();
        });
    }

    /// The sounds that are ready.
    pub fn arrived(&mut self) -> Vec<Arrived> {
        let mut ready = Vec::new();
        self.arriving.retain_mut(|one| match one.sound.try_recv() {
            Err(TryRecvError::Empty) => true,
            Err(TryRecvError::Disconnected) => false,
            Ok(Ok(sound)) => {
                let name = std::mem::take(&mut one.name);
                ready.push(Arrived { block: one.block, name, time: one.time, sound });
                false
            }
            Ok(Err(wrong)) => {
                self.failure = Some(wrong);
                false
            }
        });
        ready
    }

    /// Plays the sounds of this moment. Gives the moment that the picture
    /// should show, to go along with what is heard.
    pub fn follow(&mut self, clips: &[SoundClip], time: f32) -> f32 {
        if clips.is_empty() && !self.is_on {
            return time;
        }
        if self.is_broken {
            return time;
        }
        if !self.is_on {
            self.start(clips, time);
            return time;
        }
        let Ok(mut tape) = self.tape.lock() else { return time };
        if tape.mixer.clips != clips {
            tape.mixer.clips = clips.to_vec();
        }
        let apart = (tape.time - f64::from(time)) as f32;
        if apart.abs() > YuragiMotion::SOUND_APART {
            tape.time = f64::from(time);
            return time;
        }
        apart.mul_add(YuragiMotion::SOUND_PULL, time)
    }

    /// The buzzers of a circuit that sound now.
    pub fn buzz(&mut self, tones: &[Tone]) {
        if !self.is_on && !self.is_broken && !tones.is_empty() {
            self.start(&[], 0.0);
        }
        if let Ok(mut tape) = self.tape.lock() {
            tape.buzzers.set(tones);
        }
    }

    pub(super) fn start(&mut self, clips: &[SoundClip], time: f32) {
        let mixer = SoundMixer { clips: clips.to_vec() };
        self.tape = Arc::new(Mutex::new(Tape { mixer, time: f64::from(time), ..Tape::default() }));
        let tape = Arc::clone(&self.tape);
        let source = move |out: &mut [f32], format: SoundFormat| match tape.lock() {
            Ok(mut tape) => {
                let now = tape.time;
                tape.time = tape.mixer.fill(now, format, out);
                tape.buzzers.fill(format, out);
                Shot::fill(&mut tape.shots, format, out);
            }
            Err(_) => out.fill(0.0),
        };
        let played = self.speaker.as_mut().map(|speaker| speaker.play(Box::new(source)));
        match played {
            Some(Ok(())) => self.is_on = true,
            Some(Err(failure)) => {
                self.failure = Some(failure);
                self.is_broken = true;
            }
            None => self.is_broken = true,
        }
    }

    /// The film stops, and the buzzers of a circuit go on.
    pub fn rest(&mut self) {
        if let Ok(mut tape) = self.tape.lock() {
            tape.mixer.clips.clear();
        }
    }

    /// Nothing more is heard. The next time, the speakers are asked again.
    pub fn hush(&mut self) {
        if std::mem::take(&mut self.is_on)
            && let Some(speaker) = &mut self.speaker
        {
            speaker.stop();
        }
        self.is_broken = false;
    }

    /// Starts to hear the voice. Says if there is somebody to hear it.
    pub fn record(&mut self, name: String, start: f32) -> bool {
        let rate = match self.microphone.as_mut().map(|microphone| microphone.start()) {
            Some(Ok(rate)) => rate,
            Some(Err(failure)) => {
                self.failure = Some(failure);
                return false;
            }
            None => {
                self.failure = Some(Failure::NoMicrophone);
                return false;
            }
        };
        self.voice = Some(Voice { name, start, rate, samples: Vec::new() });
        true
    }

    /// Takes what the microphone heard until now.
    pub fn hear(&mut self) {
        if let (Some(voice), Some(microphone)) = (&mut self.voice, &mut self.microphone) {
            voice.samples.extend(microphone.heard());
        }
    }

    /// The whole voice, and the microphone closes.
    pub fn finish_voice(&mut self) -> Option<Voice> {
        self.hear();
        let voice = self.voice.take();
        if let Some(microphone) = self.microphone.as_mut().filter(|_| voice.is_some()) {
            microphone.stop();
        }
        voice
    }
}
