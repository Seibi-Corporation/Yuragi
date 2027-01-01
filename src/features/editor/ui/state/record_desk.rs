use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::{Sender, TryRecvError, channel};

use egui::{Context, Rect, vec2};

use super::record_clock::{RecordClock, SoundTap};
use super::{SoundRoom, VideoProgress, VideoWork};
use crate::core::errors::Failure;
use crate::core::platform::{Microphone, SoundFormat};
use crate::core::theme::YuragiMotion;
use crate::core::video::{Recorder, Taped, Ticket, VideoQuality};

/// Who tells the story.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Voicing {
    Nobody,
    /// With the microphone that the computer uses.
    #[default]
    Usual,
    /// With one of the list.
    Named(usize),
}

/// What part of the window goes to the video.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RecordPart {
    #[default]
    Window,
    Canvas,
}

/// What happens now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RecordStage {
    Nothing,
    /// The seconds until it begins.
    Soon(f64),
    Live,
    Resting,
    /// It ended, and the file is being closed.
    Saving,
}

/// A recording that goes on.
struct Live {
    taped: Sender<Taped>,
    clock: RecordClock,
    /// The pictures that wait for who writes them.
    waiting: Arc<AtomicUsize>,
    /// When the next picture is taken.
    next: f64,
    /// Samples in a second, when there is a voice.
    voice: Option<u32>,
    /// How loud it is now, from 0 to 1.
    level: f32,
}

/// Records the window while it is used.
#[derive(Default)]
pub struct RecordDesk {
    pub is_open: bool,
    pub voicing: Voicing,
    /// The microphones that there are.
    pub names: Vec<String>,
    pub has_sound: bool,
    pub part: RecordPart,
    pub quality: VideoQuality,
    microphone: Option<Box<dyn Microphone>>,
    is_wanted: bool,
    /// Where it will go, and when it begins.
    soon: Option<(PathBuf, f64)>,
    live: Option<Live>,
    work: Option<VideoWork>,
    /// Its buttons are in a bar already.
    pub is_shown: bool,
}

impl fmt::Debug for RecordDesk {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut one = formatter.debug_struct(stringify!(RecordDesk));
        one.field(stringify!(voicing), &self.voicing).finish()
    }
}

impl RecordDesk {
    /// How many pictures can wait. With more, the next one is not taken.
    const MOST_WAITING: usize = 4;
    const EAR: usize = 0;

    #[must_use]
    pub fn new(microphone: Box<dyn Microphone>) -> Self {
        Self { microphone: Some(microphone), has_sound: true, ..Self::default() }
    }

    /// Opens its window, or ends what is being recorded.
    pub fn open_or_stop(&mut self, room: &mut SoundRoom) {
        match self.stage(0.0) {
            RecordStage::Nothing => {
                self.names = self.microphone.iter().flat_map(|one| one.names()).collect();
                if matches!(self.voicing, Voicing::Named(index) if index >= self.names.len()) {
                    self.voicing = Voicing::Usual;
                }
                self.is_open = true;
            }
            RecordStage::Soon(_) => self.soon = None,
            RecordStage::Live | RecordStage::Resting => self.stop(room),
            RecordStage::Saving => {}
        }
    }

    /// `now` is the time of the app.
    #[must_use]
    pub fn stage(&self, now: f64) -> RecordStage {
        match (&self.soon, &self.live, &self.work) {
            (Some((_, begins)), ..) => RecordStage::Soon(begins - now),
            (_, Some(live), _) if live.clock.now().is_some() => RecordStage::Live,
            (_, Some(_), _) => RecordStage::Resting,
            (.., Some(_)) => RecordStage::Saving,
            _ => RecordStage::Nothing,
        }
    }

    /// The seconds of the video until now.
    #[must_use]
    pub fn seconds(&self) -> f32 {
        self.live.as_ref().map_or(0.0, |live| live.clock.passed() as f32)
    }

    /// How loud the voice is, when there is one.
    #[must_use]
    pub fn level(&self) -> Option<f32> {
        self.live.as_ref().filter(|live| live.voice.is_some()).map(|live| live.level)
    }

    /// The person knows how they want it, and has to say where.
    pub const fn want(&mut self) {
        self.is_open = false;
        self.is_wanted = true;
    }

    /// Says it once, to who opens the window of files.
    pub fn take_wish(&mut self) -> bool {
        std::mem::take(&mut self.is_wanted)
    }

    /// It begins a little later, so the person has time to get ready.
    pub fn begin_soon(&mut self, ctx: &Context, path: PathBuf) {
        let now = ctx.input(|input| input.time);
        self.soon = Some((path, now + YuragiMotion::RECORD_SOON));
        ctx.request_repaint();
    }

