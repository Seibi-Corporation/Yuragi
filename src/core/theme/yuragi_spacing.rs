//! Every gap and margin: a 4 px scale.

/// Distances between things, in pixels.
pub struct YuragiSpacing;

impl YuragiSpacing {
    /// An icon and its text.
    pub const GAP_4: f32 = 4.0;
    /// Inside a control and between small pieces.
    pub const GAP_8: f32 = 8.0;
    /// Between fields.
    pub const GAP_12: f32 = 12.0;
    /// Margin of a panel.
    pub const GAP_16: f32 = 16.0;
    /// Between groups.
    pub const GAP_24: f32 = 24.0;
    /// Between sections, and margin of a page.
    pub const GAP_32: f32 = 32.0;
    /// Around the most important thing of a screen.
    pub const GAP_48: f32 = 48.0;
}
