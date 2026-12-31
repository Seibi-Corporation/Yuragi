//! The measures of the canvas.

/// Sizes in pixels, except the zoom, which is how many times larger.
pub struct YuragiCanvas;

impl YuragiCanvas {
    /// Between two dots of the background.
    pub const GRID: f32 = 24.0;
    /// The dots thin out when they would get closer than this.
    pub const GRID_MIN: f32 = 16.0;
    pub const GRID_DOT: f32 = 1.0;
    /// Positions and sizes are multiples of this one.
    pub const SNAP: f32 = 8.0;
    /// How near a guide pulls.
    pub const SNAP_REACH: f32 = 6.0;

    /// A new shape, and a new text.
    pub const SHAPE: [f32; 2] = [160.0, 80.0];
    pub const TEXT: [f32; 2] = [160.0, 40.0];
    /// The parts that answer.
    pub const SWITCH: [f32; 2] = [80.0, 40.0];
    pub const LAMP: [f32; 2] = [80.0, 80.0];
    pub const BUTTON: [f32; 2] = [120.0, 48.0];
    pub const BAR: [f32; 2] = [160.0, 32.0];
    pub const LEVEL_FULL: f32 = 100.0;
    /// Between a knob or a bulb and what is around, in outlines.
    pub const KNOB_GAP: f32 = 3.0;
    /// What an arrow key moves a slider.
    pub const LEVEL_STEP: f32 = 5.0;
    /// Between a part and its words.
    pub const TEXT_BELOW: f32 = 6.0;
    pub const SHAPE_MIN: f32 = 24.0;
    /// Between a shape and the connected one that a click creates.
    pub const NEIGHBOR_GAP: f32 = 72.0;
    /// How far a copy lands from the original.
    pub const COPY_STEP: f32 = 24.0;
    pub const OUTLINE: f32 = 1.5;
    pub const TEXT_MARGIN: f32 = 12.0;
    /// How much of the width a text uses in a figure with slanted or pointed
    /// sides, from 0 to 1.
    pub const TEXT_IN_SLANTED: f32 = 0.7;
    pub const TEXT_IN_POINTED: f32 = 0.5;
    /// Text is not drawn when it would be smaller than this.
    pub const TEXT_VISIBLE: f32 = 3.0;
    /// Below this zoom, the small details are not drawn.
    pub const FAR: f32 = 0.3;
    /// How far out of the view an object is still drawn.
    pub const BEYOND: f32 = 200.0;

    pub const CONNECTOR: f32 = 2.0;
    pub const CONNECTOR_CORNER: f32 = 8.0;
    pub const ARROW: f32 = 10.0;
    /// How far a connector leaves a shape before it turns.
    pub const STUB: f32 = 24.0;

    /// The square of a corner that resizes, and the area that answers.
    pub const HANDLE: f32 = 9.0;
    pub const HANDLE_HIT: f32 = 24.0;
    pub const EDGE_HIT: f32 = 10.0;
    /// The dots that start a connector.
    pub const DOT: f32 = 6.0;
    pub const DOT_DISTANCE: f32 = 22.0;

    /// The neck of a shape that stretches, in radii of its smaller side.
    pub const LIQUID_JOIN: f32 = 1.3;
    /// What an arrow key moves a handle of a curve.
    pub const CURVE_STEP: f32 = 0.05;
    /// How large a drop is when it comes out, as a part of its size.
    pub const LIQUID_DROP: f32 = 0.6;
    /// How far it is pulled, in its own sizes, until all of it has followed.
    pub const LIQUID_REACH: f32 = 1.6;

    pub const ZOOM_MIN: f32 = 0.1;
    pub const ZOOM_MAX: f32 = 4.0;
    pub const ZOOM_STEP: f32 = 1.25;
    /// Free space around everything when the diagram is fitted in the window.
    pub const FIT_MARGIN: f32 = 48.0;
}
