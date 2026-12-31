//! The canvas: draw shapes, join them, and use them again.

mod data;
mod ui;

pub use data::models::{
    Animation, Background, Check, Condition, Connector, Diagram, Effect, Event, Library, ObjectId,
    Pattern, Recipe, Rule, SavedCurve, Shape, ShapeKind, Side, Widget, WorkDraft,
};
pub use data::repositories::{
    DiagramRepository, FileDiagramRepository, FileWidgetRepository, WidgetRepository,
};
pub use data::services::{
    ConnectorRoute, Cue, DiagramFile, Guide, Outline, Player, Pose, Snapping,
};
pub use ui::screens::{EditorAction, EditorScreen};
pub use ui::state::{
    Camera, CurveEditing, CurveTarget, DocumentAction, DocumentState, EditorState, Gesture, Grip,
    Held, LibraryNotice, LibraryState, Moment, NewObject, Notice, Stage,
};
pub use ui::widgets::EditorCommand;
