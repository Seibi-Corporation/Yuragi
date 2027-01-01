use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::core::constants::FileNames;
use crate::core::errors::Failure;
use crate::core::storage::SafeFile;

/// How a file was each time that it was saved, in a folder of the app.
pub struct FileVersions {
    folder: PathBuf,
}

/// As many as are kept of each file. The last ones are always there, and of
/// the rest the ones that are nearest to another one leave first.
const MOST: usize = 60;
const LAST: usize = 20;

impl FileVersions {
    #[must_use]
    pub const fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// When each one was saved, the last one first.
    #[must_use]
    pub fn of(&self, path: &Path) -> Vec<SystemTime> {
        let files = fs::read_dir(self.place(path)).into_iter().flatten().flatten();
        let mut times: Vec<_> = files.filter_map(|file| time_of(&file.path())).collect();
        times.sort_unstable_by(|one, other| other.cmp(one));
        times.into_iter().map(|time| UNIX_EPOCH + Duration::from_millis(time)).collect()
    }

    /// The file of one of them.
    #[must_use]
    pub fn file(&self, path: &Path, when: SystemTime) -> PathBuf {
        let name = [millis(when).to_string().as_str(), FileNames::DIAGRAM].join(".");
        self.place(path).join(name)
    }

    /// Keeps what the file has now, when it is not what the last one had. The
    /// disk says no sometimes, and then only the version is lost.
    pub fn keep(&self, path: &Path, when: SystemTime) -> Result<(), Failure> {
        let bytes = fs::read(path).map_err(|_| Failure::Storage)?;
        let times = self.of(path);
        let last = times.first().and_then(|last| fs::read(self.file(path, *last)).ok());
        if last.as_ref() == Some(&bytes) {
            return Ok(());
        }
        SafeFile::write(&self.file(path, when), &bytes)?;
        for old in extra(&self.of(path)) {
            let _ = fs::remove_file(self.file(path, old));
        }
        Ok(())
    }

    /// Each file has its own folder, by its whole path.
    fn place(&self, path: &Path) -> PathBuf {
        let whole = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        // It is the same in every computer and every version of the app.
        let sign = whole.to_string_lossy().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |sign, byte| {
            (sign ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
        self.folder.join(sign.to_string())
    }
}

fn millis(when: SystemTime) -> u64 {
    let since = when.duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    u64::try_from(since).unwrap_or(u64::MAX)
}

fn time_of(file: &Path) -> Option<u64> {
    let is_one = file.extension().is_some_and(|ending| ending == FileNames::DIAGRAM);
    file.file_stem().filter(|_| is_one)?.to_str()?.parse().ok()
}

/// The ones that leave, so that what is left tells the most.
fn extra(times: &[SystemTime]) -> Vec<SystemTime> {
    let (mut kept, mut gone) = (times.to_vec(), Vec::new());
    while kept.len() > MOST {
        let gap = |index: &usize| kept[index - 1].duration_since(kept[index + 1]).ok();
        // The first one of all stays too.
        let Some(nearest) = (LAST..kept.len() - 1).min_by_key(gap) else { break };
        gone.push(kept.remove(nearest));
    }
    gone
}
