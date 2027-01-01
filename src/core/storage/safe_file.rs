use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use crate::core::errors::Failure;

/// Writes a file that is always whole: the one of before, or the new one.
pub struct SafeFile;

impl SafeFile {
    /// Writes a copy beside it, waits until the disk has it, and swaps them.
    pub fn write(path: &Path, bytes: &[u8]) -> Result<(), Failure> {
        // A link stays a link, and what it goes to is what changes.
        let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        let copy = beside(&path);
        let done = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| {
                let mut file = File::create(&copy)?;
                file.write_all(bytes)?;
                // Without this, the new name can reach the disk before the words.
                file.sync_all()
            })
            .and_then(|()| fs::rename(&copy, &path));
        if done.is_err() {
            // Half a copy is of no use, and it would take the room that is left.
            let _ = fs::remove_file(&copy);
        }
        done.map_err(|_| Failure::Storage)
    }
}

/// With its whole name inside, so it is never another file of the person.
fn beside(path: &Path) -> PathBuf {
    let mut name = OsString::from(".");
    name.push(path.file_name().unwrap_or_default());
    name.push(".yuragi_copy");
    path.with_file_name(name)
}
