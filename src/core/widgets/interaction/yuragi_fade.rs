use egui::{Color32, Context, Id, Response};

use crate::core::theme::YuragiMotion;

/// Goes from one look to another little by little. With less movement, at once.
pub struct YuragiFade;

impl YuragiFade {
    /// The color of a control: at rest, under the pointer, or pressed.
    #[must_use]
    pub fn color(response: &Response, rest: Color32, hover: Color32, pressed: Color32) -> Color32 {
        let hovered = Self::part(response, "hovered", response.hovered());
        let down = Self::part(response, "pressed", response.is_pointer_button_down_on());
        rest.lerp_to_gamma(hover, hovered).lerp_to_gamma(pressed, down)
    }

    /// How open is something that opens and closes, from 0 to 1.
    #[must_use]
    pub fn open(ctx: &Context, id: Id, is_open: bool) -> f32 {
        let seconds = if YuragiMotion::is_reduced(ctx) { 0.0 } else { YuragiMotion::SHORT };
        ctx.animate_bool_with_time(id, is_open, seconds)
    }

    /// How much of something is there, from 0 to 1. `name` tells it from the
    /// others of the same control.
    #[must_use]
    pub fn part(response: &Response, name: &str, is_there: bool) -> f32 {
        let is_reduced = YuragiMotion::is_reduced(&response.ctx);
        let seconds = if is_reduced { 0.0 } else { YuragiMotion::FAST };
        response.ctx.animate_bool_with_time(response.id.with(name), is_there, seconds)
    }
}
