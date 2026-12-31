//! The canvas: draw shapes, join them, and use them again.

mod data;
mod ui;

pub use data::models::{
    Animation, Background, Block, BlockKind, Check, Chip, ChipKind, Clip, Condition, Connector,
    ConnectorLook, Contour, Cube, CubeKind, DevicePlaces, Diagram, Drawing, Effect, End, Event,
    Expression, Film, FilmGrip, FilmLine, FilmPiece, FilmPoint, FilmProperty, Flow, Formula,
    FormulaTarget, GestureKind, GestureMove, Gestures, Knot, Lesson, LessonStep, Library,
    LineStyle, LineWay, Looks, Noise, NoiseId, ObjectId, OwnAnimation, OwnId, Paint, Pattern,
    Picture, Pin, PinId, Pose, Reading, ReadyNoise, Recipe, Rule, SavedCurve, Script, Shape,
    ShapeKind, ShiftWay, Side, Signal, Skin, Slot, Sound, SoundClip, StateTag, Step, Texture, Tip,
    Track, Trick, TrickKind, TrickWay, Wave, WaveForm, Way, Widget, WorkDraft,
};
pub use data::repositories::{
    DiagramRepository, FileDiagramRepository, FileTextureRepository, FileWidgetRepository,
    TextureRepository, WidgetRepository,
};
pub use data::services::{
    Arrange, Assembler, Brought, Cells, CellsText, ChipSymbol, Circuit, CodeProblem,
    CodeProblemKind, Combining, ConnectorRoute, CubeLook, CubeNews, CubePack, Cue, DEMO_SIZE,
    Devices, DiagramFile, DigitShape, DrawingMaker, DrawingMesh, Example, FilmText, Fork, Graph,
    Guide, Lanes, LinePath, Logic, MotionProblem, MotionProblemKind, MotionText, NoiseMaker,
    Outline, PackFile, PackReader, PictureReader, PictureSource, Player, Prop, PropKind, Sections,
    Shot, SkinMaker, Snapping, SoundMixer, SoundReader, SvgReader, TextKind, TextProblem,
    TextProblemKind, Tone, ToneMixer, Toward, Trace, Traces, TruthTable, World, cell_at, copy_of,
    corner_of, cut, demo, particles, piece,
};
pub use ui::screens::{EditorAction, EditorScreen, LearnAction, LearnScreen};
pub use ui::state::{
    AnimationEditing, BlocksTable, Camera, CubeBrush, CurveEditing, CurveTarget, DocumentAction,
    DocumentState, EditorState, FromText, Gesture, Grip, Held, KnotId, KnotPart, Learning,
    LibraryAction, LibraryNotice, LibraryPage, LibraryState, Moment, NewObject, Notice, Order,
    PanelGroup, Parade, Piece, Reel, Show, SoundRoom, Stage, Studio, StudioTab, TextureShelf,
    VideoDesk, VideoProgress, VideoWork, Voice, Wanted, Workshop,
};
pub use ui::widgets::{DemoPainter, EditorCommand, FilmCamera, FilmOrder, PhotoCache, about};
