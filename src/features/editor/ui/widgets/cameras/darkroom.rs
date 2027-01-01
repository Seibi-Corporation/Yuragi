use std::sync::Arc;
use std::time::Duration;

use egui::{Context, FullOutput, Id, Pos2, RawInput, Rect, Ui, Vec2, ViewportId};

use super::super::super::super::data::models::{Diagram, Picture, Skin};
use super::super::super::super::data::services::{CubePack, LogoPack};
use super::super::painters::cube_painter::CubePainter;
use super::super::painters::photo_cache::PhotoCache;
use super::super::painters::tech_painter::TechPainter;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiMotion, YuragiTheme, YuragiTypography};

/// How the drawings look in the window of who exports them.
#[derive(Clone)]
pub struct ExportLooks {
    pub theme: YuragiTheme,
    pub texts: &'static YuragiTexts,
    /// The textures of the blocks, when they are not the ones of the app.
    pub pack: Option<Arc<CubePack>>,
    /// The logos of the cards.
    pub logos: Option<Arc<LogoPack>>,
}

impl ExportLooks {
    #[must_use]
    pub fn of(ctx: &Context, texts: &'static YuragiTexts) -> Self {
        Self {
            theme: YuragiTheme::current(ctx),
            texts,
            pack: CubePainter::pack(ctx),
            logos: TechPainter::pack(ctx),
        }
    }
}

/// A place to paint without a window.
pub struct Darkroom {
    pub ctx: Context,
    photos: Vec<(Picture, bool)>,
}

impl Darkroom {
    #[must_use]
    pub fn new<'a>(looks: &ExportLooks, drawings: impl IntoIterator<Item = &'a Diagram>) -> Self {
        let ctx = Context::default();
        YuragiTypography::install(&ctx);
        looks.theme.apply(&ctx);
        looks.texts.use_in(&ctx);
        CubePainter::use_pack(&ctx, looks.pack.clone());
        TechPainter::use_pack(&ctx, looks.logos.clone());
        ctx.data_mut(|data| data.insert_temp(Self::sign(), true));
        let shapes = drawings.into_iter().flat_map(Diagram::shapes);
        let photos = shapes.filter_map(|shape| {
            let repeats = shape.texture.is_some_and(|texture| texture.skin == Skin::Photo);
            Some((shape.picture.clone()?, repeats))
        });
        Self { ctx, photos: photos.collect() }
    }

    /// What is painted now goes out of the app: nobody can press its buttons.
    #[must_use]
    pub fn is_here(ctx: &Context) -> bool {
        ctx.data(|data| data.get_temp(Self::sign())).unwrap_or_default()
    }

    /// Shows in the window what will go out of it.
    pub fn show<R>(ctx: &Context, paint: impl FnOnce() -> R) -> R {
        ctx.data_mut(|data| data.insert_temp(Self::sign(), true));
        let shown = paint();
        ctx.data_mut(|data| data.insert_temp(Self::sign(), false));
        shown
    }

    fn sign() -> Id {
        Id::unique("yuragi_darkroom")
    }

    /// Paints once. `scale` is how many pixels each point has.
    pub fn run(
        &self,
        size: Vec2,
        scale: f32,
        [time, step]: [f64; 2],
        paint: impl FnMut(&mut Ui),
    ) -> FullOutput {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(time),
            predicted_dt: step as f32,
            ..RawInput::default()
        };
        if let Some(view) = input.viewports.get_mut(&ViewportId::ROOT) {
            view.native_pixels_per_point = Some(scale);
        }
        // A photo that is not seen for a while is not forgotten.
        for photo in &self.photos {
            self.look_at(photo);
        }
        self.ctx.run_ui(input, paint)
    }

    /// The letters and the photos have to be here before the first picture.
    /// Says if they are; if not, it waited a little for them.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        let is_ready = self.photos.iter().all(|one| self.look_at(one));
        if is_ready || PhotoCache::rests(&self.ctx) {
            return true;
        }
        std::thread::sleep(Duration::from_secs_f32(YuragiMotion::DARKROOM));
        false
    }

    fn look_at(&self, (picture, repeats): &(Picture, bool)) -> bool {
        let found = if *repeats {
            PhotoCache::repeated(&self.ctx, picture)
        } else {
            PhotoCache::texture(&self.ctx, picture)
        };
        found.is_some()
    }
}
