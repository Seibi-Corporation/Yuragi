use std::sync::Arc;

use egui::{Rect, pos2, vec2};
use serde::{Deserialize, Serialize};

use super::super::models::{
    Animation, Chip, ChipKind, Cube, Drawing, Looks, ObjectId, Picture, Pin, Plan, Shape,
    ShapeKind, Story, Tech, Texture,
};
use super::DiagramFile;
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

/// A shape as it is written in a file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShapeEntry {
    pub id: ObjectId,
    kind: ShapeKind,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    #[serde(default)]
    text: String,
    #[serde(default)]
    color: YuragiSwatch,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    group: Option<u32>,
    #[serde(default, skip_serializing_if = "is_zero")]
    level: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    entrance: Option<Animation>,
    /// Its place in the list of photos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    picture: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    texture: Option<Texture>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drawing: Option<Drawing>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    name: String,
    #[serde(default, skip_serializing_if = "Looks::is_empty")]
    states: Looks,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    asks: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pins: Vec<Pin>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cells: Vec<u64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    code: String,
    /// The circuit that a part has inside.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inner: Option<Box<DiagramFile>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chip: Option<Chip>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cube: Option<Cube>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    story: Option<Story>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tech: Option<Tech>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    plan: Option<Plan>,
    #[serde(default, skip_serializing_if = "is_first")]
    layer: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_locked: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_idea: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_private: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    web: String,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde")]
const fn is_first(layer: &u32) -> bool {
    *layer == 0
}

/// Most shapes have no level, and their files need not say so.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde")]
fn is_zero(level: &f32) -> bool {
    *level <= 0.0
}

impl ShapeEntry {
    /// `picture` is its place in the list of photos.
    pub fn of(shape: &Shape, picture: Option<usize>) -> Self {
        Self {
            id: shape.id,
            kind: shape.kind,
            x: shape.frame.min.x,
            y: shape.frame.min.y,
            width: shape.frame.width(),
            height: shape.frame.height(),
            text: shape.text.clone(),
            color: shape.swatch,
            group: shape.group,
            level: shape.level,
            entrance: shape.entrance,
            picture,
            texture: shape.texture,
            drawing: shape.drawing.clone(),
            name: shape.name.clone(),
            states: shape.looks.clone(),
            asks: shape.is_asked,
            // The ones of a chip come from what it is.
            cells: shape.cells.clone(),
            code: shape.code.clone(),
            inner: shape.inner.as_ref().map(|inner| Box::new(DiagramFile::from_diagram(inner))),
            pins: if shape.chip.is_some() { Vec::new() } else { shape.pins.clone() },
            chip: shape.chip,
            cube: shape.cube,
            story: shape.story.clone(),
            tech: shape.tech.clone(),
            plan: shape.plan.clone(),
            layer: shape.layer,
            is_locked: shape.is_locked,
            is_idea: shape.is_idea,
            is_private: shape.is_private,
            web: shape.web.clone(),
        }
    }

    /// What it says is right: a file can come from anywhere.
    pub fn check(self, pictures: &[Option<Picture>]) -> Option<Shape> {
        let picture = self.picture.map(|place| pictures.get(place)?.clone());
        // It says it has one, and it is not there.
        if picture == Some(None) || (self.kind == ShapeKind::Picture && picture.is_none()) {
            return None;
        }
        let has_picture = picture.is_some();
        let is_drawing = self.kind == ShapeKind::Drawing;
        if is_drawing != self.drawing.as_ref().is_some_and(Drawing::is_right) {
            return None;
        }
        let inner = match self.inner {
            Some(inner) => Some(Arc::new(inner.into_draft().ok()?.diagram)),
            None => None,
        };
        let is_own = self.chip.is_some_and(|chip| chip.kind == ChipKind::Own);
        if is_own != inner.is_some() {
            return None;
        }
        let own_pins = inner.as_ref().map(|inner| inner.as_part().1);
        let numbers = [self.x, self.y, self.width, self.height, self.level];
        let is_right = numbers.iter().all(|number| number.is_finite())
            && self.width > 0.0
            && self.height > 0.0
            && self.web.len() <= Shape::LONGEST_WEB
            && (0.0..=Shape::FULL).contains(&self.level)
            && self.entrance.is_none_or(|entrance| entrance.is_right())
            && self.texture.is_none_or(|texture| texture.is_right())
            && self.states.is_right(has_picture)
            && self.pins.iter().all(Pin::is_right)
            && self.chip.is_some() == (self.kind == ShapeKind::Chip)
            && self.chip.is_none_or(|chip| chip.is_right())
            && self.cube.is_some() == (self.kind == ShapeKind::Cube)
            && self.cube.is_none_or(Cube::is_right)
            && self.story.is_some() == (self.kind == ShapeKind::Story)
            && self.story.as_ref().is_none_or(Story::is_right)
            && self.tech.is_some() == (self.kind == ShapeKind::Tech)
            && self.tech.as_ref().is_none_or(Tech::is_right)
            && self.plan.is_some() == (self.kind == ShapeKind::Plan)
            && self.plan.as_ref().is_none_or(Plan::is_right)
            && self.cells.len() <= Chip::MOST_CELLS
            && self.code.len() <= Chip::MOST_CELLS
            && self.group.is_none_or(|group| group < u32::MAX / 2);
        is_right.then(|| Shape {
            id: self.id,
            kind: self.kind,
            frame: near(self.x, self.y, self.width, self.height),
            text: self.text,
            swatch: self.color,
            group: self.group,
            level: self.level,
            entrance: self.entrance,
            picture: picture.flatten(),
            texture: self.texture,
            drawing: self.drawing,
            name: self.name,
            looks: self.states,
            is_asked: self.asks,
            pins: own_pins.unwrap_or_else(|| self.chip.map_or(self.pins, |chip| chip.pins())),
            inner,
            chip: self.chip,
            cube: self.cube,
            story: self.story,
            tech: self.tech,
            plan: self.plan,
            layer: self.layer,
            is_locked: self.is_locked,
            is_idea: self.is_idea,
            is_private: self.is_private,
            web: self.web,
            cells: self.cells,
            code: self.code,
        })
    }
}

/// Where it says, but never so far or so small that its size would be lost in
/// the numbers: saved again, it could not be opened.
fn near(x: f32, y: f32, width: f32, height: f32) -> Rect {
    const FARTHEST: f32 = YuragiCanvas::FARTHEST;
    let place = |number: f32| number.clamp(-FARTHEST, FARTHEST);
    let size = |number: f32| number.clamp(YuragiCanvas::SMALLEST, FARTHEST);
    Rect::from_min_size(pos2(place(x), place(y)), vec2(size(width), size(height)))
}
