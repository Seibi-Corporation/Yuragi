use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::Arc;

use egui::ColorImage;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbaImage};

use super::super::models::{Diagram, Picture};
use super::SvgReader;
use crate::core::errors::Failure;
use crate::core::theme::YuragiCanvas;

/// Where a photo comes from.
#[derive(Debug, Clone)]
pub enum PictureSource {
    File(PathBuf),
    /// What another program copied.
    Pixels(Arc<ColorImage>),
    /// The code of a drawing.
    Svg(String),
}

/// What came out of it.
#[derive(Debug, Clone, PartialEq)]
pub enum Brought {
    Picture(Picture),
    /// A drawing in parts.
    Parts(Diagram),
}

impl PictureSource {
    /// It can take a while with a large photo: not for the thread that draws.
    pub fn read(&self) -> Result<Brought, Failure> {
        match self {
            Self::File(path) => {
                let bytes = fs::read(path).map_err(|_| Failure::NotPicture)?;
                match std::str::from_utf8(&bytes) {
                    Ok(text) if SvgReader::is_svg(text) => {
                        SvgReader::read(text).map(Brought::Parts)
                    }
                    _ => PictureReader::read(bytes).map(Brought::Picture),
                }
            }
            Self::Pixels(pixels) => PictureReader::from_pixels(pixels).map(Brought::Picture),
            Self::Svg(text) => SvgReader::read(text).map(Brought::Parts),
        }
    }
}

/// Turns the bytes of a photo into something the app can keep and draw.
pub struct PictureReader;

impl PictureReader {
    /// A photo of a file. A huge one is made smaller, and one that a phone took
    /// on its side is put straight.
    pub fn read(bytes: Vec<u8>) -> Result<Picture, Failure> {
        let (image, format, orientation) = decode(&bytes).ok_or(Failure::NotPicture)?;
        let is_kept = matches!(format, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP);
        let fits = image.width().max(image.height()) <= YuragiCanvas::PICTURE_PIXELS;
        if is_kept && fits && orientation == Orientation::NoTransforms {
            return Ok(Picture::new(bytes, [image.width(), image.height()]));
        }
        let mut image = image;
        image.apply_orientation(orientation);
        encode(&shrink(image), format == ImageFormat::Jpeg)
    }

    fn from_pixels(pixels: &ColorImage) -> Result<Picture, Failure> {
        let [width, height] = pixels.resolution().map(u32::try_from);
        let (Ok(width), Ok(height)) = (width, height) else { return Err(Failure::NotPicture) };
        let bytes = pixels.pixels().iter().flat_map(|pixel| pixel.to_srgba_unmultiplied());
        let image = RgbaImage::from_raw(width, height, bytes.collect());
        let image = image.filter(|_| width > 0 && height > 0).ok_or(Failure::NotPicture)?;
        encode(&shrink(image.into()), false)
    }

    /// The one of a diagram that opens. It only looks at its size: the rest is
    /// read when it is seen.
    #[must_use]
    pub fn stored(bytes: Vec<u8>) -> Option<Picture> {
        let reader = ImageReader::new(Cursor::new(&bytes)).with_guessed_format().ok()?;
        let (width, height) = reader.into_dimensions().ok()?;
        let most = YuragiCanvas::PICTURE_PIXELS;
        let is_right = (1..=most).contains(&width) && (1..=most).contains(&height);
        is_right.then(|| Picture::new(bytes, [width, height]))
    }

    /// Its pixels, to draw it.
    #[must_use]
    pub fn pixels(picture: &Picture) -> Option<ColorImage> {
        let image = decode(picture.bytes())?.0.into_rgba8();
        let size = [usize::try_from(image.width()).ok()?, usize::try_from(image.height()).ok()?];
        Some(ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
    }
}

/// The reader refuses by itself a file that would fill the memory.
fn decode(bytes: &[u8]) -> Option<(DynamicImage, ImageFormat, Orientation)> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let format = reader.format()?;
    let mut decoder = reader.into_decoder().ok()?;
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    Some((DynamicImage::from_decoder(decoder).ok()?, format, orientation))
}

fn shrink(image: DynamicImage) -> DynamicImage {
    let most = YuragiCanvas::PICTURE_PIXELS;
    if image.width().max(image.height()) <= most {
        return image;
    }
    image.resize(most, most, FilterType::Triangle)
}

/// A photo takes much less as a jpeg, and a drawing looks better as a png.
fn encode(image: &DynamicImage, is_photo: bool) -> Result<Picture, Failure> {
    let mut bytes = Cursor::new(Vec::new());
    let written = if is_photo {
        let encoder = JpegEncoder::new_with_quality(&mut bytes, YuragiCanvas::PICTURE_QUALITY);
        image.to_rgb8().write_with_encoder(encoder)
    } else {
        image.write_to(&mut bytes, ImageFormat::Png)
    };
    written.map_err(|_| Failure::NotPicture)?;
    Ok(Picture::new(bytes.into_inner(), [image.width(), image.height()]))
}
