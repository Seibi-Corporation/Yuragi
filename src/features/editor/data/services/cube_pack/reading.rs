use std::fs::File;
use std::io::Read;
use std::path::Path;

use egui::ColorImage;
use image::imageops::{FilterType, crop_imm, resize};
use image::{ImageFormat, ImageReader, Limits};
use zip::ZipArchive;

use super::faces::name_of;
use crate::core::errors::Failure;

/// A texture as it was in its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Looks for the textures in a packed file: a pack of textures, or a game that
/// has them inside.
pub struct PackReader;

impl PackReader {
    /// No texture of a block is larger than this. More is not one.
    const LARGEST: u64 = 8 * 1024 * 1024;

    pub fn read(path: &Path) -> Result<Vec<PackFile>, Failure> {
        let file = File::open(path).map_err(|_| Failure::Storage)?;
        let mut all = ZipArchive::new(file).map_err(|_| Failure::NoTextures)?;
        let mut files: Vec<PackFile> = Vec::new();
        for index in 0..all.len() {
            let Ok(entry) = all.by_index(index) else { continue };
            let Some(face) = entry.name().ok().and_then(|name| name_of(&name)) else { continue };
            let name = format!("{face}.png");
            if files.iter().any(|file| file.name == name) {
                continue;
            }
            let mut bytes = Vec::new();
            if entry.take(Self::LARGEST).read_to_end(&mut bytes).is_ok() {
                files.push(PackFile { name, bytes });
            }
        }
        if files.is_empty() { Err(Failure::NoTextures) } else { Ok(files) }
    }
}

/// A texture that moves has its pictures one under the other: the first is
/// used.
pub fn picture(bytes: &[u8], largest: usize) -> Option<ColorImage> {
    const MOST: u32 = 8192;
    let mut reader = ImageReader::with_format(std::io::Cursor::new(bytes), ImageFormat::Png);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MOST);
    limits.max_image_height = Some(MOST);
    reader.limits(limits);
    let picture = reader.decode().ok()?.into_rgba8();
    let side = picture.width().min(picture.height());
    let mut picture = crop_imm(&picture, 0, 0, side, side).to_image();
    if side as usize > largest {
        picture = resize(&picture, largest as u32, largest as u32, FilterType::Triangle);
    }
    let size = [picture.width() as usize, picture.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, picture.as_raw()))
}
