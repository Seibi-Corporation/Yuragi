//! Corners and outlines.

/// Corner radius of each kind of piece, in pixels.
pub struct YuragiRadius;

impl YuragiRadius {
    pub const CONTROL: f32 = 8.0;
    pub const PANEL: f32 = 12.0;
}

/// Thickness of each kind of line, in pixels.
pub struct YuragiBorders;

impl YuragiBorders {
    pub const THIN: f32 = 1.0;
    pub const THICK: f32 = 2.0;
    pub const ICON: f32 = 1.75;
    /// The keyboard focus ring and the space between it and its control.
    pub const FOCUS_RING: f32 = 2.0;
    pub const FOCUS_OFFSET: f32 = 2.0;
    /// The ring and the band that keeps it apart from a drawing.
    pub const FOCUS_BAND: f32 = 3.0 * Self::FOCUS_RING;
    /// How far the ring reaches out of its control.
    pub const FOCUS_OUTSET: f32 = Self::FOCUS_OFFSET + Self::FOCUS_RING;
}
