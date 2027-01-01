use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use egui::Context;

use crate::core::constants::FileNames;
use crate::core::errors::Failure;
use crate::core::video::VideoQuality;

/// How far a video is. Who makes it and who looks at it both have it.
#[derive(Debug, Default)]
pub struct VideoProgress {
    done: AtomicU32,
    all: AtomicU32,
    is_left: AtomicBool,
}

impl VideoProgress {
    pub fn tell(&self, done: u32, all: u32) {
        self.done.store(done, Ordering::Relaxed);
        self.all.store(all, Ordering::Relaxed);
    }

    /// From 0 to 1.
    #[must_use]
    pub fn part(&self) -> f32 {
        let all = self.all.load(Ordering::Relaxed).max(1);
        self.done.load(Ordering::Relaxed) as f32 / all as f32
    }

    /// Nobody wants it any more.
    pub fn leave(&self) {
        self.is_left.store(true, Ordering::Relaxed);
    }

    #[must_use]
    pub fn is_left(&self) -> bool {
        self.is_left.load(Ordering::Relaxed)
    }
}

/// A video on its way, or another file that the drawing goes to.
#[derive(Debug)]
pub struct VideoWork {
    pub path: PathBuf,
    pub progress: Arc<VideoProgress>,
    /// The moment when it started.
    pub started: f64,
    pub answer: Receiver<Result<(), Failure>>,
}

impl VideoWork {
    /// Makes a file in another thread, so the person goes on.
    #[must_use]
    pub fn begin(
        ctx: &Context,
        path: PathBuf,
        make: impl FnOnce(&Path, &VideoProgress, &dyn Fn()) -> Result<(), Failure> + Send + 'static,
    ) -> Self {
        let (sender, answer) = channel();
        let progress = Arc::new(VideoProgress::default());
        let started = ctx.input(|input| input.time);
        let work = Self { path: path.clone(), progress: Arc::clone(&progress), started, answer };
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let tell = || ctx.request_repaint();
            let made = Self::write(&path, &progress, |path| make(path, &progress, &tell));
            // It only fails when the app has closed: there is nobody to tell.
            let _ = sender.send(made);
            ctx.request_repaint();
        });
        work
    }

    /// The file has another name until it is complete, so one with its own name
    /// is always whole.
    pub fn write(
        path: &Path,
        progress: &VideoProgress,
        make: impl FnOnce(&Path) -> Result<(), Failure>,
    ) -> Result<(), Failure> {
        let undone = path.with_extension(FileNames::UNDONE);
        let made = make(&undone);
        if made.is_err() || progress.is_left() {
            // There is nothing to erase when it could not even start.
            let _ = std::fs::remove_file(&undone);
            return made;
        }
        std::fs::rename(&undone, path).map_err(|_| Failure::Storage)
    }
}

/// The video that is asked for, the one that is made, and how it went.
#[derive(Debug, Default)]
pub struct VideoDesk {
    pub is_open: bool,
    pub quality: VideoQuality,
    pub work: Option<VideoWork>,
    done: Option<Result<PathBuf, Failure>>,
    is_wanted: bool,
}

impl VideoDesk {
    /// Opens the window, or nothing while another one is made.
    pub const fn open(&mut self) {
        self.is_open = self.work.is_none();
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

    pub fn start(&mut self, work: VideoWork) {
        self.done = None;
        self.work = Some(work);
    }

    pub fn leave(&mut self) {
        if let Some(work) = self.work.take() {
            work.progress.leave();
        }
    }

    /// How something else went that ends in a file.
    pub fn tell(&mut self, done: Result<PathBuf, Failure>) {
        self.done = Some(done);
    }

    /// Looks if it is ready.
    pub fn go_on(&mut self) {
        let Some(work) = &self.work else { return };
        let answer = match work.answer.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(Failure::VideoFailed),
            Ok(answer) => answer,
        };
        self.done = self.work.take().map(|work| answer.map(|()| work.path));
    }

    /// How the last one went.
    #[must_use]
    pub const fn done(&self) -> Option<&Result<PathBuf, Failure>> {
        self.done.as_ref()
    }

    pub fn close(&mut self) {
        self.done = None;
    }
}
