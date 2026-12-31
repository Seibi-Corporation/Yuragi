//! Where the app runs: the only place that asks the operating system.

mod app_paths;
mod system_language;

pub use app_paths::AppPaths;
pub use system_language::system_language;
