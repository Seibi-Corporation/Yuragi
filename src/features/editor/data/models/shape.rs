use egui::{Rect, Vec2};
use serde::{Deserialize, Serialize};

use super::{Animation, Picture};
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
    /// A photo with its own proportions.
    Picture,
    /// These answer when the diagram is tested.
    Switch,
    Button,
    Slider,
    Lamp,
    Meter,
}

impl ShapeKind {
    /// The ones with a level, which can be used and joined.
    pub const PARTS: [Self; 5] =
        [Self::Switch, Self::Button, Self::Slider, Self::Lamp, Self::Meter];

    /// The ones that can cut a photo.
    pub const CUTS: [Self; 6] = [
        Self::Picture,
        Self::Rectangle,
        Self::Ellipse,
        Self::Diamond,
        Self::Parallelogram,
        Self::Triangle,
    ];

    pub const FIGURES: [Self; 8] = [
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
        let size = match self {
            Self::Text => YuragiCanvas::TEXT,
            Self::Switch => YuragiCanvas::SWITCH,
            Self::Lamp => YuragiCanvas::LAMP,
            Self::Button => YuragiCanvas::BUTTON,
            Self::Slider | Self::Meter => YuragiCanvas::BAR,
            _ => YuragiCanvas::SHAPE,
        };
        size.into()
    }

    /// How much of the width a text can use without touching the outline.
    #[must_use]
    pub const fn text_width(self) -> f32 {
        match self {
            Self::Diamond | Self::Triangle => YuragiCanvas::TEXT_IN_POINTED,
            Self::Ellipse | Self::Parallelogram => YuragiCanvas::TEXT_IN_SLANTED,
            _ => 1.0,
        }
    }

    #[must_use]
    pub fn is_part(self) -> bool {
        Self::PARTS.contains(&self)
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
    /// From 0, off, to 100. Only the parts have one.
    pub level: f32,
    /// How it comes in when the diagram is used.
    pub entrance: Option<Animation>,
    /// The photo that fills it.
    pub picture: Option<Picture>,
}

impl Shape {
    /// One that is only a picture, and is in no diagram.
    #[must_use]
    pub const fn sample(kind: ShapeKind, frame: Rect, swatch: YuragiSwatch) -> Self {
        Self {
            id: ObjectId(0),
            kind,
            frame,
            text: String::new(),
            swatch,
            group: None,
            level: 0.0,
            entrance: None,
            picture: None,
        }
    }

    /// The largest level.
    pub const FULL: f32 = YuragiCanvas::LEVEL_FULL;

    /// The words go under it, because its drawing says something by itself.
    #[must_use]
    pub const fn has_words_below(&self) -> bool {
        let speaks = matches!(
            self.kind,
            ShapeKind::Switch | ShapeKind::Slider | ShapeKind::Lamp | ShapeKind::Meter
        );
        speaks || self.picture.is_some()
    }

    #[must_use]
    pub fn is_on(&self) -> bool {
        self.level > 0.0
    }

    /// Sets the level a part can have: a switch knows nothing in between.
    pub fn set_level(&mut self, level: f32) {
        self.level = match self.kind {
            ShapeKind::Switch if level > 0.0 => Self::FULL,
            _ => level.clamp(0.0, Self::FULL),
        };
    }
}
