//! The textures that a person has in their computer, for the blocks. They never
//! go with the diagram: they stay in their computer.

mod faces;
mod layers;
mod reading;
mod sheet;

use std::collections::BTreeMap;

use egui::ColorImage;

use super::CubeLook;
use sheet::Sheet;

pub use reading::{PackFile, PackReader};

/// A pack of textures, only with the ones that the app uses.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CubePack {
    faces: BTreeMap<&'static str, ColorImage>,
}

impl CubePack {
    /// The largest side that is kept. A larger one is made smaller.
    const LARGEST: usize = 64;

    /// Nothing when there is not one that can be used.
    #[must_use]
    pub fn of(files: &[PackFile]) -> Option<Self> {
        let faces = files.iter().filter_map(|file| {
            Some((faces::name_of(&file.name)?, reading::picture(&file.bytes, Self::LARGEST)?))
        });
        let faces: BTreeMap<_, _> = faces.collect();
        (!faces.is_empty()).then_some(Self { faces })
    }

    #[must_use]
    pub fn count(&self) -> usize {
        self.faces.len()
    }

    /// A block with these textures. Nothing when one is missing: then the one
    /// of the app is used.
    #[must_use]
    pub fn image(&self, look: CubeLook, is_arm: bool) -> Option<ColorImage> {
        let layers = if is_arm { layers::arm(look) } else { layers::of(look) };
        let faces = layers.iter().map(|layer| self.faces.get(layer.face));
        let faces: Vec<_> = faces.collect::<Option<_>>()?;
        let side = faces.iter().map(|face| face.resolution()[0]).max()?;
        let mut sheet = Sheet::new(side);
        for (layer, face) in layers.iter().zip(faces) {
            sheet.put(layer, face);
        }
        Some(sheet.image(look.way))
    }
}
