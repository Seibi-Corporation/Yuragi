use egui::Vec2;
use serde::{Deserialize, Serialize};

use crate::core::theme::YuragiCanvas;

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
    /// Points and curves that a person pulls.
    Drawing,
    /// A part that works with signals.
    Chip,
    /// These answer when the diagram is tested.
    Switch,
    Button,
    Slider,
    Lamp,
    Meter,
    /// The ones of UML. The words of the first two are in parts.
    Class,
    Table,
    Actor,
    Package,
    Note,
    Start,
    Finish,
    /// The time of somebody, from top to bottom.
    Lifeline,
    Hexagon,
    /// What somebody does in a process: a row with its name on the left, or a
    /// column with its name above.
    Lane,
    LaneDown,
    /// Code, with a color for each kind of word.
    Code,
    /// A block with energy.
    Cube,
    /// Something of computing that is told with movement.
    Story,
    /// A technology, with its name.
    Tech,
    /// The tasks of a project, along their days.
    Plan,
}

impl ShapeKind {
    /// Its words are in parts, one under another.
    #[must_use]
    pub const fn has_sections(self) -> bool {
        matches!(self, Self::Class | Self::Table)
    }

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

    /// Its words begin at the left, one line under another.
    #[must_use]
    pub const fn has_lines(self) -> bool {
        matches!(self, Self::Class | Self::Table | Self::Code)
    }

    /// It holds what is over it.
    #[must_use]
    pub const fn is_lane(self) -> bool {
        matches!(self, Self::Lane | Self::LaneDown)
    }

    /// How big a new one is.
    #[must_use]
    pub fn size(self) -> Vec2 {
        let size = match self {
            Self::Text => YuragiCanvas::TEXT,
            Self::Switch => YuragiCanvas::SWITCH,
            Self::Lamp => YuragiCanvas::LAMP,
            Self::Button => YuragiCanvas::BUTTON,
            Self::Slider | Self::Meter => YuragiCanvas::BAR,
            Self::Class | Self::Table => YuragiCanvas::CLASS,
            Self::Actor => YuragiCanvas::ACTOR,
            Self::Start | Self::Finish => YuragiCanvas::STATE_DOT,
            Self::Lifeline => YuragiCanvas::LIFELINE,
            Self::Cube => [YuragiCanvas::CUBE; 2],
            Self::Story => YuragiCanvas::STORY,
            Self::Tech => YuragiCanvas::TECH,
            Self::Plan => YuragiCanvas::PLAN,
            Self::Code => YuragiCanvas::CODE,
            Self::Lane => YuragiCanvas::LANE_ROW,
            Self::LaneDown => YuragiCanvas::LANE_COLUMN,
            _ => YuragiCanvas::SHAPE,
        };
        size.into()
    }

    /// How much of the width a text can use without touching the outline.
    #[must_use]
    pub const fn text_width(self) -> f32 {
        match self {
            Self::Diamond | Self::Triangle => YuragiCanvas::TEXT_IN_POINTED,
            Self::Ellipse | Self::Parallelogram | Self::Hexagon => YuragiCanvas::TEXT_IN_SLANTED,
            Self::Package => YuragiCanvas::PACKAGE_TAB[0],
            _ => 1.0,
        }
    }

    /// The ones that a person can pull by their points.
    #[must_use]
    pub const fn has_points(self) -> bool {
        matches!(
            self,
            Self::Rectangle
                | Self::Rounded
                | Self::Ellipse
                | Self::Diamond
                | Self::Parallelogram
                | Self::Triangle
                | Self::Cylinder
                | Self::Drawing
        )
    }

    #[must_use]
    pub fn is_part(self) -> bool {
        Self::PARTS.contains(&self)
    }

    /// What comes through a connector changes it. In a story, it is how far
    /// it goes.
    #[must_use]
    pub fn has_level(self) -> bool {
        self.is_part() || matches!(self, Self::Story | Self::Plan)
    }
}
