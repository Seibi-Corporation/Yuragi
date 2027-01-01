use std::path::Path;

use crate::core::errors::Failure;

/// Where a pack that a person chose is kept: textures for the blocks, or logos.
/// It is theirs: it never goes in a diagram nor in a shared file.
pub trait PackRepository<Pack> {
    /// The one of the last time.
    fn load(&self) -> Option<Pack>;
    /// Reads a pack, and keeps what the app uses of it.
    fn bring(&self, path: &Path) -> Result<Pack, Failure>;
    /// Writes one that changed after it was read.
    fn keep(&self, _pack: &Pack) -> Result<(), Failure> {
        Ok(())
    }
    fn forget(&self);
}
