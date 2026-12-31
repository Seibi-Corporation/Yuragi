//! How long each movement of the interface takes.

use egui::{Context, Id};

/// Durations in seconds.
pub struct YuragiMotion;

impl YuragiMotion {
    /// Hover and pressed.
    pub const FAST: f32 = 0.10;
    /// Checkbox, switch, tooltip.
    pub const SHORT: f32 = 0.16;
    /// Menus, panels, notices.
    pub const MEDIUM: f32 = 0.24;
    /// Full screen, change of page.
    pub const LONG: f32 = 0.40;

    /// How fast the drops of the start screen float: turns of a circle, in
    /// radians per second.
    pub const DRIFT: f32 = 0.35;

    /// Whether the person asked for less movement.
    #[must_use]
    pub fn is_reduced(ctx: &Context) -> bool {
        ctx.data(|data| data.get_temp(id())).unwrap_or_default()
    }

    pub fn set_reduced(ctx: &Context, reduced: bool) {
        ctx.data_mut(|data| data.insert_temp(id(), reduced));
    }
}

fn id() -> Id {
    Id::unique("yuragi_reduced_motion")
}
