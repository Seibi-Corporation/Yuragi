use super::YuragiCanvas;

/// The photos of the canvas, and the pictures that paint a color.
impl YuragiCanvas {
    /// How far the keys take the view from the map, in points of the screen.
    pub const MAP_STEP: f32 = 96.0;
    /// Words nearer than this to an edge look cut.
    pub const TEXT_LEAST_ROOM: f32 = 2.0;
    /// The least contrast of words, as WCAG 2.2 asks, and how much of a figure
    /// has to be under another one to say it.
    pub const READABLE: f32 = 4.5;
    pub const OVERLAP: f32 = 0.08;
    /// A new figure of code, and how wide a letter of it is.
    pub const CODE: [f32; 2] = [320.0, 136.0];
    pub const CODE_LETTER: f32 = 7.83;
    /// A new plan, the row of its days and of each task, and its edge.
    pub const PLAN: [f32; 2] = [560.0, 152.0];
    pub const PLAN_HEAD: f32 = 32.0;
    pub const PLAN_ROW: f32 = 28.0;
    pub const PLAN_EDGE: f32 = 8.0;
    /// How much of its width the names take, and of its row a bar.
    pub const PLAN_NAMES: f32 = 0.3;
    pub const PLAN_BAR: f32 = 0.6;
    pub const PLAN_ROUND: f32 = 0.25;
    /// How much of its line has the color of what is not done.
    pub const PLAN_FAINT: f32 = 0.25;
    /// The room of a number above, the tip of an arrow, and the line of what
    /// cannot be late, with the least contrast of a drawing.
    pub const PLAN_TICK: f32 = 32.0;
    pub const PLAN_TIP: f32 = 8.0;
    pub const PLAN_URGENT: f32 = 3.0;
    pub const PLAN_SEEN: f32 = 3.0;
    /// A lane of each kind, and the room of its name.
    pub const LANE_ROW: [f32; 2] = [720.0, 144.0];
    pub const LANE_COLUMN: [f32; 2] = [240.0, 480.0];
    pub const LANE_NAME: f32 = 120.0;
    pub const LANE_NAME_DOWN: f32 = 48.0;
    /// Two edges this near are the same one.
    pub const LANE_NEAR: f32 = 1.5;
    /// How much of its color is seen behind what it holds.
    pub const LANE_BODY: f32 = 0.35;
    /// The first idea of a mind map, the others, and the room between them.
    pub const IDEA_FIRST: [f32; 2] = [184.0, 64.0];
    pub const IDEA: [f32; 2] = [96.0, 36.0];
    pub const IDEA_WORDS: [f32; 2] = [40.0, 32.0];
    /// The widest that the words make one.
    pub const IDEA_WIDEST: f32 = 240.0;
    pub const IDEA_BESIDE: f32 = 16.0;
    pub const IDEA_ALONG: f32 = 64.0;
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
    /// The line of who presents, and their light.
    pub const PENCIL: f32 = 4.0;
    pub const LIGHT: f32 = 14.0;
    /// How large the letters of a new formula are, and how near to their real
    /// curves its lines are, for letters of size 1.
    pub const MATH_LETTER: f32 = 40.0;
    pub const MATH_FLAT: f64 = 0.002;
    /// How much of the height of its window the field of a formula takes,
    /// and its least one.
    pub const MATH_FIELD: f32 = 0.5;
    pub const MATH_FIELD_LEAST: f32 = 112.0;
    /// The pen that writes them, for letters of size 1, their edge, how small
    /// a sign is when it is not there, and how much it goes around the others.
    pub const MATH_PEN: f32 = 0.035;
    pub const MATH_EDGE: f32 = 0.6;
    pub const MATH_AWAY: f32 = 0.6;
    pub const MATH_ARC: f32 = 0.18;
}
