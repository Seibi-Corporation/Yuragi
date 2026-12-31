//! The canvas: draw shapes, join them, and use them again.

mod data;
mod ui;

pub use data::models::{
    Animation, Background, Block, BlockKind, Check, Chip, ChipKind, Clip, Condition, Connector,
    Contour, DevicePlaces, Diagram, Drawing, Effect, End, Event, Expression, Film, FilmGrip,
    FilmLine, FilmPiece, FilmPoint, FilmProperty, Flow, Formula, FormulaTarget, GestureKind,
    GestureMove, Gestures, Knot, Library, Looks, ObjectId, OwnAnimation, OwnId, Paint, Pattern,
    Picture, Pin, PinId, Pose, Reading, Recipe, Rule, SavedCurve, Script, Shape, ShapeKind,
    ShiftWay, Side, Signal, Slot, StateTag, Step, Track, WaveForm, Widget, WorkDraft,
};
pub use data::repositories::{
    DiagramRepository, FileDiagramRepository, FileWidgetRepository, WidgetRepository,
};
pub use data::services::{
    Assembler, Brought, CellsText, ChipSymbol, Circuit, CodeProblem, CodeProblemKind, Combining,
    ConnectorRoute, Cue, Devices, DiagramFile, DigitShape, DrawingMaker, DrawingMesh, Fork, Guide,
    Lanes, Logic, MotionProblem, MotionProblemKind, MotionText, Outline, PictureReader,
    PictureSource, Player, Snapping, SvgReader, Trace, Traces, TruthTable, copy_of,
};
pub use ui::screens::{EditorAction, EditorScreen};
pub use ui::state::{
    AnimationEditing, BlocksTable, Camera, CurveEditing, CurveTarget, DocumentAction,
    DocumentState, EditorState, Gesture, Grip, Held, KnotId, KnotPart, LibraryAction,
    LibraryNotice, LibraryPage, LibraryState, Moment, NewObject, Notice, Order, PanelGroup, Parade,
    Piece, Reel, Stage, Wanted, Workshop,
};
pub use ui::widgets::{EditorCommand, PhotoCache};
