use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use egui::{Rect, pos2, vec2};
use serde::{Deserialize, Serialize};

use super::super::models::{
    Animation, Background, Chip, ChipKind, Connector, Cube, Diagram, Drawing, Film, Looks,
    ObjectId, OwnAnimation, OwnId, Picture, Pin, Rule, Script, Shape, ShapeKind, Story, Tech,
    Texture, WorkDraft,
};
use super::{PictureReader, SoundsFile};
use crate::core::errors::Failure;
use crate::core::theme::YuragiSwatch;

/// Goes up when an older app could not understand the file.
const VERSION: u32 = 6;

/// A diagram as it is written in a file. It is apart from the models, so these
/// can change and old files still open.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiagramFile {
    version: u32,
    /// Only in the draft of unsaved work: the file it comes from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    path: Option<PathBuf>,
    #[serde(default)]
    background: Background,
    #[serde(default)]
    shapes: Vec<ShapeEntry>,
    #[serde(default)]
    connectors: Vec<Connector>,
    /// Only in files of the first version.
    #[serde(default, skip_serializing)]
    rules: Vec<Rule>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    scripts: Vec<Script>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    animations: BTreeMap<OwnId, OwnAnimation>,
    /// How it goes along the time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    film: Option<Film>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sounds: Option<SoundsFile>,
    /// Each photo once, in base 64.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pictures: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct ShapeEntry {
    id: ObjectId,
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
}

/// Most shapes have no level, and their files need not say so.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde")]
fn is_zero(level: &f32) -> bool {
    *level <= 0.0
}

impl DiagramFile {
    #[must_use]
    pub fn from_diagram(diagram: &Diagram) -> Self {
        let mut pictures: Vec<&Picture> = Vec::new();
        let mut place = |picture| {
            pictures.iter().position(|one| *one == picture).unwrap_or_else(|| {
                pictures.push(picture);
                pictures.len() - 1
            })
        };
        let shapes = diagram.shapes().iter().map(|shape| ShapeEntry {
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
            picture: shape.picture.as_ref().map(&mut place),
            texture: shape.texture,
            drawing: shape.drawing.clone(),
            name: shape.name.clone(),
            states: shape.looks.clone(),
            asks: shape.is_asked,
            // The ones of a chip come from what it is.
            cells: shape.cells.clone(),
            code: shape.code.clone(),
            inner: shape.inner.as_ref().map(|inner| Box::new(Self::from_diagram(inner))),
            pins: if shape.chip.is_some() { Vec::new() } else { shape.pins.clone() },
            chip: shape.chip,
            cube: shape.cube,
            story: shape.story.clone(),
            tech: shape.tech.clone(),
        });
        let shapes = shapes.collect();
        Self {
            version: VERSION,
            path: None,
            background: diagram.background,
            shapes,
            connectors: diagram.connectors().to_vec(),
            rules: Vec::new(),
            scripts: diagram.scripts().to_vec(),
            animations: diagram.animations().clone(),
            sounds: SoundsFile::from_diagram(diagram),
            film: Some(diagram.film().clone()).filter(|film| *film != Film::default()),
            pictures: pictures.iter().map(|one| BASE64_STANDARD.encode(one.bytes())).collect(),
        }
    }

    #[must_use]
    pub fn from_draft(draft: &WorkDraft) -> Self {
        Self { path: draft.path.clone(), ..Self::from_diagram(&draft.diagram) }
    }

    fn last_id(&self) -> u32 {
        let shapes = self.shapes.iter().map(|one| one.id.0);
        let connectors = self.connectors.iter().map(|one| one.id.0);
        let rules = self.rules.iter().map(|one| one.id.0);
        shapes.chain(connectors).chain(rules).max().unwrap_or_default()
    }

    /// Checks it all: a file can come from anywhere.
    pub fn into_draft(self) -> Result<WorkDraft, Failure> {
        if self.version > VERSION {
            return Err(Failure::TooNew);
        }
        let mut last = self.last_id();
        let mut scripts = self.scripts;
        scripts.extend(self.rules.iter().map(|rule| {
            Script::from_rule(rule, || {
                last = last.saturating_add(1);
                ObjectId(last)
            })
        }));
        let pictures = self
            .pictures
            .iter()
            .map(|text| BASE64_STANDARD.decode(text).ok().and_then(PictureReader::stored));
        let pictures: Vec<_> = pictures.collect();
        let shapes = self.shapes.into_iter().map(|shape| shape.check(&pictures));
        let shapes: Option<Vec<Shape>> = shapes.collect();
        let mut film = self.film;
        let mut noises = BTreeMap::new();
        if let Some(sounds) = self.sounds {
            let heard = sounds.read().ok_or(Failure::Unreadable)?;
            noises = heard.noises;
            if !heard.clips.is_empty() {
                film.get_or_insert_default().sounds = heard.clips;
            }
        }
        let diagram = shapes
            .and_then(|shapes| {
                Diagram::from_parts(
                    self.animations,
                    shapes,
                    self.connectors,
                    scripts,
                    self.background,
                )
            })
            .and_then(|mut diagram| {
                let fits =
                    diagram.set_noises(noises) && film.is_none_or(|film| diagram.set_film(film));
                fits.then_some(diagram)
            })
            .ok_or(Failure::Unreadable)?;
        Ok(WorkDraft { diagram, path: self.path })
    }
}

impl ShapeEntry {
    fn check(self, pictures: &[Option<Picture>]) -> Option<Shape> {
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
            && self.cells.len() <= Chip::MOST_CELLS
            && self.code.len() <= Chip::MOST_CELLS
            && self.group.is_none_or(|group| group < u32::MAX / 2);
        is_right.then(|| Shape {
            id: self.id,
            kind: self.kind,
            frame: Rect::from_min_size(pos2(self.x, self.y), vec2(self.width, self.height)),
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
            cells: self.cells,
            code: self.code,
        })
    }
}
