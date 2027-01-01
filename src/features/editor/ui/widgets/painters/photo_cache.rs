use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use egui::{Context, Id, TextureHandle, TextureOptions, TextureWrapMode};

use super::super::super::super::data::models::Picture;
use super::super::super::super::data::services::PictureReader;
use crate::core::theme::YuragiCanvas;

/// The photos that are on the graphics card. Each one is read the first time it
/// is seen, away from the thread that draws, and leaves when it is not seen.
#[derive(Clone, Default)]
pub struct PhotoCache(Arc<Mutex<BTreeMap<(u64, bool), Photo>>>);

struct Photo {
    /// `None` while it is read, or when it cannot be.
    texture: Option<TextureHandle>,
    is_reading: bool,
    seen: f64,
}

impl PhotoCache {
    /// `None` until it is ready. Then the window is painted again.
    pub fn texture(ctx: &Context, picture: &Picture) -> Option<TextureHandle> {
        Self::find(ctx, picture, false)
    }

    /// One that goes on past its edges.
    pub fn repeated(ctx: &Context, picture: &Picture) -> Option<TextureHandle> {
        Self::find(ctx, picture, true)
    }

    fn find(ctx: &Context, picture: &Picture, repeats: bool) -> Option<TextureHandle> {
        let key = (picture.key(), repeats);
        let cache: Self =
            ctx.data_mut(|data| data.get_temp_mut_or_default::<Self>(Id::NULL).clone());
        let now = ctx.input(|input| input.time);
        let mut photos = cache.lock();
        if let Some(photo) = photos.get_mut(&key) {
            photo.seen = now;
            return photo.texture.clone();
        }
        photos.retain(|_, photo| photo.is_reading || now - photo.seen < YuragiCanvas::PICTURE_REST);
        let reading = photos.values().filter(|photo| photo.is_reading).count();
        // The others start when one of these ends, which paints again.
        if reading < YuragiCanvas::PICTURES_AT_ONCE {
            photos.insert(key, Photo { texture: None, is_reading: true, seen: now });
            let (cache, ctx, picture) = (cache.clone(), ctx.clone(), picture.clone());
            std::thread::spawn(move || cache.read(&ctx, &picture, repeats));
        }
        None
    }

    /// Nothing is on its way.
    #[must_use]
    pub fn rests(ctx: &Context) -> bool {
        let cache = ctx.data(|data| data.get_temp::<Self>(Id::NULL)).unwrap_or_default();
        cache.lock().values().all(|photo| !photo.is_reading)
    }

    fn read(&self, ctx: &Context, picture: &Picture, repeats: bool) {
        // Smooth when it is far, without the crumbs of the small details.
        let wrap_mode =
            if repeats { TextureWrapMode::Repeat } else { TextureWrapMode::ClampToEdge };
        let smooth = TextureOptions { wrap_mode, ..TextureOptions::LINEAR }
            .with_mipmap_mode(Some(egui::TextureFilter::Linear));
        let texture = PictureReader::pixels(picture)
            .map(|pixels| ctx.load_texture("yuragi_photo", pixels, smooth));
        if let Some(photo) = self.lock().get_mut(&(picture.key(), repeats)) {
            photo.texture = texture;
            photo.is_reading = false;
        }
        ctx.request_repaint();
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<(u64, bool), Photo>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
