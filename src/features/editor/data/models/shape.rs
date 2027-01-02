use std::sync::Arc;

use egui::Rect;
use serde::{Deserialize, Serialize};

use super::{
    Animation, Chip, Cube, Diagram, Drawing, Looks, Picture, Pin, Plan, ShapeKind, Story, Tech,
    Texture,
};
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

/// The number of an object, which never changes nor repeats in its diagram.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct ObjectId(pub u32);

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
    pub texture: Option<Texture>,
    /// The points of a drawing.
    pub drawing: Option<Drawing>,
    /// What the person calls it, to find it among the parts.
    pub name: String,
    /// How it is in the other states of its widget.
    pub looks: Looks,
    /// Who uses the widget is asked for its words and its color.
    pub is_asked: bool,
    /// Where the connectors arrive, besides the middle of its sides.
    pub pins: Vec<Pin>,
    /// What a memory has written from the start.
    pub cells: Vec<u64>,
    /// The program of a processor.
    pub code: String,
    /// The circuit that a part of the person has inside.
    pub inner: Option<Arc<Diagram>>,
    /// What it is when it works with signals.
    pub chip: Option<Chip>,
    /// What it is when it is a block with energy.
    pub cube: Option<Cube>,
    pub story: Option<Story>,
    pub tech: Option<Tech>,
    /// The tasks of a project, with their days.
    pub plan: Option<Plan>,
    /// The number of its layer.
    pub layer: u32,
    pub is_locked: bool,
    /// It is part of a mind map, which keeps itself in order.
    pub is_idea: bool,
    /// Only for who draws: it is not presented nor exported.
    pub is_private: bool,
    /// The page of the internet that it opens, as the person wrote it.
    pub web: String,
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
            texture: None,
            drawing: None,
            name: String::new(),
            looks: Looks::NONE,
            is_asked: false,
            pins: Vec::new(),
            cells: Vec::new(),
            code: String::new(),
            inner: None,
            chip: None,
            cube: None,
            story: None,
            tech: None,
            plan: None,
            layer: 0,
            is_locked: false,
            is_idea: false,
            is_private: false,
            web: String::new(),
        }
    }

    /// The largest level.
    pub const FULL: f32 = YuragiCanvas::LEVEL_FULL;

    /// Only a tunnel has its name inside.
    const fn has_chip_below(&self) -> bool {
        matches!(self.chip, Some(chip) if !matches!(chip.kind, super::ChipKind::Tunnel))
    }

    /// The words go under it, because its drawing says something by itself.
    #[must_use]
    pub const fn has_words_below(&self) -> bool {
        let speaks = matches!(
            self.kind,
            ShapeKind::Switch
                | ShapeKind::Slider
                | ShapeKind::Lamp
                | ShapeKind::Meter
                | ShapeKind::Actor
                | ShapeKind::Start
                | ShapeKind::Finish
                | ShapeKind::Lifeline
                | ShapeKind::Cube
                | ShapeKind::Story
                | ShapeKind::Plan
                | ShapeKind::Tech
        );
        speaks || self.picture.is_some() || self.has_chip_below()
    }

    /// How a person would call it by its words. Of a class, only its name.
    #[must_use]
    pub fn called(&self) -> &str {
        if self.kind == ShapeKind::Code {
            return self.text.lines().find(|line| !line.trim().is_empty()).unwrap_or_default();
        }
        if !self.kind.has_sections() {
            return &self.text;
        }
        // What is above the name, as «interface», is what it is.
        let is_name = |line: &&str| !line.is_empty() && !line.starts_with(['«', '<']);
        self.text.lines().map(str::trim).find(is_name).unwrap_or(&self.text)
    }

    /// Takes the figure of another one, with what fills it.
    pub fn take_figure(&mut self, other: &Self) {
        self.kind = other.kind;
        self.swatch = other.swatch;
        self.picture.clone_from(&other.picture);
        self.texture = other.texture;
        self.drawing.clone_from(&other.drawing);
        self.chip = other.chip;
        self.cube = other.cube;
        self.story.clone_from(&other.story);
        self.tech.clone_from(&other.tech);
        self.plan.clone_from(&other.plan);
        self.pins.clone_from(&other.pins);
        self.cells.clone_from(&other.cells);
        self.code.clone_from(&other.code);
        self.inner.clone_from(&other.inner);
    }

    #[must_use]
    pub fn pin(&self, id: Option<u32>) -> Option<&Pin> {
        self.pins.iter().find(|pin| Some(pin.id) == id)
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
