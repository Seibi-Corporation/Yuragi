use std::path::Path;

use super::super::services::CubePack;
use crate::core::errors::Failure;

/// Where the textures that a person chose for the blocks are kept. They are
/// theirs: they never go in a diagram nor in a shared file.
pub trait TextureRepository {
    /// The ones of the last time.
    fn load(&self) -> Option<CubePack>;
    /// Reads a pack, and keeps what the app uses of it.
    fn bring(&self, path: &Path) -> Result<CubePack, Failure>;
    fn forget(&self);
}
