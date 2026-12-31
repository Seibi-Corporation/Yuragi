//! Where the app runs: the only place that asks the operating system.

mod app_paths;
mod file_chooser;
mod system_language;

pub use app_paths::AppPaths;
pub use file_chooser::{Chosen, FileChooser, FileKind, NativeFileChooser};
pub use system_language::system_language;
