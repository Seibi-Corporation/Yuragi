//! The canvas: draw shapes, join them, and use them again.

mod data;
mod ui;

pub use data::models::{
    Background, Check, Condition, Connector, Diagram, Effect, Event, ObjectId, Pattern, Rule,
    Shape, ShapeKind, Side, Widget, WorkDraft,
};
pub use data::repositories::{
    DiagramRepository, FileDiagramRepository, FileWidgetRepository, WidgetRepository,
};
pub use data::services::{ConnectorRoute, DiagramFile, Guide, Player, Snapping};
pub use ui::screens::{EditorAction, EditorScreen};
pub use ui::state::{
    Camera, DocumentAction, DocumentState, EditorState, Gesture, Grip, LibraryNotice, LibraryState,
    NewObject, Notice,
};
pub use ui::widgets::EditorCommand;
