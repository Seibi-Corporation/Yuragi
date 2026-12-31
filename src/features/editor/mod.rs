//! The canvas: draw shapes, join them and move them.

mod data;
mod ui;

pub use data::models::{Connector, Diagram, ObjectId, Shape, ShapeKind, Side};
pub use data::services::{ConnectorRoute, Guide, Snapping};
pub use ui::screens::{EditorAction, EditorScreen};
pub use ui::state::{Camera, EditorState, Gesture, Grip};
pub use ui::widgets::EditorCommand;
