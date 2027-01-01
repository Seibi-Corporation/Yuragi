//! What a person brings from their computer, to be used only there: textures for
//! the blocks, and logos for the cards.

use std::path::Path;
use std::sync::Arc;

use super::super::super::data::repositories::PackRepository;
use super::super::super::data::services::CubePack;
use super::{LibraryNotice, LibraryState};
use crate::core::errors::Failure;

/// The pack that is in use, and the wish to choose one.
pub struct PackShelf<Pack> {
    /// Without one, they are not kept.
    repository: Option<Box<dyn PackRepository<Pack>>>,
    pack: Option<Arc<Pack>>,
    is_wanted: bool,
}

impl<Pack> Default for PackShelf<Pack> {
    fn default() -> Self {
        Self { repository: None, pack: None, is_wanted: false }
    }
}

impl<Pack> PackShelf<Pack> {
    #[must_use]
    pub fn load(repository: Box<dyn PackRepository<Pack>>) -> Self {
        let pack = repository.load().map(Arc::new);
        Self { repository: Some(repository), pack, is_wanted: false }
    }

    #[must_use]
    pub fn pack(&self) -> Option<Arc<Pack>> {
        self.pack.clone()
    }

    pub const fn want(&mut self) {
        self.is_wanted = true;
    }

    /// Says it once, to who opens the window of files.
    pub fn take_wish(&mut self) -> bool {
        std::mem::take(&mut self.is_wanted)
    }

    /// Back to the ones of the app.
    pub fn forget(&mut self) {
        self.pack = None;
        if let Some(repository) = &self.repository {
            repository.forget();
        }
    }

    /// Only reads it.
    pub(super) fn read(&self, path: &Path) -> Result<Pack, Failure> {
        self.repository.as_ref().ok_or(Failure::Storage)?.bring(path)
    }

    /// Uses one that is already made, and writes it.
    pub(super) fn keep(&mut self, pack: Arc<Pack>) -> Result<(), Failure> {
        if let Some(repository) = &self.repository {
            repository.keep(&pack)?;
        }
        self.pack = Some(pack);
        Ok(())
    }

    fn bring(&mut self, path: &Path) -> Result<Arc<Pack>, Failure> {
        let repository = self.repository.as_ref().ok_or(Failure::Storage)?;
        let pack = Arc::new(repository.bring(path)?);
        self.pack = Some(Arc::clone(&pack));
        Ok(pack)
    }
}

impl LibraryState {
    /// Uses the textures of a file for the blocks, from now on.
    pub fn bring_textures(&mut self, path: &Path) {
        let brought = self.textures.bring(path);
        self.notice = Some(match brought.as_deref().map(CubePack::count) {
            Ok(count) => LibraryNotice::Textures(count),
            Err(failure) => LibraryNotice::Failed(*failure),
        });
    }

    /// A packed file that fell on the window: it can be of any of them.
    pub fn bring_pack(&mut self, path: &Path) {
        self.bring_textures(path);
        if self.notice == Some(LibraryNotice::Failed(Failure::NoTextures)) {
            self.bring_logos(path);
        }
    }
}
