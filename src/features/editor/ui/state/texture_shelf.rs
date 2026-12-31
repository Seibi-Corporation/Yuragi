//! The textures of the blocks: the ones of the app, or the ones of the person.

use std::path::Path;
use std::sync::Arc;

use super::super::super::data::repositories::TextureRepository;
use super::super::super::data::services::CubePack;
use super::{LibraryNotice, LibraryState};

/// The pack that is in use, and the wish to choose one.
#[derive(Default)]
pub struct TextureShelf {
    /// Without one, they are not kept.
    repository: Option<Box<dyn TextureRepository>>,
    pack: Option<Arc<CubePack>>,
    is_wanted: bool,
}

impl TextureShelf {
    #[must_use]
    pub fn load(repository: Box<dyn TextureRepository>) -> Self {
        let pack = repository.load().map(Arc::new);
        Self { repository: Some(repository), pack, is_wanted: false }
    }

    #[must_use]
    pub fn pack(&self) -> Option<Arc<CubePack>> {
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
}

impl LibraryState {
    /// Uses the textures of a file for the blocks, from now on.
    pub fn bring_textures(&mut self, path: &Path) {
        let Some(repository) = &self.textures.repository else { return };
        self.notice = Some(match repository.bring(path) {
            Ok(pack) => {
                let count = pack.count();
                self.textures.pack = Some(Arc::new(pack));
                LibraryNotice::Textures(count)
            }
            Err(failure) => LibraryNotice::Failed(failure),
        });
    }
}
