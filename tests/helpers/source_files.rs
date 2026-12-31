use std::fs;
use std::path::{Path, PathBuf};

/// A Rust file of the app, with its path from the root of the project.
pub struct SourceFile {
    pub path: String,
    pub text: String,
}

/// Every Rust file under a folder.
pub fn source_files(folder: &str) -> Vec<SourceFile> {
    let mut found = Vec::new();
    collect(Path::new(folder), &mut found);
    found.sort();
    assert!(!found.is_empty(), "{folder} has no Rust files");
    found
        .into_iter()
        .map(|path| SourceFile {
            text: fs::read_to_string(&path).unwrap(),
            path: path.to_string_lossy().replace('\\', "/"),
        })
        .collect()
}

fn collect(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}
