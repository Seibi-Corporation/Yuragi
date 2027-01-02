//! Where the app runs: the only place that asks the operating system.

mod app_paths;
mod crash_report;
mod downloader;
mod file_chooser;
mod microphone;
mod speaker;
mod system_language;

pub use app_paths::AppPaths;
pub use crash_report::CrashReport;
pub use downloader::{Downloader, NetDownloader};
pub use file_chooser::{Chosen, FileChooser, FileKind, NativeFileChooser, with_ending};
pub use microphone::{Microphone, NativeMicrophone};
pub use speaker::{NativeSpeaker, SoundFormat, SoundSource, Speaker};
pub use system_language::system_language;
