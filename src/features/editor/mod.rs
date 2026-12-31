//! The canvas: draw shapes, join them and move them.

mod data;
mod ui;

pub use data::models::{
    Background, Connector, Diagram, ObjectId, Pattern, Shape, ShapeKind, Side, WorkDraft,
};
pub use data::repositories::{DiagramRepository, FileDiagramRepository};
pub use data::services::{ConnectorRoute, DiagramFile, Guide, Snapping};
pub use ui::screens::{EditorAction, EditorScreen};
pub use ui::state::{Camera, DocumentAction, DocumentState, EditorState, Gesture, Grip, Notice};
pub use ui::widgets::EditorCommand;
