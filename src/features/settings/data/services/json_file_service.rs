use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::core::errors::Failure;

/// Reads and writes one JSON file.
pub struct JsonFileService;

impl JsonFileService {
    /// `None` when the file does not exist yet.
    pub fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, Failure> {
        match fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).map(Some).map_err(|_| Failure::Storage),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(Failure::Storage),
        }
    }

    /// Writes a copy first and then swaps it, so a power cut never leaves half
    /// a file.
    pub fn write<T: Serialize>(path: &Path, value: &T) -> Result<(), Failure> {
        let text = serde_json::to_string_pretty(value).map_err(|_| Failure::Storage)?;
        let folder = path.parent().ok_or(Failure::Storage)?;
        let copy = path.with_extension("tmp");
        fs::create_dir_all(folder)
            .and_then(|()| fs::write(&copy, text))
            .and_then(|()| fs::rename(&copy, path))
            .map_err(|_| Failure::Storage)
    }
}
