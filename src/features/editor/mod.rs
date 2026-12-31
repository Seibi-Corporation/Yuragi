//! The canvas: draw shapes, join them, and use them again.

mod data;
mod ui;

pub use data::models::{
    Animation, Background, Block, BlockKind, Check, Chip, ChipKind, Clip, Condition, Connector,
    ConnectorLook, Contour, DevicePlaces, Diagram, Drawing, Effect, End, Event, Expression, Film,
    FilmGrip, FilmLine, FilmPiece, FilmPoint, FilmProperty, Flow, Formula, FormulaTarget,
    GestureKind, GestureMove, Gestures, Knot, Library, LineStyle, LineWay, Looks, Noise, NoiseId,
    ObjectId, OwnAnimation, OwnId, Paint, Pattern, Picture, Pin, PinId, Pose, Reading, ReadyNoise,
    Recipe, Rule, SavedCurve, Script, Shape, ShapeKind, ShiftWay, Side, Signal, Skin, Slot, Sound,
    SoundClip, StateTag, Step, Texture, Tip, Track, Trick, TrickKind, TrickWay, Wave, WaveForm,
    Widget, WorkDraft,
};
pub use data::repositories::{
    DiagramRepository, FileDiagramRepository, FileWidgetRepository, WidgetRepository,
};
pub use data::services::{
    Arrange, Assembler, Brought, Cells, CellsText, ChipSymbol, Circuit, CodeProblem,
    CodeProblemKind, Combining, ConnectorRoute, Cue, Devices, DiagramFile, DigitShape,
    DrawingMaker, DrawingMesh, Example, FilmText, Fork, Graph, Guide, Lanes, LinePath, Logic,
    MotionProblem, MotionProblemKind, MotionText, NoiseMaker, Outline, PictureReader,
    PictureSource, Player, Sections, Shot, SkinMaker, Snapping, SoundMixer, SoundReader, SvgReader,
    TextKind, TextProblem, TextProblemKind, Tone, ToneMixer, Toward, Trace, Traces, TruthTable,
    copy_of, cut, particles, piece,
};
pub use ui::screens::{EditorAction, EditorScreen};
pub use ui::state::{
    AnimationEditing, BlocksTable, Camera, CurveEditing, CurveTarget, DocumentAction,
    DocumentState, EditorState, FromText, Gesture, Grip, Held, KnotId, KnotPart, LibraryAction,
    LibraryNotice, LibraryPage, LibraryState, Moment, NewObject, Notice, Order, PanelGroup, Parade,
    Piece, Reel, Show, SoundRoom, Stage, Studio, StudioTab, VideoDesk, VideoProgress, VideoWork,
    Voice, Wanted, Workshop,
};
pub use ui::widgets::{EditorCommand, FilmCamera, FilmOrder, PhotoCache};
