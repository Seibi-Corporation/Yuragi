use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};

use egui::Key;
use egui::Modifiers;
use yuragi::core::errors::Failure;
use yuragi::features::editor::{VideoProgress, VideoWork};

use super::{AppHarness, Scene};

/// Who makes the video, seen from the test.
pub struct FakeVideo {
    pub progress: Arc<VideoProgress>,
    pub answer: Sender<Result<(), Failure>>,
}

pub fn start_video(harness: &mut AppHarness, done: u32) -> FakeVideo {
    let (sender, answer) = channel();
    let progress = Arc::new(VideoProgress::default());
    progress.tell(done, 100);
    let work = VideoWork {
        path: "Movie.mp4".into(),
        progress: Arc::clone(&progress),
        started: 0.0,
        answer,
    };
    harness.state_mut().editor_mut().video.start(work);
    FakeVideo { progress, answer: sender }
}

impl Scene {
    /// The window that asks how the video is wanted.
    pub fn open_video(self) -> AppHarness {
        let mut harness = self.open_film();
        harness.key_press_modifiers(Modifiers::COMMAND, Key::E);
        harness.run();
        harness
    }

    /// A video that is being made.
    pub fn open_video_strip(self) -> AppHarness {
        let mut harness = self.open_film();
        let video = start_video(&mut harness, 42);
        harness.run_steps(40);
        // Nobody answers, and it goes on the whole time.
        std::mem::forget(video);
        harness
    }
}
