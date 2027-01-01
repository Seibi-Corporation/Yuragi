use super::YuragiCanvas;

/// The photos of the canvas, and the pictures that paint a color.
impl YuragiCanvas {
    /// The longest side of a new photo, and the round of its corners.
    pub const PICTURE: f32 = 320.0;
    pub const PICTURE_ROUND: f32 = 8.0;
    /// The longest side that is kept, in its own pixels.
    pub const PICTURE_PIXELS: u32 = 2048;
    /// A photo keeps its own colors.
    pub const PICTURE_TINT: egui::Color32 = egui::Color32::WHITE;
    /// The side of the picture of a round fade: smooth from very near.
    pub const ROUND_FADE: usize = 256;
    /// How many of them are kept.
    pub const ROUND_FADES: usize = 32;
    /// From 1 to 100.
    pub const PICTURE_QUALITY: u8 = 88;
    /// How many are read at once, and the seconds one is kept out of view.
    pub const PICTURES_AT_ONCE: usize = 4;
    pub const PICTURE_REST: f64 = 60.0;
}
