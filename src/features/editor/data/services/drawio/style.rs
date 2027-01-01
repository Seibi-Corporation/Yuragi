use std::collections::HashMap;

use super::super::super::models::{LineStyle, LineWay, ShapeKind, Tip};
use crate::core::theme::YuragiSwatch;

/// How a thing of draw.io looks: names with a value, and names alone.
#[derive(Debug, Clone, Default)]
pub(super) struct Style(HashMap<String, String>);

impl Style {
    pub fn read(text: &str) -> Self {
        let parts = text.split(';').map(str::trim).filter(|part| !part.is_empty());
        let parts = parts.map(|part| {
            let (name, value) = part.split_once('=').unwrap_or((part, ""));
            (name.to_owned(), value.to_owned())
        });
        Self(parts.collect())
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    pub fn is_on(&self, name: &str) -> bool {
        self.get(name) == Some("1")
    }

    fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    pub fn is_group(&self) -> bool {
        self.has("group")
    }

    /// Its name is on the left, as in the lanes of a process.
    pub fn is_lane(&self) -> bool {
        self.get("horizontal") == Some("0")
    }

    /// A box with a title, and other things inside.
    pub fn is_container(&self) -> bool {
        self.has("swimlane") || self.get("shape").is_some_and(|shape| shape == "table")
    }

    fn is_empty_color(&self, name: &str) -> bool {
        self.get(name) == Some("none")
    }

    pub fn kind(&self) -> ShapeKind {
        let shape = self.get("shape").unwrap_or_default();
        // The libraries have their own names, as `mxgraph.flowchart.decision`.
        let shape = shape.rsplit('.').next().unwrap_or_default().to_lowercase();
        let is_bare = self.is_empty_color("strokeColor") && self.is_empty_color("fillColor");
        let named =
            |words: &[&str]| words.iter().any(|word| shape.contains(word) || self.has(word));
        if self.has("text") || (is_bare && shape.is_empty()) {
            ShapeKind::Text
        } else if named(&["cylinder", "datastore", "database", "direct_data"]) {
            ShapeKind::Cylinder
        } else if named(&["ellipse", "cloud", "on-page_reference", "start_1", "start_2"]) {
            ShapeKind::Ellipse
        } else if named(&["rhombus", "decision"]) {
            ShapeKind::Diamond
        } else if named(&["triangle", "merge", "extract"]) {
            ShapeKind::Triangle
        } else if named(&["parallelogram", "trapezoid", "data", "step"]) {
            ShapeKind::Parallelogram
        } else if named(&["hexagon", "preparation"]) {
            ShapeKind::Hexagon
        } else if named(&["umlactor", "actor"]) {
            ShapeKind::Actor
        } else if named(&["note", "card"]) {
            ShapeKind::Note
        } else if named(&["folder", "package", "umlframe"]) {
            ShapeKind::Package
        } else if named(&["umllifeline"]) {
            ShapeKind::Lifeline
        } else if named(&["startstate"]) {
            ShapeKind::Start
        } else if named(&["endstate"]) {
            ShapeKind::Finish
        } else if self.is_on("rounded") || named(&["terminator"]) {
            ShapeKind::Rounded
        } else {
            ShapeKind::Rectangle
        }
    }

    /// The color of ours that is nearest. They can be read in every theme, and
    /// any color cannot.
    pub fn swatch(&self) -> YuragiSwatch {
        let filled = self.get("fillColor").and_then(color);
        let lined = self.get("strokeColor").and_then(color);
        let plain = |swatch: &YuragiSwatch| *swatch != YuragiSwatch::Paper;
        // A white box with a line of a color is of that color.
        let filled = filled.map(swatch_of).filter(plain);
        let lined = lined.map(swatch_of).filter(plain).filter(|one| *one != YuragiSwatch::Ink);
        filled.or(lined).unwrap_or_default()
    }

    pub fn line(&self) -> LineStyle {
        if self.is_on("dashed") {
            let gaps =
                self.get("dashPattern").and_then(|gaps| gaps.split(' ').next()?.parse().ok());
            let is_dotted = gaps.is_some_and(|gap: f32| gap <= 2.0);
            return if is_dotted { LineStyle::Dotted } else { LineStyle::Dashed };
        }
        let width = self.get("strokeWidth").and_then(|width| width.parse::<f32>().ok());
        if width.is_some_and(|width| width >= 3.0) { LineStyle::Thick } else { LineStyle::Solid }
    }

    pub fn way(&self) -> LineWay {
        if self.is_on("curved") {
            LineWay::Curved
        } else if self.get("edgeStyle").is_some_and(|style| !style.is_empty() && style != "none") {
            LineWay::Square
        } else {
            LineWay::Straight
        }
    }

    /// `name` is the arrow of the start or of the end. Without it, a line ends
    /// with an arrow and starts with nothing.
    pub fn tip(&self, name: &str, is_end: bool) -> Tip {
        let usual = if is_end { Tip::Arrow } else { Tip::None };
        let fill = if is_end { "endFill" } else { "startFill" };
        let is_empty = self.get(fill) == Some("0");
        let Some(arrow) = self.get(name) else { return usual };
        match arrow {
            "none" | "" => Tip::None,
            "open" | "openThin" | "openAsync" | "async" => Tip::Open,
            "block" | "blockThin" if is_empty => Tip::Triangle,
            "diamond" | "diamondThin" if is_empty => Tip::Diamond,
            "diamond" | "diamondThin" => Tip::FilledDiamond,
            "oval" | "circle" | "ellipse" => Tip::Circle,
            "cross" | "circlePlus" => Tip::Cross,
            "ERone" | "ERmandOne" => Tip::One,
            "ERmany" => Tip::Many,
            "ERoneToMany" => Tip::OneOrMany,
            "ERzeroToOne" => Tip::ZeroOrOne,
            "ERzeroToMany" => Tip::ZeroOrMany,
            _ => Tip::Arrow,
        }
    }
}

/// `#dae8fc`, or one for each theme: `light-dark(#ffffff, #121212)`.
fn color(text: &str) -> Option<[f32; 3]> {
    let digits = text.split('#').nth(1)?;
    let digits = digits.get(..6).filter(|six| six.chars().all(|one| one.is_ascii_hexdigit()));
    let code = digits.map(ToOwned::to_owned).or_else(|| {
        let three = text.split('#').nth(1)?.get(..3)?;
        Some(three.chars().flat_map(|one| [one, one]).collect())
    })?;
    let part = |at: usize| {
        let part = u8::from_str_radix(code.get(at..at + 2)?, 16).ok()?;
        Some(f32::from(part) / f32::from(u8::MAX))
    };
    Some([part(0)?, part(2)?, part(4)?])
}

fn swatch_of([red, green, blue]: [f32; 3]) -> YuragiSwatch {
    let (most, least) = (red.max(green).max(blue), red.min(green).min(blue));
    let wide = most - least;
    if most < 0.3 {
        return YuragiSwatch::Ink;
    }
    if wide < 0.06 {
        return if most < 0.5 { YuragiSwatch::Ink } else { YuragiSwatch::Paper };
    }
    let turn = if most <= red {
        ((green - blue) / wide).rem_euclid(6.0)
    } else if most <= green {
        (blue - red) / wide + 2.0
    } else {
        (red - green) / wide + 4.0
    };
    match turn * 60.0 {
        hue if hue < 8.0 => YuragiSwatch::Crimson,
        hue if hue < 26.0 => YuragiSwatch::Vermilion,
        hue if hue < 68.0 => YuragiSwatch::Amber,
        hue if hue < 172.0 => YuragiSwatch::Green,
        hue if hue < 268.0 => YuragiSwatch::Blue,
        _ => YuragiSwatch::Crimson,
    }
}
