use std::collections::BTreeMap;
use std::io::{Read, Seek};

use egui::{Color32, Rgba};
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use super::super::super::models::{Diagram, Paint};
use super::super::SvgReader;
use super::TECHS;
use crate::core::errors::Failure;

/// The logos that a person has in their computer, by their name. They belong to
/// their companies, so they never go in a diagram, in a shared file, nor in the
/// app.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LogoPack {
    drawings: BTreeMap<String, String>,
    /// The color of the ones that are of only one.
    colors: BTreeMap<String, [u8; 3]>,
    /// The ones that the person put one by one. They come before the others.
    own: BTreeMap<String, String>,
}

/// The code of a logo, and the color that its pack says for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Logo<'a> {
    pub text: &'a str,
    pub color: Option<[u8; 3]>,
}

/// What a pack says of each of its logos.
#[derive(Deserialize)]
struct Entry {
    title: String,
    slug: Option<String>,
    hex: String,
}

/// Where a pack says the color of each one.
const COLORS: &str = "data/simple-icons.json";
/// What some packs write after the name.
const ENDINGS: [&str; 6] = ["original", "plain", "line", "icon", "logo", "color"];

impl LogoPack {
    /// A logo is never larger than this. More is not one.
    const LARGEST: u64 = 512 * 1024;
    const MOST: usize = 10_000;
    /// The list of colors, and all the logos together.
    const LIST: u64 = 16 * 1024 * 1024;
    const WHOLE: usize = 64 * 1024 * 1024;

    /// Reads all the SVG of a packed file.
    pub fn read(file: impl Read + Seek) -> Result<Self, Failure> {
        let mut all = ZipArchive::new(file).map_err(|_| Failure::NoLogos)?;
        let mut pack = Self::default();
        let mut weight = 0;
        for index in 0..all.len().min(Self::MOST) {
            if weight > Self::WHOLE {
                // A small file can open into one that fills the memory.
                return Err(Failure::NoLogos);
            }
            let Ok(entry) = all.by_index(index) else { continue };
            let is_list = entry.name().is_ok_and(|name| name.ends_with(COLORS));
            if is_list {
                let list: Result<Vec<Entry>, _> = serde_json::from_reader(entry.take(Self::LIST));
                pack.colors.extend(list.into_iter().flatten().filter_map(color));
                continue;
            }
            let name = entry.name().ok().and_then(|name| {
                let path = name.strip_suffix(".svg")?;
                Some(path.rsplit('/').next().unwrap_or(path).to_lowercase())
            });
            let Some(name) = name else { continue };
            let mut text = String::new();
            if entry.take(Self::LARGEST).read_to_string(&mut text).is_ok() {
                weight += text.len();
                // The first one is kept: "react-original" before "react-line".
                pack.drawings.entry(plain(&name)).or_insert(text);
            }
        }
        if pack.drawings.is_empty() { Err(Failure::NoLogos) } else { Ok(pack) }
    }

    #[must_use]
    pub fn count(&self) -> usize {
        self.drawings.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.drawings.is_empty() && self.own.is_empty()
    }

    /// A logo that the person chose for a technology.
    pub fn put(&mut self, name: &str, text: String) {
        self.own.insert(letters(&said(name)), text);
    }

    /// Another pack comes, and what the person put by hand stays.
    #[must_use]
    pub fn after(self, was: &Self) -> Self {
        Self { own: was.own.clone(), ..self }
    }

    /// The logo of a technology with this name.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<Logo<'_>> {
        if let Some(text) = self.own.get(&letters(&said(name))) {
            return Some(Logo { text, color: None });
        }
        let known = TECHS.iter().find(|(one, ..)| one.eq_ignore_ascii_case(name));
        let others = known.map(|(_, _, others)| others.iter().map(|one| (*one).to_owned()));
        let names = names(name).into_iter().chain(others.into_iter().flatten());
        names.into_iter().find_map(|name| {
            let text = self.drawings.get(&name)?;
            Some(Logo { text, color: self.colors.get(&name).copied() })
        })
    }
}

impl Logo<'_> {
    /// Its parts. One that is only black takes its own color, or the one of the
    /// text when it would not be seen over the card.
    #[must_use]
    pub fn draw(&self, ink: Color32, card: Color32) -> Option<Diagram> {
        const BLACK: u8 = 40;
        let mut logo = SvgReader::read(self.text).ok()?;
        let is_black = |color: [u8; 4]| color[..3].iter().all(|part| *part <= BLACK);
        let paints = logo.shapes().iter().filter_map(|shape| shape.drawing.as_ref()?.paint());
        let is_plain =
            paints.into_iter().all(|paint| paint.fill.into_iter().chain(paint.line).all(is_black));
        if !is_plain {
            return Some(logo);
        }
        let own = self.color.map(|[r, g, b]| Color32::from_rgb(r, g, b));
        let ink = own.filter(|own| is_seen(*own, card)).unwrap_or(ink).to_array();
        let ids: Vec<_> = logo.shapes().iter().map(|shape| shape.id).collect();
        for id in ids {
            let Some(shape) = logo.shape_mut(id) else { continue };
            let paint = shape.drawing.as_ref().and_then(|drawing| drawing.paint());
            let paint = paint.unwrap_or(Paint { fill: Some(ink), ..Paint::default() });
            let (fill, line) = (paint.fill.map(|_| ink), paint.line.map(|_| ink));
            let paint = Paint { fill, line, ..paint };
            shape.drawing = shape.drawing.as_ref().map(|one| one.painted(Some(paint)));
        }
        Some(logo)
    }
}

/// A color stands out over another one.
fn is_seen(one: Color32, other: Color32) -> bool {
    const LEAST: f32 = 1.25;
    const FLARE: f32 = 0.05;
    let light = |color: Color32| Rgba::from(color).intensity() + FLARE;
    let (one, other) = (light(one), light(other));
    one.max(other) / one.min(other) >= LEAST
}

fn color(entry: Entry) -> Option<(String, [u8; 3])> {
    let part = |from: usize| u8::from_str_radix(entry.hex.get(from..from + 2)?, 16).ok();
    // Without a name for its file, it is made from the one of the company.
    let name = entry.slug.as_deref().map_or_else(|| letters(&said(&entry.title)), letters);
    Some((name, [part(0)?, part(2)?, part(4)?]))
}

/// Only its letters and figures, without what a pack writes at the end.
fn plain(name: &str) -> String {
    let short = ENDINGS.iter().find_map(|ending| {
        let rest = name.strip_suffix(ending)?;
        rest.strip_suffix(['-', '_'])
    });
    letters(short.unwrap_or(name))
}

fn letters(name: &str) -> String {
    name.chars().filter(|one| one.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Its signs as words, as the packs write them.
fn said(name: &str) -> String {
    name.replace('.', "dot").replace('+', "plus").replace('#', "sharp").replace('&', "and")
}

/// How a pack can call it: with its signs as words, or without them.
fn names(name: &str) -> Vec<String> {
    let said = said(name);
    // Without its signs, C# would be another one: C.
    let has_signs = name.contains(['#', '+']);
    let short = (!has_signs).then(|| letters(name));
    let without = short.as_deref().and_then(|name| name.strip_suffix("js")).map(str::to_owned);
    [Some(letters(&said)), short, without].into_iter().flatten().collect()
}
