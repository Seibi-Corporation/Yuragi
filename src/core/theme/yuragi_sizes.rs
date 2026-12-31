//! Every width, height and diameter.

/// Sizes of the pieces, in pixels.
pub struct YuragiSizes;

impl YuragiSizes {
    /// Height of a button or a field.
    pub const CONTROL: f32 = 36.0;
    /// Height of the same pieces in side panels. Over the 24 px WCAG asks for.
    pub const CONTROL_SMALL: f32 = 28.0;
    pub const ICON: f32 = 20.0;
    pub const ICON_LARGE: f32 = 32.0;
    /// Width of the horizontal logo on the start screen.
    pub const LOGO: f32 = 260.0;
    pub const LOGO_SMALL: f32 = 120.0;
    /// The widest a line of text gets, so it stays easy to read.
    pub const TEXT_MAX: f32 = 560.0;
    pub const PAGE_MAX: f32 = 960.0;
    pub const WINDOW: [f32; 2] = [1280.0, 800.0];
    pub const WINDOW_MIN: [f32; 2] = [640.0, 480.0];
}
