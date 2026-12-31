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
    /// The panel with the shapes, and one of them.
    pub const SHAPES_PANEL: f32 = 104.0;
    pub const SHAPE_TILE: f32 = 64.0;
    pub const SHAPE_SAMPLE: [f32; 2] = [36.0, 24.0];
    /// The panel of what is selected.
    pub const INSPECTOR: f32 = 208.0;
    /// Room for "400 %".
    pub const ZOOM_LABEL: f32 = 56.0;
    /// The least width that the drops need beside the words.
    pub const DROPS_MIN: f32 = 320.0;
    /// Where they go when there is less: beside the logo.
    pub const DROPS_SMALL: [f32; 2] = [180.0, 104.0];
    /// The widest a floating message gets, and how far it is swiped to leave.
    pub const TOAST: f32 = 560.0;
    pub const SWIPE: f32 = 96.0;
    /// A menu that opens from a button. A taller one scrolls.
    pub const MENU: f32 = 280.0;
    pub const MENU_TALL: f32 = 360.0;
    pub const SELECT_MENU: f32 = 200.0;
    /// The editor of curves, and the square where the curve is.
    pub const CURVE_EDITOR: f32 = 480.0;
    pub const CURVE_PLOT: f32 = 200.0;
    pub const ANIMATION_EDITOR: f32 = 800.0;
    /// From here on, its code goes at the side of its fields.
    pub const ANIMATION_COLUMNS: f32 = 640.0;
    pub const ANIMATION_PREVIEW: f32 = 132.0;
    pub const SHORTCUTS: f32 = 480.0;
    pub const DIALOG: f32 = 400.0;
    /// Width of the horizontal logo on the start screen.
    pub const LOGO: f32 = 260.0;
    pub const LOGO_SMALL: f32 = 120.0;
    /// The widest a line of text gets, so it stays easy to read.
    pub const TEXT_MAX: f32 = 560.0;
    pub const PAGE_MAX: f32 = 960.0;
    pub const WINDOW: [f32; 2] = [1280.0, 800.0];
    pub const WINDOW_MIN: [f32; 2] = [640.0, 480.0];
}
