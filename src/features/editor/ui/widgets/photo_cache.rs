use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use egui::{Context, Id, TextureHandle, TextureOptions};

use super::super::super::data::models::Picture;
use super::super::super::data::services::PictureReader;
use crate::core::theme::YuragiCanvas;

/// The photos that are on the graphics card. Each one is read the first time it
/// is seen, away from the thread that draws, and leaves when it is not seen.
#[derive(Clone, Default)]
pub struct PhotoCache(Arc<Mutex<BTreeMap<u64, Photo>>>);

struct Photo {
    /// `None` while it is read, or when it cannot be.
    texture: Option<TextureHandle>,
    is_reading: bool,
    seen: f64,
}

impl PhotoCache {
    /// `None` until it is ready. Then the window is painted again.
    pub fn texture(ctx: &Context, picture: &Picture) -> Option<TextureHandle> {
        let cache: Self =
            ctx.data_mut(|data| data.get_temp_mut_or_default::<Self>(Id::NULL).clone());
        let now = ctx.input(|input| input.time);
        let mut photos = cache.lock();
        if let Some(photo) = photos.get_mut(&picture.key()) {
            photo.seen = now;
            return photo.texture.clone();
        }
        photos.retain(|_, photo| photo.is_reading || now - photo.seen < YuragiCanvas::PICTURE_REST);
        let reading = photos.values().filter(|photo| photo.is_reading).count();
        // The others start when one of these ends, which paints again.
        if reading < YuragiCanvas::PICTURES_AT_ONCE {
            photos.insert(picture.key(), Photo { texture: None, is_reading: true, seen: now });
            let (cache, ctx, picture) = (cache.clone(), ctx.clone(), picture.clone());
            std::thread::spawn(move || cache.read(&ctx, &picture));
        }
        None
    }

    /// Nothing is on its way.
    #[must_use]
    pub fn rests(ctx: &Context) -> bool {
        let cache = ctx.data(|data| data.get_temp::<Self>(Id::NULL)).unwrap_or_default();
        cache.lock().values().all(|photo| !photo.is_reading)
    }

    fn read(&self, ctx: &Context, picture: &Picture) {
        // Smooth when it is far, without the crumbs of the small details.
        let smooth = TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
        let texture = PictureReader::pixels(picture)
            .map(|pixels| ctx.load_texture("yuragi_photo", pixels, smooth));
        if let Some(photo) = self.lock().get_mut(&picture.key()) {
            photo.texture = texture;
            photo.is_reading = false;
        }
        ctx.request_repaint();
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<u64, Photo>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
