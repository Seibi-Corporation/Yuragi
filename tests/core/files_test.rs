//! How the files of the app are written.

use std::fs;
use std::path::PathBuf;

use yuragi::core::platform::with_ending;
use yuragi::core::storage::SafeFile;

fn named(name: &str) -> String {
    with_ending(PathBuf::from(name), "yuragi").display().to_string()
}

#[test]
fn a_name_keeps_all_its_words() {
    assert_eq!(named("plan"), "plan.yuragi");
    assert_eq!(named("plan 1.2"), "plan 1.2.yuragi", "and not over \"plan 1\"");
    assert_eq!(named("plan.yuragi"), "plan.yuragi");
    assert_eq!(named("plan.YURAGI"), "plan.YURAGI");
}

#[test]
fn a_file_is_always_whole_and_alone() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("new folder").join("plan.yuragi");
    SafeFile::write(&path, b"one").unwrap();
    SafeFile::write(&path, b"two").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"two");
    // A folder with its name cannot be written over, and nothing is left.
    let taken = folder.path().join("taken");
    fs::create_dir_all(taken.join("inside")).unwrap();
    assert!(SafeFile::write(&taken, b"three").is_err());
    let left: Vec<_> = fs::read_dir(folder.path()).unwrap().flatten().collect();
    assert_eq!(left.len(), 2, "{left:?}");
}

#[cfg(unix)]
#[test]
fn a_link_stays_a_link() {
    let folder = tempfile::tempdir().unwrap();
    let (real, link) = (folder.path().join("real"), folder.path().join("link"));
    fs::write(&real, "one").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    SafeFile::write(&link, b"two").unwrap();
    assert_eq!(fs::read(&real).unwrap(), b"two");
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
}
