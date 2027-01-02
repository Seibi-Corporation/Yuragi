use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::panic;
use std::path::{Path, PathBuf};

use rfd::{MessageDialog, MessageLevel};

/// What the app says when it cannot go on. Without it, on Windows it would
/// close and nobody would know why.
pub struct CrashReport;

impl CrashReport {
    /// Old reports leave when there are this many bytes.
    const MOST: u64 = 64 * 1024;

    /// From now on, each error is also written in a file, with its place in the
    /// code. The file stays in the computer: only the person can send it.
    pub fn watch(file: Option<PathBuf>, name: &'static str) {
        let Some(file) = file else { return };
        let before = panic::take_hook();
        panic::set_hook(Box::new(move |error| {
            // There is nobody to tell if this fails too.
            let _ = write(&file, name, &error.to_string());
            before(error);
        }));
    }

    /// A message of the system: the window of the app is not there.
    pub fn tell(title: &str, words: &str) {
        let dialog = MessageDialog::new().set_level(MessageLevel::Error);
        dialog.set_title(title).set_description(words).show();
    }
}

fn write(file: &Path, name: &str, words: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let is_long = fs::metadata(file).is_ok_and(|about| about.len() > CrashReport::MOST);
    let mut options = OpenOptions::new();
    options.create(true).write(true).append(!is_long).truncate(is_long);
    let mut file = options.open(file)?;
    writeln!(file, "{name}")?;
    writeln!(file, "{words}\n")
}
