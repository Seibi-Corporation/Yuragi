//! Every width, height and diameter.

/// Sizes of the pieces, in pixels.
pub struct YuragiSizes;

impl YuragiSizes {
    /// More choices than these are better in a list.
    pub const CHOICES_AT_ONCE: usize = 3;
    /// Height of a button or a field.
    pub const CONTROL: f32 = 36.0;
    /// Height of the same pieces in side panels. Over the 24 px WCAG asks for.
    pub const CONTROL_SMALL: f32 = 28.0;
    pub const ICON: f32 = 20.0;
    pub const ICON_LARGE: f32 = 32.0;
    /// The panel with the shapes, and one of them.
    pub const SHAPES_PANEL: f32 = 120.0;
    pub const SHAPE_TILE: f32 = 64.0;
    pub const SHAPE_SAMPLE: [f32; 2] = [36.0, 24.0];
    /// The panel of what is selected.
    pub const INSPECTOR: f32 = 208.0;
    /// The least width that the drops need beside the words.
    pub const DROPS_MIN: f32 = 320.0;
    /// Where they go when there is less: beside the logo.
    pub const DROPS_SMALL: [f32; 2] = [180.0, 104.0];
    /// The widest a floating message gets, and how far it is swiped to leave.
    pub const TOAST: f32 = 560.0;
    pub const SWIPE: f32 = 96.0;
    /// A menu that opens from a button. A taller one scrolls.
    pub const MENU: f32 = 280.0;
    /// The shadow of an edge that hides something, and how much of a small
    /// scroll it can take.
    pub const SCROLL_SHADE: f32 = 28.0;
    pub const SCROLL_SHADE_PART: f32 = 0.15;
    pub const SCROLL_SHADE_ROWS: u8 = 14;
    /// It ends in the middle of a row, so a list that goes on is seen to go on.
    pub const MENU_TALL: f32 = 380.0;
    pub const SELECT_MENU: f32 = 200.0;
    /// The editor of curves, and the square where the curve is.
    pub const CURVE_EDITOR: f32 = 480.0;
    pub const CURVE_PLOT: f32 = 200.0;
    /// The panel of the blocks, and the most of the window it takes.
    pub const BLOCKS: f32 = 452.0;
    pub const BLOCKS_MOST: f32 = 0.54;
    pub const BLOCK_PALETTE: f32 = 132.0;
    pub const BLOCK_NUMBER: f32 = 52.0;
    /// Over and under its fields: room for their ring.
    pub const BLOCK_MARGIN: f32 = 8.0;
    /// The side of a piece that holds others, and its foot.
    pub const BLOCK_SIDE: f32 = 12.0;
    pub const BLOCK_FOOT: f32 = 14.0;
    /// The bump that goes into the next piece.
    pub const BLOCK_BUMP: [f32; 2] = [18.0, 4.0];
    /// How near a piece has to be to snap.
    pub const BLOCK_REACH: f32 = 64.0;
    pub const ANIMATION_EDITOR: f32 = 800.0;
    /// From here on, its code goes at the side of its fields.
    pub const ANIMATION_COLUMNS: f32 = 640.0;
    pub const ANIMATION_PREVIEW: f32 = 132.0;
    /// The least width of a widget in the library, and its height over width.
    pub const CARD: f32 = 208.0;
    pub const CARD_TALL: f32 = 0.62;
    /// The most in a line where there are only a few.
    pub const CARDS_ACROSS: u8 = 3;
    /// How much its drawing grows under the pointer.
    pub const CARD_GROWS: f32 = 0.05;
    pub const LIBRARY_DETAIL: f32 = 640.0;
    pub const LIBRARY_PREVIEW: f32 = 260.0;
    pub const SEARCH: f32 = 220.0;
    /// From here on the search and its buttons share a line.
    pub const SEARCH_LINE: f32 = 880.0;
    pub const SHORTCUTS: f32 = 480.0;
    /// The cells of a truth table.
    pub const TABLE_CELL: f32 = 72.0;
    pub const TABLE_ROW: f32 = 32.0;
    pub const TABLE_MOST: f32 = 800.0;
    /// The timeline: its rows, the names, the numbers above and how much of the
    /// window it can take.
    pub const FILM_ROW: f32 = 44.0;
    pub const FILM_NAMES: f32 = 112.0;
    pub const FILM_RULER: f32 = 24.0;
    pub const FILM_MOST: f32 = 0.42;
    /// A movement inside its bar, and the edge that is dragged.
    pub const FILM_CLIP: f32 = 24.0;
    pub const FILM_EDGE: f32 = 8.0;
    /// How much of a small one its edge is.
    pub const FILM_EDGE_MOST: f32 = 0.25;
    /// The row of a value, with room for its curve.
    pub const FILM_LINE: f32 = 60.0;
    /// How much of the window the canvas of the studio takes, from side to side
    /// and from top to bottom at most, and its proportion.
    pub const STUDIO_CANVAS: f32 = 0.55;
    pub const STUDIO_MOST: f32 = 0.62;
    /// The least room of what goes below it: the controls and a field.
    pub const STUDIO_BELOW: f32 = 204.0;
    pub const STUDIO_WIDE: f32 = 16.0 / 9.0;
    /// The lines of room for what is wrong in a code.
    pub const STUDIO_LINES: f32 = 4.0;
    /// The bar of a presentation, and how far it is from the edge.
    pub const SHOW_BAR: f32 = 24.0;
    /// The words under a drawing: how tall the view is where they have their
    /// own size, how much of its width they fill, how far up they are, and how
    /// solid what is behind them is.
    pub const SUBTITLES_VIEW: f32 = 720.0;
    pub const SUBTITLES_WIDE: f32 = 0.72;
    pub const SUBTITLES_UP: f32 = 0.125;
    pub const SUBTITLES_SOLID: f32 = 0.9;
    /// The window with the notes of who presents.
    pub const NOTES: [f32; 2] = [520.0, 420.0];
    /// The lines of the small drawing of a class.
    pub const SAMPLE_SECTIONS: [f32; 2] = [0.35, 0.68];
    /// The lines of a wave: how far apart they are, and how thick.
    pub const WAVE_STEP: f32 = 3.0;
    pub const WAVE_LINE: f32 = 2.0;
    /// The bar that says what stretch is seen, and its handles.
    pub const FILM_ZOOM: f32 = 24.0;
    pub const FILM_HANDLE: f32 = 12.0;
    /// The least room between two numbers.
    pub const FILM_TICK: f32 = 56.0;
    /// The rows of a diagram of times, their names, and how much of the window
    /// they can take.
    pub const TIMES_ROW: f32 = 40.0;
    /// The least room between two times of the ruler.
    pub const TIMES_TICK: f32 = 64.0;
    pub const TIMES_NAMES: f32 = 112.0;
    pub const TIMES_MOST: f32 = 0.4;
    /// The list of the speeds.
    pub const PACE: f32 = 88.0;
    /// The widest that the name of a control gets.
    pub const TOOLTIP: f32 = 260.0;
    /// The picture of an option, and the figure that moves in it.
    pub const OPTION_PICTURE: [f32; 2] = [72.0, 48.0];
    pub const OPTION_FIGURE: [f32; 2] = [34.0, 22.0];
    pub const DIALOG: f32 = 400.0;
    /// The narrowest card of a lesson, and the room of its words.
    pub const LESSON: f32 = 220.0;
    pub const LESSON_WORDS: f32 = 84.0;
    /// The words of the guide of a lesson, until their size is known.
    pub const GUIDE: [f32; 2] = [280.0, 110.0];
    /// In the small films of the tools: a word, the tip of an arrow, and the
    /// pointer in parts of its size.
    pub const DEMO_WORD: f32 = 4.0;
    pub const DEMO_TIP: f32 = 8.0;
    pub const DEMO_POINTER: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.65], [0.3, 1.0]];
    pub const PROGRESS: f32 = 12.0;
    /// The room that the row of a video needs to say how long it takes.
    pub const VIDEO_NOTE: f32 = 420.0;
    /// The one that the tools of the timeline need to say how long it is.
    pub const FILM_TIMES: f32 = 720.0;
    /// The least room of a panel where a field has several lines.
    pub const SEVERAL_LINES: f32 = 96.0;
    /// How tall the list of what could be better can be.
    pub const REVIEW: f32 = 440.0;
    /// The least canvas that is left beside a card.
    pub const CARD_BESIDE: f32 = 280.0;
    pub const MINI_MAP: [f32; 2] = [200.0, 128.0];
    /// Room for the moment and how long it all is.
    pub const FILM_CLOCKS: f32 = 128.0;
    /// The points that a video is tall, whatever its pixels are.
    pub const VIDEO_HEIGHT: f32 = 720.0;
    /// The window of a diagram from a text, from where it has two columns, the
    /// least and the most of its field, what is over and under it, and the
    /// list of the kinds.
    /// Around a drawing in its page of the internet.
    pub const WEB_MARGIN: f32 = 56.0;
    pub const FROM_TEXT: f32 = 1040.0;
    pub const FROM_TEXT_COLUMNS: f32 = 480.0;
    pub const FROM_TEXT_FIELD: [f32; 2] = [120.0, 440.0];
    pub const FROM_TEXT_AROUND: f32 = 376.0;
    pub const FROM_TEXT_KIND: f32 = 80.0;
    /// The least that a tree of a program gets small while it is looked at.
    pub const TREE_LEAST: f32 = 0.8;
    /// How wide a letter of a program is in its tree, more or less.
    pub const CODE_LETTER: f32 = 9.0;
    /// Where a color goes to another, in degrees: down, and a whole turn.
    pub const FADE_DOWN: f32 = 90.0;
    pub const FADE_TURN: f32 = 360.0;
    /// The band of a slider, and how wide what is pulled is.
    pub const SLIDER: f32 = 12.0;
    pub const SLIDER_KNOB: f32 = 12.0;
    /// The most that the list of the pages takes of its menu.
    pub const PAGES_TALL: f32 = 180.0;
    /// The bar that looks for words.
    pub const SEEK: f32 = 300.0;
    /// The least that a drawing of the panel takes of a row.
    pub const TILE: f32 = 92.0;
    /// What takes a panel, and how far apart its points are.
    pub const GRIP: f32 = 12.0;
    pub const GRIP_DOTS: f32 = 5.0;
    /// The edge of a panel that makes it larger.
    pub const GRIP_EDGE: f32 = 4.0;
    /// How near a side a panel has to be to stay there.
    pub const DESK_NEAR: f32 = 72.0;
    /// The least that a panel is under the canvas, and that the wide ones are at
    /// a side.
    pub const DESK_LOW: f32 = 128.0;
    pub const DESK_WIDE: f32 = 320.0;
    /// A loose panel that was never one: how tall, and how far from the corner.
    pub const DESK_TALL: f32 = 420.0;
    pub const DESK_ASIDE: f32 = 32.0;
    /// What a panel takes of the window under the canvas, until it is pulled.
    pub const DESK_USUAL: f32 = 0.34;
    pub const DESK_LOWEST: f32 = 168.0;
    /// The most of the room that a side takes.
    pub const DESK_MOST: f32 = 0.6;
    /// What the panels of both sides always leave for the canvas.
    pub const CANVAS_LEAST: f32 = 160.0;
    /// How solid the place is where a panel would be left.
    pub const GHOST: f32 = 0.75;
    /// What an arrow moves something that is larger than its place.
    pub const VIEW_STEP: f32 = 48.0;
    /// The program of a processor, beside the diagram.
    pub const CODE_FIELD: f32 = 176.0;
    /// Where what an order is about begins.
    pub const COMPILER_ABOUT: f32 = 232.0;
    /// The most letters of a line that a problem repeats.
    pub const SAID: usize = 40;
    /// Width of the horizontal logo on the start screen.
    pub const LOGO: f32 = 260.0;
    pub const LOGO_SMALL: f32 = 120.0;
    /// The widest a line of text gets, so it stays easy to read.
    pub const TEXT_MAX: f32 = 560.0;
    pub const PAGE_MAX: f32 = 960.0;
    pub const WINDOW: [f32; 2] = [1280.0, 800.0];
    pub const WINDOW_MIN: [f32; 2] = [640.0, 480.0];

    /// The photo of what cannot be drawn with lines: pixels for each point, and
    /// the longest side that it can have.
    pub const PATCH_SCALE: f32 = 4.0;
    pub const PATCH_MOST: f32 = 4096.0;
    /// What there is around a drawing when it goes out of the app.
    pub const EXPORT_MARGIN: f32 = 24.0;
    /// The longest side of a picture, in pixels.
    pub const EXPORT_MOST: f32 = 16384.0;
    /// A point of a PDF is larger than one of the screen.
    pub const PAPER_POINT: f32 = 0.75;
    /// A small drawing is not made larger than this in an animation.
    pub const GIF_SCALE_MOST: f32 = 2.0;
    /// The longest side of an animation, in pixels: small, middle and large.
    pub const GIF_SIDES: [f32; 3] = [480.0, 720.0, 1080.0];
    /// How many pixels each point of a picture has.
    pub const PICTURE_SCALES: [f32; 3] = [1.0, 2.0, 4.0];
    /// How tall the drawing is in the window that exports it.
    pub const EXPORT_PREVIEW: f32 = 168.0;
    /// The bar of a recording where it floats, its mark, and its level.
    pub const RECORD_BAR: f32 = 480.0;
    pub const RECORD_DOT: f32 = 6.0;
    pub const RECORD_LEVEL: f32 = 72.0;
    /// Something that can be done, in a menu, and its drawing.
    pub const MENU_ROW: f32 = 36.0;
    pub const MENU_PICTURE: f32 = 28.0;
    /// The window that finds anything, and how tall its answers are.
    pub const FINDER: f32 = 560.0;
    pub const FINDER_TALL: f32 = 420.0;
    /// The menu of the right button.
    pub const CONTEXT_MENU: f32 = 288.0;
    /// The words of the first screen, before what there is to open.
    pub const HERO: f32 = 372.0;
    /// The list of languages.
    pub const LANGUAGES: f32 = 304.0;
}
