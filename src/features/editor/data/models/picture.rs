use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

/// A photo inside a diagram, as it came: a png, a jpeg or a webp. Its copies
/// share the same bytes.
#[derive(Clone)]
pub struct Picture(Arc<Content>);

struct Content {
    key: u64,
    size: [u32; 2],
    bytes: Vec<u8>,
}

impl Picture {
    /// `size` is in pixels.
    #[must_use]
    pub fn new(bytes: Vec<u8>, size: [u32; 2]) -> Self {
        let mut hasher = DefaultHasher::new();
        bytes.hash(&mut hasher);
        Self(Arc::new(Content { key: hasher.finish(), size, bytes }))
    }

    /// Tells it from the others while the app is open. It never goes to a file.
    #[must_use]
    pub fn key(&self) -> u64 {
        self.0.key
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.0.bytes
    }

    /// How many times wider than tall it is.
    #[must_use]
    pub fn proportion(&self) -> f32 {
        let [width, height] = self.0.size.map(small);
        width / height.max(1.0)
    }

    #[must_use]
    pub fn size(&self) -> [u32; 2] {
        self.0.size
    }
}

impl PartialEq for Picture {
    fn eq(&self, other: &Self) -> bool {
        // Most of the time they are the same one, and that is quick to know.
        Arc::ptr_eq(&self.0, &other.0)
            || (self.0.key == other.0.key && self.0.bytes == other.0.bytes)
    }
}

impl fmt::Debug for Picture {
    /// Without its bytes, which nobody can read.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple(stringify!(Picture)).field(&self.0.size).finish()
    }
}

#[expect(clippy::cast_precision_loss, reason = "no picture has that many pixels")]
const fn small(pixels: u32) -> f32 {
    pixels as f32
}
