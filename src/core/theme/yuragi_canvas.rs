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
    /// The longest side of a new photo, and the round of its corners.
    pub const PICTURE: f32 = 320.0;
    pub const PICTURE_ROUND: f32 = 8.0;
    /// The longest side that is kept, in its own pixels.
    pub const PICTURE_PIXELS: u32 = 2048;
    /// A photo keeps its own colors.
    pub const PICTURE_TINT: egui::Color32 = egui::Color32::WHITE;
    /// From 1 to 100.
    pub const PICTURE_QUALITY: u8 = 88;
    /// How many are read at once, and the seconds one is kept out of view.
    pub const PICTURES_AT_ONCE: usize = 4;
    pub const PICTURE_REST: f64 = 60.0;
    /// The least width and height of a drawing, and when two points are one.
    pub const DRAWING_LEAST: f32 = 1.0;
    pub const DRAWING_NEAR: f32 = 0.01;
    /// How long a handle is for a quarter of a circle, in radiuses.
    pub const DRAWING_ROUND: f32 = 0.552_285;
    /// How far a straight line can be from its curve, in a frame from 0 to 1,
    /// and the larger square where the triangles are exact.
    pub const DRAWING_FLAT: f64 = 0.0008;
    pub const DRAWING_LARGE: f32 = 1000.0;
    /// To put figures together the curves are cut as lines this close to them,
    /// and drawn again as curves that miss them by less than the second. A turn
    /// larger than the last one is a corner.
    pub const COMBINE_FLAT: f64 = 0.02;
    pub const COMBINE_MISS: f64 = 0.15;
    pub const COMBINE_NEAR: f32 = 1.5;
    pub const COMBINE_TURN: f64 = 0.24;
    /// How much two handles can turn and still make one line.
    pub const HANDLES_LINE: f32 = 0.01;
    /// The middle of a curve is this far from its ends to its handles.
    pub const CURVE_MIDDLE: f32 = 0.75;
    /// How many parts an SVG can have, and how much a small one grows.
    pub const SVG_PARTS: usize = 3000;
    pub const SVG_GROWS: f32 = 4.0;
    /// The dot of a pin, and how far inside its name is.
    pub const PIN: f32 = 4.0;
    pub const PIN_WORDS: f32 = 8.0;
    /// The dot of a point, the one of its handle, and the one that adds a point.
    pub const KNOT: f32 = 5.0;
    pub const KNOT_HANDLE: f32 = 4.0;
    pub const KNOT_NEW: f32 = 3.0;
    /// The parts that work with signals: a gate, a source, and a small one.
    pub const CHIP: [f32; 2] = [96.0, 64.0];
    pub const CHIP_SOURCE: [f32; 2] = [72.0, 48.0];
    pub const CHIP_SMALL: [f32; 2] = [32.0, 40.0];
    /// The ones with the name of each line inside.
    pub const CHIP_CARD: [f32; 2] = [136.0, 72.0];
    pub const CHIP_HEADER: f32 = 24.0;
    pub const CHIP_CARD_GAP: f32 = 24.0;
    pub const CHIP_TUNNEL: [f32; 2] = [88.0, 32.0];
    pub const CHIP_TRANSCEIVER: [f32; 2] = [128.0, 96.0];
    pub const CHIP_TRANSISTOR: [f32; 2] = [64.0, 64.0];
    pub const CHIP_PASSIVE: [f32; 2] = [96.0, 32.0];
    /// Between a circuit and the part that is made of it.
    pub const BESIDE: f32 = 64.0;
    /// A part made of a circuit, and how many letters of a name fit in it.
    pub const CHIP_OWN: f32 = 144.0;
    pub const CHIP_OWN_NAME: usize = 7;
    /// Between two lines that go side by side.
    pub const LANE: f32 = 8.0;
    pub const CHIP_CPU: [f32; 2] = [216.0, 136.0];
    /// The lights, the letters and the keys of the devices.
    pub const DIGIT: [f32; 2] = [32.0, 56.0];
    pub const DIGIT_LARGE: [f32; 2] = [56.0, 88.0];
    pub const BAR_LIGHT: [f32; 2] = [16.0, 40.0];
    pub const MATRIX_LIGHT: [f32; 2] = [16.0, 16.0];
    pub const LETTER: [f32; 2] = [12.0, 24.0];
    pub const DIP_KEY: [f32; 2] = [24.0, 48.0];
    pub const KEY: [f32; 2] = [32.0, 32.0];
    pub const KEYBOARD: [f32; 2] = [112.0, 48.0];
    /// A buzzer with room for its waves, and how much of it is its box.
    pub const BUZZER: [f32; 2] = [72.0, 72.0];
    pub const BUZZER_BODY: f32 = 0.6;
    pub const BUZZER_HOLE: f32 = 0.25;
    pub const RGB_LIGHT: [f32; 2] = [64.0, 64.0];
    /// At each side of a digit, from its width.
    pub const DIGIT_GAP: f32 = 0.12;
    /// Between two lights or two keys.
    pub const LIGHT_GAP: f32 = 2.0;
    /// The keys that a keyboard is drawn with, and what fits of what waits.
    pub const KEYBOARD_KEYS: [u8; 2] = [9, 3];
    pub const WAITING_LETTERS: usize = 10;
    /// Around a screen, and the room for the names beside it.
    pub const DEVICE_EDGE: f32 = 8.0;
    pub const DEVICE_NAMES: f32 = 32.0;
    pub const CHIP_ALU: [f32; 2] = [128.0, 128.0];
    pub const CHIP_SPLIT: [f32; 2] = [72.0, 24.0];
    pub const CHIP_CHOOSER: [f32; 2] = [80.0, 64.0];
    /// Between two inputs.
    pub const CHIP_PIN_GAP: f32 = 16.0;
    /// The leg between a pin and its part.
    pub const CHIP_LEG: f32 = 16.0;
    pub const CHIP_LEG_MOST: f32 = 0.25;
    /// How big the button of a push is while it is down, from its height.
    pub const PUSH_DOWN: f32 = 0.33;
    /// The dot where a line goes to two places.
    pub const FORK: f32 = 4.0;
    /// Between the columns of a circuit that is ready, and between its parts.
    pub const CIRCUIT_ACROSS: f32 = 88.0;
    pub const CIRCUIT_DOWN: f32 = 32.0;
    /// The same when it has names beside its pins, how large a name is, and how
    /// far from its pin.
    pub const CIRCUIT_NAMES: f32 = 224.0;
    pub const CIRCUIT_NAME: [f32; 2] = [72.0, 22.0];
    pub const CIRCUIT_LEAD: f32 = 24.0;
    /// The triangle of the line of a clock.
    pub const CHIP_CLOCK: f32 = 6.0;
    /// The bubble that negates.
    pub const CHIP_BUBBLE: f32 = 5.0;
    /// How far the turns of the first and the last line of a part are.
    pub const LINES_APART: f32 = 48.0;
    /// How much thicker a line is while a signal goes through it.
    pub const SIGNAL_LINE: f32 = 2.0;
    pub const LEVEL_FULL: f32 = 100.0;
    /// Between a knob or a bulb and what is around, in outlines.
    pub const KNOB_GAP: f32 = 3.0;
    /// What an arrow key moves a slider.
    pub const LEVEL_STEP: f32 = 5.0;
    /// Between a part and its words.
    pub const TEXT_BELOW: f32 = 6.0;
    pub const SHAPE_MIN: f32 = 24.0;
    /// How far a free place is looked for, in times the size of what comes.
    pub const PLACE_RINGS: u8 = 6;
    /// The side of a block with energy.
    pub const CUBE: f32 = 48.0;
    /// Two points of a line that are seen as one, in the screen.
    pub const SAME_PLACE: f32 = 0.05;
    /// How much of a place of a story is for its drawing. Under it is its name.
    pub const THING_TALL: f32 = 0.7;
    /// How wide a drawing is for the lines that arrive, in parts of its height.
    pub const THING_WIDE: f32 = 1.3;
    /// A technology, and the room around it when it has a box.
    pub const TECH: [f32; 2] = [136.0, 136.0];
    pub const TECH_MARGIN: f32 = 0.14;
    /// Around a logo, in parts of the height of its place.
    pub const LOGO_ROOM: f32 = 0.12;
    /// How far what goes around a logo is, in parts of it.
    pub const TECH_ORBIT: f32 = 0.64;
    pub const TECH_LINE: f32 = 0.03;
    /// A story of computing, and its parts: the room above for its name, the
    /// one below for what happens, and the buttons.
    pub const STORY: [f32; 2] = [400.0, 324.0];
    pub const STORY_NAME: f32 = 28.0;
    pub const STORY_LINE: f32 = 36.0;
    pub const STORY_BUTTON: f32 = 32.0;
    /// How much of a token its words can take, across and down.
    pub const TOKEN_WORDS: [f32; 2] = [0.86, 0.8];
    /// The tallest words of a token, in the units of the scene.
    pub const TOKEN_TALL: f32 = 5.0;
    /// The head of the arrow of a story, in the units of the scene.
    pub const STORY_HEAD: f32 = 2.6;
    /// How large a unit of a scene is when a story is taken apart, and one of
    /// what goes from one place to another.
    pub const UNFOLDED: f32 = 8.0;
    pub const UNFOLDED_PILL: f32 = 5.0;
    /// How much of what is not there in a state is seen while it is drawn.
    pub const AWAY: f32 = 0.3;
    /// Between a shape and the connected one that a click creates.
    pub const NEIGHBOR_GAP: f32 = 72.0;
    /// How far a copy lands from the original.
    pub const COPY_STEP: f32 = 24.0;
    /// How far apart the shapes go when they are put in order: beside each
    /// other, and from a layer to the next. And how much they go to the middle.
    pub const ARRANGE_BESIDE: f32 = 40.0;
    pub const ARRANGE_ALONG: f32 = 64.0;
    pub const ARRANGE_GRAVITY: f32 = 0.6;
    /// The least size of a thing that comes from a text, the room of a group
    /// around its things, a person of a sequence, and from a message to the
    /// next.
    pub const NODE: [f32; 2] = [96.0, 48.0];
    pub const GROUP_MARGIN: f32 = 24.0;
    /// How large a point of a texture is, and how small and how large it can be,
    /// in parts of a hundred.
    pub const TEXTURE_POINT: f32 = 4.0;
    pub const TEXTURE_LEAST: f32 = 20.0;
    pub const TEXTURE_MOST: f32 = 800.0;
    /// How much of the color of the line a tinted one has.
    pub const TEXTURE_TINT: f32 = 0.35;
    /// The side of a photo that is repeated.
    pub const TEXTURE_PHOTO: f32 = 96.0;
    /// The pen that draws a figure, in widths of its line.
    pub const PEN_TIP: f32 = 2.5;
    /// A mark by hand: how thick, how far a ring opens and a light goes, how
    /// long a ray is, and how much of a circle is drawn, a little open.
    pub const MARK: f32 = 5.0;
    pub const RING: f32 = 40.0;
    pub const GLOW: f32 = 22.0;
    pub const RAY: f32 = 9.0;
    /// How much of the color of its line a loose piece takes, to be seen.
    pub const LOOSE: f32 = 0.45;
    pub const LOOP: f32 = 1.08;
    pub const LOOP_OUT: f32 = 0.06;
    /// A spark, how large it is with that thickness, how long a paper is for
    /// its width, and how thin a star gets.
    pub const SPARK: f32 = 2.0;
    pub const SPARK_SIZE: f32 = 10.0;
    pub const PAPER: f32 = 0.6;
    pub const STAR_WAIST: f32 = 0.3;
    /// How much is seen of a drawing whose text is half written.
    pub const STALE: f32 = 0.45;
    pub const PERSON: [f32; 2] = [128.0, 48.0];
    pub const MESSAGE: f32 = 48.0;
    /// The figures of UML.
    pub const CLASS: [f32; 2] = [176.0, 120.0];
    pub const ACTOR: [f32; 2] = [48.0, 80.0];
    pub const STATE_DOT: [f32; 2] = [32.0, 32.0];
    pub const LIFELINE: [f32; 2] = [16.0, 240.0];
    /// The arms, the hips and the head of a person, in parts of the figure.
    pub const ACTOR_PARTS: [f32; 3] = [0.42, 0.66, 0.42];
    pub const STATE_INSIDE: f32 = 0.6;
    pub const HEXAGON_LEAN: f32 = 0.125;
    /// How much of the width of a package its tab takes, how tall it is, and the
    /// folded corner of a note.
    pub const PACKAGE_TAB: [f32; 2] = [0.45, 24.0];
    pub const NOTE_FOLD: f32 = 16.0;
    /// Above and below each part of a class.
    pub const SECTION: f32 = 8.0;
    /// About how wide a letter is, to guess the size of something with words.
    pub const LETTER_WIDE: f32 = 7.6;
    /// The strokes of a line and what is between them.
    pub const DASH: [f32; 2] = [8.0, 5.0];
    pub const DOTS: [f32; 2] = [2.0, 4.0];
    pub const LINE_THICK: f32 = 1.8;
    /// The cosine of an angle so open that nobody sees a corner.
    pub const NO_CORNER: f32 = 0.9;
    /// How much larger an empty tip is, so its hole is seen.
    pub const TIP_EMPTY: f32 = 1.4;
    /// Two connectors between the same shapes.
    pub const CONNECTORS_APART: f32 = 32.0;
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

    pub const ZOOM_MIN: f32 = 0.1;
    pub const ZOOM_MAX: f32 = 4.0;
    pub const ZOOM_STEP: f32 = 1.25;
    /// Free space around everything when the diagram is fitted in the window.
    /// The largest that a diagram is while it is presented, or in a video.
    pub const ZOOM_SHOWN: f32 = 2.0;
    pub const FIT_MARGIN: f32 = 48.0;
    /// And how much of a small view it takes at most, on each side.
    pub const FIT_MARGIN_MOST: f32 = 0.15;
}
