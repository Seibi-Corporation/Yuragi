use serde::{Deserialize, Serialize};

use super::{ConnectorLook, ObjectId, Tip};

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
    #[serde(default, skip_serializing_if = "ConnectorLook::is_usual")]
    pub look: ConnectorLook,
}

impl Connector {
    /// What its ends have. The lines of a circuit have no arrow, unless a
    /// person puts one.
    #[must_use]
    pub fn tips(&self) -> [Tip; 2] {
        let usual = if self.to_pin.is_none() { Tip::Arrow } else { Tip::None };
        [self.look.start, self.look.end.unwrap_or(usual)]
    }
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
