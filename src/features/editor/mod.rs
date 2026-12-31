//! The canvas: draw shapes, join them, and use them again.

mod data;
mod ui;

pub use data::models::{
    Animation, Background, Block, BlockKind, Check, Condition, Connector, Contour, Diagram,
    Drawing, Effect, End, Event, Expression, Flow, Formula, FormulaTarget, GestureKind,
    GestureMove, Gestures, Knot, Library, Looks, ObjectId, OwnAnimation, OwnId, Paint, Pattern,
    Picture, Pin, Pose, Recipe, Rule, SavedCurve, Script, Shape, ShapeKind, Side, Slot, StateTag,
    Step, Widget, WorkDraft,
};
pub use data::repositories::{
    DiagramRepository, FileDiagramRepository, FileWidgetRepository, WidgetRepository,
};
pub use data::services::{
    Brought, Combining, ConnectorRoute, Cue, DiagramFile, DrawingMaker, DrawingMesh, Guide,
    MotionProblem, MotionProblemKind, MotionText, Outline, PictureReader, PictureSource, Player,
    Snapping, SvgReader, copy_of,
};
pub use ui::screens::{EditorAction, EditorScreen};
pub use ui::state::{
    AnimationEditing, BlocksTable, Camera, CurveEditing, CurveTarget, DocumentAction,
    DocumentState, EditorState, Gesture, Grip, Held, KnotId, KnotPart, LibraryAction,
    LibraryNotice, LibraryPage, LibraryState, Moment, NewObject, Notice, Order, Parade, Piece,
    Stage, Wanted, Workshop,
};
pub use ui::widgets::{EditorCommand, PhotoCache};
