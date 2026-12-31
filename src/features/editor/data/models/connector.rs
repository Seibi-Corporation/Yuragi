use serde::{Deserialize, Serialize};

use super::ObjectId;

/// An arrow from one shape to another. It finds its own way between them, so
/// it stays neat when they move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connector {
    pub id: ObjectId,
    pub from: ObjectId,
    pub to: ObjectId,
    /// The pins at its ends. Without one it goes to the nearest side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_pin: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_pin: Option<u32>,
}

/// One end of a connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct End {
    pub shape: ObjectId,
    pub pin: Option<u32>,
}

impl From<ObjectId> for End {
    fn from(shape: ObjectId) -> Self {
        Self { shape, pin: None }
    }
}
