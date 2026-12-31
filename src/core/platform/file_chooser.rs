use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use egui::Context;
use rfd::FileDialog;

use crate::core::constants::FileNames;
use crate::core::theme::YuragiBrand;

/// The answer of a person in the window of files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chosen {
    File(PathBuf),
    /// They closed it.
    Nothing,
}

/// The window of the computer to choose a file. It stays open while the app
/// goes on, so the answer comes later, from `answer`.
pub trait FileChooser {
    fn choose_to_open(&mut self, ctx: &Context);
    /// `name` is the one it proposes, without the ending.
    fn choose_to_save(&mut self, ctx: &Context, name: &str);
    /// The answer, once.
    fn answer(&mut self) -> Option<Chosen>;
}

/// The one of the operating system.
#[derive(Default)]
pub struct NativeFileChooser {
    waiting: Option<Receiver<Chosen>>,
}

impl NativeFileChooser {
    fn ask(&mut self, ctx: &Context, ask: impl FnOnce() -> Option<PathBuf> + Send + 'static) {
        if self.waiting.is_some() {
            return;
        }
        let (sender, receiver) = channel();
        self.waiting = Some(receiver);
        let ctx = ctx.clone();
        let answer = move || {
            // It only fails when the app has closed: there is nobody to tell.
            let _ = sender.send(ask().map_or(Chosen::Nothing, Chosen::File));
            ctx.request_repaint();
        };
        // A Mac only opens windows from the main thread.
        if cfg!(target_os = "macos") {
            answer();
        } else {
            std::thread::spawn(answer);
        }
    }
}

impl FileChooser for NativeFileChooser {
    fn choose_to_open(&mut self, ctx: &Context) {
        self.ask(ctx, || dialog().pick_file());
    }

    fn choose_to_save(&mut self, ctx: &Context, name: &str) {
        let name = PathBuf::from(name).with_extension(FileNames::DIAGRAM);
        let name = name.to_string_lossy().into_owned();
        self.ask(ctx, || {
            let chosen = dialog().set_file_name(name).save_file();
            chosen.map(|path| path.with_extension(FileNames::DIAGRAM))
        });
    }

    fn answer(&mut self) -> Option<Chosen> {
        let answer = match self.waiting.as_ref()?.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Chosen::Nothing,
        };
        self.waiting = None;
        Some(answer)
    }
}

fn dialog() -> FileDialog {
    FileDialog::new().add_filter(YuragiBrand::NAME, &[FileNames::DIAGRAM])
}
