use std::path::{Path, PathBuf};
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

/// What kind of file the person looks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Diagram,
    /// Widgets to share.
    Library,
    Picture,
    Sound,
    /// Only to save.
    Video,
    /// What a drawing is exported to.
    Png,
    Svg,
    Pdf,
    Gif,
    Web,
    /// A pack of textures for the blocks.
    Textures,
    /// A pack of logos, in SVG.
    Logos,
    /// A workbook, or a table with commas.
    Table,
}

impl FileKind {
    /// Their endings, without the dot. A new file gets the first one.
    #[must_use]
    pub const fn endings(self) -> &'static [&'static str] {
        match self {
            Self::Diagram => &FileNames::OTHERS,
            Self::Library => &[FileNames::LIBRARY],
            Self::Picture => &FileNames::PICTURES,
            Self::Sound => &FileNames::SOUNDS,
            Self::Video => &[FileNames::VIDEO],
            Self::Png => &[FileNames::PNG],
            Self::Svg => &[FileNames::SVG],
            Self::Pdf => &[FileNames::PDF],
            Self::Gif => &[FileNames::GIF],
            Self::Web => &[FileNames::WEB],
            Self::Textures => &FileNames::TEXTURES,
            Self::Logos => &[FileNames::LOGOS],
            Self::Table => &FileNames::TABLES,
        }
    }

    /// The one of a file, by its ending.
    #[must_use]
    pub fn of(path: &Path) -> Option<Self> {
        let ending = path.extension()?.to_str()?.to_lowercase();
        // A picture with its diagram inside, as "plan.drawio.png".
        let inside = path.file_stem().and_then(|stem| Path::new(stem).extension());
        if inside.is_some_and(|one| FileNames::OTHERS.iter().any(|other| one == *other)) {
            return Some(Self::Diagram);
        }
        let kinds = [Self::Diagram, Self::Library, Self::Picture, Self::Sound, Self::Textures];
        kinds.into_iter().find(|kind| kind.endings().contains(&ending.as_str()))
    }

    fn dialog(self) -> FileDialog {
        FileDialog::new().add_filter(YuragiBrand::NAME, self.endings())
    }
}

/// The window of the computer to choose a file. It stays open while the app
/// goes on, so the answer comes later, from `answer`.
pub trait FileChooser {
    fn choose_to_open(&mut self, ctx: &Context, kind: FileKind);
    /// `name` is the one it proposes, without the ending.
    fn choose_to_save(&mut self, ctx: &Context, kind: FileKind, name: &str);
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

/// The path with this ending, once. What goes after a point can be part of the
/// name, as in "plan 1.2": changing it would write over "plan 1".
#[must_use]
pub fn with_ending(path: PathBuf, ending: &str) -> PathBuf {
    let has_it = path.extension().is_some_and(|one| one.eq_ignore_ascii_case(ending));
    if has_it || ending.is_empty() {
        return path;
    }
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".");
    name.push(ending);
    path.with_file_name(name)
}

impl FileChooser for NativeFileChooser {
    fn choose_to_open(&mut self, ctx: &Context, kind: FileKind) {
        self.ask(ctx, move || kind.dialog().pick_file());
    }

    fn choose_to_save(&mut self, ctx: &Context, kind: FileKind, name: &str) {
        let ending = kind.endings().first().copied().unwrap_or_default();
        let name = with_ending(name.into(), ending).to_string_lossy().into_owned();
        self.ask(ctx, move || {
            let dialog = FileDialog::new().add_filter(YuragiBrand::NAME, &[ending]);
            let chosen = dialog.set_file_name(name).save_file();
            chosen.map(|path| with_ending(path, ending))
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
