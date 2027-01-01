use std::fs;
use std::path::{Path, PathBuf};

use super::super::services::{CubePack, PackFile, PackReader};
use super::PackRepository;
use crate::core::errors::Failure;

/// Textures in a folder of the computer, that is only for them.
pub struct FileTextureRepository {
    folder: Option<PathBuf>,
}

impl FileTextureRepository {
    /// With no folder they are used, and forgotten when the app closes.
    #[must_use]
    pub const fn new(folder: Option<PathBuf>) -> Self {
        Self { folder }
    }

    fn keep(&self, files: &[PackFile]) -> std::io::Result<()> {
        let Some(folder) = &self.folder else { return Ok(()) };
        fs::create_dir_all(folder)?;
        files.iter().try_for_each(|file| fs::write(folder.join(&file.name), &file.bytes))
    }
}

impl PackRepository<CubePack> for FileTextureRepository {
    fn load(&self) -> Option<CubePack> {
        let entries = fs::read_dir(self.folder.as_deref()?).ok()?;
        let files = entries.flatten().filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            Some(PackFile { name, bytes: fs::read(entry.path()).ok()? })
        });
        CubePack::of(&files.collect::<Vec<_>>())
    }

    fn bring(&self, path: &Path) -> Result<CubePack, Failure> {
        let files = PackReader::read(path)?;
        let pack = CubePack::of(&files).ok_or(Failure::NoTextures)?;
        self.forget();
        self.keep(&files).map_err(|_| Failure::Storage)?;
        Ok(pack)
    }

    fn forget(&self) {
        if let Some(folder) = &self.folder {
            // It is not there when there was no pack.
            let _ = fs::remove_dir_all(folder);
        }
    }
}