    fn begin(&mut self, ctx: &Context, path: PathBuf, room: &mut SoundRoom) -> Result<(), Failure> {
        let mut voice = None;
        if let Some(microphone) = self.microphone.as_mut()
            && self.voicing != Voicing::Nobody
        {
            let name = match self.voicing {
                Voicing::Named(index) => self.names.get(index).cloned(),
                _ => None,
            };
            microphone.use_one(name);
            voice = Some(microphone.start()?);
        }
        let (taped, told) = channel();
        let clock = RecordClock::start();
        if self.has_sound {
            room.tap(Some(SoundTap { taped: taped.clone(), clock: clock.clone() }));
        }
        let quality = self.quality;
        let make =
            move |path: &Path, _: &VideoProgress, _: &dyn Fn()| Recorder::run(path, quality, &told);
        self.work = Some(VideoWork::begin(ctx, path, make));
        let waiting = Arc::default();
        self.live = Some(Live { taped, clock, waiting, next: 0.0, voice, level: 0.0 });
        Ok(())
    }

    /// Rests, or goes on.
    pub fn turn(&mut self) {
        self.hear();
        if let Some(live) = &self.live {
            live.clock.turn();
        }
        // What was heard while it rested is not for the video.
        if let Some(microphone) = &mut self.microphone {
            microphone.heard();
        }
    }

    pub fn stop(&mut self, room: &mut SoundRoom) {
        self.hear();
        room.tap(None);
        if let Some(microphone) = &mut self.microphone {
            microphone.stop();
        }
        if let Some(live) = self.live.take() {
            // It only fails when who writes it failed before, and that is told.
            let _ = live.taped.send(Taped::End { time: live.clock.passed() });
        }
    }

    /// Takes what the microphone heard until now.
    fn hear(&mut self) {
        let (Some(live), Some(microphone)) = (&mut self.live, &mut self.microphone) else { return };
        let (Some(rate), Some(time)) = (live.voice, live.clock.now()) else { return };
        let samples = microphone.heard();
        let peak = samples.iter().fold(0.0, |most: f32, one| most.max(one.abs()));
        // It goes up at once and comes down slowly, as the eye expects.
        live.level = peak.max(live.level * YuragiMotion::RECORD_FALL);
        if !samples.is_empty() {
            let format = SoundFormat { rate, sides: 1 };
            let _ = live.taped.send(Taped::Sound { ear: Self::EAR, samples, format, time });
        }
    }

    /// Lets it go on. `canvas` is where the drawing is in the window. Says how it
    /// went when it ends.
    pub fn go_on(
        &mut self,
        ctx: &Context,
        room: &mut SoundRoom,
        canvas: Rect,
    ) -> Option<Result<PathBuf, Failure>> {
        let now = ctx.input(|input| input.time);
        if self.soon.is_some() {
            ctx.request_repaint();
        }
        if let Some((path, _)) = self.soon.take_if(|(_, begins)| *begins <= now)
            && let Err(failure) = self.begin(ctx, path, room)
        {
            return Some(Err(failure));
        }
        self.hear();
        if self.live.is_some() {
            self.take_picture(ctx, canvas);
            // While it rests nothing changes by itself.
            if self.stage(now) == RecordStage::Live {
                ctx.request_repaint();
            }
        }
        let answer = match self.work.as_ref()?.answer.try_recv() {
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(Failure::VideoFailed),
            Ok(answer) => answer,
        };
        // The disk can be full in the middle of it.
        self.stop(room);
        self.work.take().map(|work| answer.map(|()| work.path))
    }

    fn take_picture(&mut self, ctx: &Context, canvas: Rect) {
        let Some(live) = &mut self.live else { return };
        let Some(time) = live.clock.now().filter(|time| *time >= live.next) else { return };
        let rate = f64::from(Recorder::RATE);
        live.next = ((time * rate).floor() + 1.0) / rate;
        let Some(ticket) = Ticket::take(&live.waiting, Self::MOST_WAITING) else { return };
        let scale = ctx.pixels_per_point();
        let part = (self.part == RecordPart::Canvas).then(|| {
            let corner = canvas.min - ctx.content_rect().min;
            Rect::from_min_size((corner * scale).round().to_pos2(), (canvas.size() * scale).round())
        });
        let part = part.filter(|part| part.size().min_elem() > vec2(1.0, 1.0).length());
        let taped = live.taped.clone();
        ctx.request_screenshot(move |image| {
            let _ = taped.send(Taped::Picture { image, part, time, ticket });
        });
    }

    /// The app closes: the video has to be whole.
    pub fn finish(&mut self, room: &mut SoundRoom) {
        self.stop(room);
        if let Some(work) = self.work.take() {
            // Who writes it has little left. If it takes more, something is wrong.
            let _ = work.answer.recv_timeout(YuragiMotion::RECORD_CLOSE);
        }
    }
}
