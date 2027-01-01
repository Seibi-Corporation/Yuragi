use std::collections::VecDeque;

use egui::{
    Color32, ColorImage, Context, Id, Pos2, TextureHandle, TextureId, TextureOptions, Vec2, pos2,
    vec2,
};

use super::super::super::super::data::models::Fade;
use super::drawing_painter::solid;
use crate::core::theme::YuragiCanvas;

/// A color that goes to another one from a point to all the sides, as a picture
/// that goes inside of any figure.
pub struct RoundFade {
    texture: TextureHandle,
    middle: Vec2,
    /// How wide the picture is, where the frame of the figure is 1.
    width: f32,
}

type Colors = [[u8; 4]; 2];
/// The last ones. While a figure turns into another there is one for each
/// moment, and the old ones go away.
type Kept = VecDeque<(Colors, TextureHandle)>;

impl RoundFade {
    /// Nothing when it goes from side to side.
    pub fn of(ctx: &Context, from: [u8; 4], fade: Fade) -> Option<Self> {
        let middle = fade.round?;
        let texture = texture(ctx, [from, fade.to]);
        Some(Self { texture, middle: middle.into(), width: 2.0 * Fade::reach(middle) })
    }

    pub fn id(&self) -> TextureId {
        self.texture.id()
    }

    /// The colors are in the picture already.
    pub const fn color(&self) -> Color32 {
        YuragiCanvas::PICTURE_TINT
    }

    /// The point of the picture for a place of the frame, that goes from 0 to 1.
    pub fn at(&self, place: Pos2) -> Pos2 {
        pos2(0.5, 0.5) + (place.to_vec2() - self.middle) / self.width
    }
}

fn texture(ctx: &Context, colors: Colors) -> TextureHandle {
    let id = Id::unique("yuragi_round_fades");
    let kept = ctx.data(|data| {
        let all = data.get_temp::<Kept>(id)?;
        all.iter().find(|(one, _)| *one == colors).map(|(_, texture)| texture.clone())
    });
    kept.unwrap_or_else(|| {
        let new = ctx.load_texture("yuragi_round_fade", picture(colors), TextureOptions::LINEAR);
        ctx.data_mut(|data| {
            let all = data.get_temp_mut_or_default::<Kept>(id);
            all.push_back((colors, new.clone()));
            if all.len() > YuragiCanvas::ROUND_FADES {
                all.pop_front();
            }
        });
        new
    })
}

fn picture([from, to]: Colors) -> ColorImage {
    let side = YuragiCanvas::ROUND_FADE;
    let middle = Vec2::splat(side as f32 / 2.0);
    let pixels = (0..side * side).map(|index| {
        let at = vec2((index % side) as f32, (index / side) as f32) + Vec2::splat(0.5);
        let part = ((at - middle).length() / middle.x).min(1.0);
        let mix = |one: usize| egui::lerp(f32::from(from[one])..=f32::from(to[one]), part);
        solid([0, 1, 2, 3].map(|one| mix(one).round() as u8))
    });
    ColorImage::new([side, side], pixels.collect())
}
