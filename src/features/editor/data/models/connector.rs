use serde::{Deserialize, Serialize};

use super::ObjectId;

/// An arrow from one shape to another. It finds its own way between them, so
/// it stays neat when they move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connector {
    pub id: ObjectId,
    pub from: ObjectId,
    pub to: ObjectId,
}
