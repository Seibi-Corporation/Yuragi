use egui::{Rect, Vec2};
use serde::{Deserialize, Serialize};

use crate::core::theme::{YuragiCanvas, YuragiSwatch};

/// The number of an object, which never changes nor repeats in its diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ObjectId(pub u32);

/// The figure of a shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    Rectangle,
    Rounded,
    Ellipse,
    Diamond,
    Parallelogram,
    Triangle,
    Cylinder,
    Text,
}

impl ShapeKind {
    pub const ALL: [Self; 8] = [
        Self::Rectangle,
        Self::Rounded,
        Self::Ellipse,
        Self::Diamond,
        Self::Parallelogram,
        Self::Triangle,
        Self::Cylinder,
        Self::Text,
    ];

    /// How big a new one is.
    #[must_use]
    pub fn size(self) -> Vec2 {
        if self == Self::Text { YuragiCanvas::TEXT.into() } else { YuragiCanvas::SHAPE.into() }
    }

    /// How much of the width a text can use without touching the outline.
    #[must_use]
    pub const fn text_width(self) -> f32 {
        match self {
            Self::Diamond | Self::Triangle => YuragiCanvas::TEXT_IN_POINTED,
            Self::Ellipse | Self::Parallelogram => YuragiCanvas::TEXT_IN_SLANTED,
            Self::Rectangle | Self::Rounded | Self::Cylinder | Self::Text => 1.0,
        }
    }
}

/// Something drawn on the canvas.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub id: ObjectId,
    pub kind: ShapeKind,
    pub frame: Rect,
    pub text: String,
    pub swatch: YuragiSwatch,
    /// The shapes with the same number move as one.
    pub group: Option<u32>,
}
