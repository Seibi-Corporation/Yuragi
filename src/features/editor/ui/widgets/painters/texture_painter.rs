use std::collections::BTreeMap;

use egui::{
    Color32, Context, Id, Mesh, Painter, Pos2, Rect, TextureHandle, TextureId, TextureOptions,
    TextureWrapMode,
};

use super::super::super::super::data::models::{Shape, ShapeKind, Skin, Texture};
use super::super::super::super::data::services::{Outline, SkinMaker};
use super::cube_painter::CubePainter;
use super::photo_cache::PhotoCache;
use super::photo_painter::fan;
use crate::core::theme::{YuragiCanvas, YuragiTheme};

/// Covers a figure with its texture, over its color and under its line.
pub struct TexturePainter;

/// The texture of a figure, ready for any mesh.
pub struct Cover {
    pub id: TextureId,
    pub color: Color32,
    corner: Pos2,
    /// The size of a piece of it, in the screen.
    tile: egui::Vec2,
}

impl Cover {
    /// Nothing when it has none, or when its photo is not here yet.
    pub fn of(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) -> Option<Self> {
        if shape.cube.is_some() {
            let id = CubePainter::texture(painter.ctx(), shape)?.id();
            let color = YuragiCanvas::PICTURE_TINT;
            return Some(Self { id, color, corner: frame.min, tile: frame.size() });
        }
        let Texture { skin, size } = shape.texture?;
        let size = size / Texture::USUAL * zoom;
        let ctx = painter.ctx();
        let (id, tile) = if skin == Skin::Photo {
            let picture = shape.picture.as_ref()?;
            let wide = picture.proportion();
            let tile = egui::vec2(wide.min(1.0), 1.0 / wide.max(1.0)) * YuragiCanvas::TEXTURE_PHOTO;
            (PhotoCache::repeated(ctx, picture)?.id(), tile)
        } else {
            let side = SkinMaker::SIDE as f32 * YuragiCanvas::TEXTURE_POINT;
            (skin_texture(ctx, skin).id(), egui::Vec2::splat(side))
        };
        let color = if skin.is_tinted() {
            let colors = shape.swatch.colors(YuragiTheme::current(ctx));
            colors.fill.lerp_to_gamma(colors.outline, YuragiCanvas::TEXTURE_TINT)
        } else {
            YuragiCanvas::PICTURE_TINT
        };
        Some(Self { id, color, corner: frame.min, tile: tile * size })
    }

    /// The point of the texture for a place of the figure at rest.
    pub fn at(&self, place: Pos2) -> Pos2 {
        ((place - self.corner) / self.tile).to_pos2()
    }
}

impl TexturePainter {
    /// Where a figure rests.
    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) {
        if Self::covers(shape) && shape.drawing.is_none() {
            let outline = Outline::of(shape.kind, frame, zoom);
            Self::paint_in(painter, shape, frame, zoom, &outline, &outline);
        }
    }

    /// Only what is all fill has a texture.
    pub fn covers(shape: &Shape) -> bool {
        if shape.cube.is_some() {
            return true;
        }
        let is_photo = shape.kind == ShapeKind::Picture;
        let is_repeated = shape.texture.is_some_and(|texture| texture.skin == Skin::Photo);
        shape.texture.is_some()
            && (Outline::is_whole(shape.kind) || shape.kind == ShapeKind::Drawing)
            && (!is_photo || is_repeated)
    }

    /// `rest` is the outline in `frame`, and `now` the same one out of shape.
    pub fn paint_in(
        painter: &Painter,
        shape: &Shape,
        frame: Rect,
        zoom: f32,
        rest: &Outline,
        now: &Outline,
    ) {
        if !Self::covers(shape) {
            return;
        }
        let Some(cover) = Cover::of(painter, shape, frame, zoom) else { return };
        painter.add(fan(now.points(), Mesh::with_texture(cover.id), |index| {
            let place = index.and_then(|index| rest.points().get(index).copied());
            (cover.at(place.unwrap_or_else(|| frame.center())), cover.color)
        }));
    }
}

/// Each one is drawn once.
fn skin_texture(ctx: &Context, skin: Skin) -> TextureHandle {
    let id = Id::unique("yuragi_skins");
    let kept = ctx.data(|data| {
        data.get_temp::<BTreeMap<Skin, TextureHandle>>(id).and_then(|all| all.get(&skin).cloned())
    });
    kept.unwrap_or_else(|| {
        let options =
            TextureOptions { wrap_mode: TextureWrapMode::Repeat, ..TextureOptions::NEAREST };
        let new = ctx.load_texture("yuragi_skin", SkinMaker::pixels(skin), options);
        ctx.data_mut(|data| {
            let all = data.get_temp_mut_or_default::<BTreeMap<Skin, TextureHandle>>(id);
            all.insert(skin, new.clone());
        });
        new
    })
}
