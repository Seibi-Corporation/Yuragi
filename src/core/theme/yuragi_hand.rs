//! What is drawn as if it was done by hand: its lines tremble, and its letters
//! are written.

use egui::{Context, FontFamily, FontId, Id};

use super::{YuragiTypography, YuragiWeight};

/// How a line of this style goes. Its sizes are at 100 %.
pub struct YuragiHand;

impl YuragiHand {
    /// How far it goes from where it should.
    pub const AWAY: f32 = 1.5;
    /// How long each tremble is, and the points that make it.
    pub const WAVE: f32 = 36.0;
    pub const STEP: f32 = 6.0;
    /// It goes over each edge twice, with a thinner pen.
    pub const TIMES: u32 = 2;
    pub const PEN: f32 = 0.7;
    /// Smaller than this, it would be a stain.
    pub const LEAST: f32 = 12.0;
    /// The letters of a hand are smaller for the same size.
    const LETTERS: f32 = 1.15;

    fn id() -> Id {
        Id::unique("yuragi_hand")
    }

    #[must_use]
    pub fn is_on(ctx: &Context) -> bool {
        ctx.data(|data| data.get_temp(Self::id())).unwrap_or_default()
    }

    /// Draws in this style, or in the usual one.
    pub fn scope<R>(is_on: bool, ctx: &Context, draw: impl FnOnce() -> R) -> R {
        let was = Self::is_on(ctx);
        ctx.data_mut(|data| data.insert_temp(Self::id(), is_on));
        let answer = draw();
        ctx.data_mut(|data| data.insert_temp(Self::id(), was));
        answer
    }

    /// The letters that go with the lines. The ones of code are as always.
    #[must_use]
    pub fn font(ctx: &Context, font: FontId) -> FontId {
        let is_code = font.family == YuragiTypography::CODE.font().family;
        if is_code || !Self::is_on(ctx) {
            return font;
        }
        FontId::new(font.size * Self::LETTERS, Self::family())
    }

    fn family() -> FontFamily {
        YuragiWeight::Hand.family()
    }
}
