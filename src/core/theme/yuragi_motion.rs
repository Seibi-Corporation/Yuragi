//! How long each movement of the interface takes.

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
}
