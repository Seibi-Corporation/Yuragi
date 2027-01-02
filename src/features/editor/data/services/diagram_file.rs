use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use serde::{Deserialize, Serialize};

use super::super::models::{
    Background, BlockKind, Connector, Diagram, Film, Layer, ObjectId, OwnAnimation, OwnId, Picture,
    Rule, Script, Shape, Source, WorkDraft,
};
use super::shape_entry::ShapeEntry;
use super::{PictureReader, SoundsFile};
use crate::core::errors::Failure;

/// Goes up when an older app could not understand the file.
const VERSION: u32 = 8;
/// What one with several pages needs, when nothing goes from one to another.
const BOOK: u32 = 7;
/// What a file with only one page needs, so that an older app can open it.
const ALONE: u32 = 6;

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source: Option<Source>,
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
    /// When there is more than one. An older app opens the file without them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    layers: Vec<Layer>,
    /// When there are several, all of them are here, and nothing out of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pages: Vec<PageEntry>,
    /// The one that was in use.
    #[serde(default, skip_serializing_if = "is_first")]
    page: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct PageEntry {
    /// The one that the pieces that go to it know.
    #[serde(default, skip_serializing_if = "is_zero")]
    id: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    name: String,
    content: DiagramFile,
}

/// Some piece goes to another page.
fn has_turns(diagram: &Diagram) -> bool {
    let mut has_turns = false;
    for (_, page) in diagram.contents() {
        for script in page.scripts() {
            script.visit(&mut |block| has_turns |= matches!(block.kind, BlockKind::Turn { .. }));
        }
    }
    has_turns
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde")]
fn is_zero(id: &u32) -> bool {
    *id == 0
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde")]
fn is_first(page: &usize) -> bool {
    *page == 0
}

impl DiagramFile {
    #[must_use]
    pub fn from_diagram(diagram: &Diagram) -> Self {
        let contents = diagram.contents();
        if matches!(contents.as_slice(), [(name, _)] if name.is_empty()) {
            return Self::from_page(diagram);
        }
        let pages = contents.into_iter().zip(diagram.pages()).map(|((name, content), page)| {
            PageEntry { id: page.id, name, content: Self::from_page(&content) }
        });
        let version = if has_turns(diagram) { VERSION } else { BOOK };
        let (pages, page) = (pages.collect(), diagram.page());
        Self { version, pages, page, ..Self::from_page(&Diagram::default()) }
    }

    fn from_page(diagram: &Diagram) -> Self {
        let layers = Some(diagram.layers()).filter(|layers| *layers != [Layer::default()]);
        let diagram = &diagram.whole();
        let mut pictures: Vec<&Picture> = Vec::new();
        let mut place = |picture| {
            pictures.iter().position(|one| *one == picture).unwrap_or_else(|| {
                pictures.push(picture);
                pictures.len() - 1
            })
        };
        let shapes = diagram.shapes().iter().map(|shape| {
            let place = shape.picture.as_ref().map(&mut place);
            ShapeEntry::of(shape, place)
        });
        let shapes = shapes.collect();
        Self {
            version: ALONE,
            path: None,
            background: diagram.background,
            source: diagram.source.as_deref().cloned(),
            shapes,
            connectors: diagram.connectors().to_vec(),
            rules: Vec::new(),
            scripts: diagram.scripts().to_vec(),
            animations: diagram.animations().clone(),
            sounds: SoundsFile::from_diagram(diagram),
            film: Some(diagram.film().clone()).filter(|film| *film != Film::default()),
            pictures: pictures.iter().map(|one| BASE64_STANDARD.encode(one.bytes())).collect(),
            layers: layers.unwrap_or_default(),
            pages: Vec::new(),
            page: 0,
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
        if !self.pages.is_empty() {
            let pages = self.pages.into_iter().map(|page| {
                // A book in a page of a book is a mistake.
                let is_page = page.content.pages.is_empty();
                let content = is_page.then_some(page.content).ok_or(Failure::Unreadable)?;
                Ok((page.id, page.name, content.into_draft()?.diagram))
            });
            let pages: Vec<_> = pages.collect::<Result<_, Failure>>()?;
            let diagram = Diagram::from_contents(pages, self.page).ok_or(Failure::Unreadable)?;
            return Ok(WorkDraft { diagram, path: self.path });
        }
        let last_id = self.last_id();
        let layers = self.layers;
        let ids: BTreeSet<_> = layers.iter().map(|layer| layer.id).collect();
        if ids.len() != layers.len() {
            return Err(Failure::Unreadable);
        }
        let mut last = last_id;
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
                // The last thing: what is hidden has to be right too.
                if !layers.is_empty() {
                    diagram.set_layers(layers);
                }
                let is_right = self.source.as_ref().is_none_or(Source::is_right);
                diagram.source = self.source.map(Arc::new);
                (fits && is_right).then_some(diagram)
            })
            .ok_or(Failure::Unreadable)?;
        Ok(WorkDraft { diagram, path: self.path })
    }
}
