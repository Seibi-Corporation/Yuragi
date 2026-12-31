//! Puts the shapes of a diagram in order by themselves.

mod circle;
mod flow;
mod layers;
mod organic;
mod tree;
mod units;

use egui::{Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};

use super::super::models::ConnectorLook;
use super::Sections;
use crate::core::theme::{YuragiCanvas, YuragiTypography};

/// Where a diagram goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Toward {
    #[default]
    Down,
    Right,
    Up,
    Left,
}

impl Toward {
    const fn is_sideways(self) -> bool {
        matches!(self, Self::Right | Self::Left)
    }

    /// From a layout that always goes down to one that goes there.
    fn turn(self, place: Pos2) -> Pos2 {
        match self {
            Self::Down => place,
            Self::Up => Pos2::new(place.x, -place.y),
            Self::Right => Pos2::new(place.y, place.x),
            Self::Left => Pos2::new(-place.y, place.x),
        }
    }
}

/// The ways to put shapes in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrange {
    /// In layers, following the arrows.
    Flow(Toward),
    /// Each one with the ones that come from it.
    Tree(Toward),
    /// A tree from the middle outward.
    Radial,
    /// Joined ones attract, and the rest push each other away.
    Organic,
    Circle,
    Grid,
}

impl Default for Arrange {
    fn default() -> Self {
        Self::Flow(Toward::default())
    }
}

/// What is put in order: how big each thing is, and who goes to whom.
#[derive(Debug, Clone, PartialEq)]
pub struct Graph {
    pub sizes: Vec<Vec2>,
    pub links: Vec<(usize, usize)>,
    /// From one layer to the next.
    pub along: f32,
}

impl Default for Graph {
    fn default() -> Self {
        Self { sizes: Vec::new(), links: Vec::new(), along: YuragiCanvas::ARRANGE_ALONG }
    }
}

impl Graph {
    /// How far the layers have to be, for the words of their connectors.
    pub fn along<'a>(looks: impl Iterator<Item = &'a ConnectorLook>, way: Arrange) -> f32 {
        let is_sideways =
            matches!(way, Arrange::Flow(toward) | Arrange::Tree(toward) if toward.is_sideways());
        let need = looks.map(|look| {
            let all = [&look.start_words, &look.words, &look.end_words];
            let said = all.into_iter().filter(|words| !words.is_empty());
            let room = |words: &String| {
                if is_sideways { Sections::width(words) } else { YuragiTypography::CAPTION.line }
            };
            said.map(room).sum::<f32>() + YuragiCanvas::STUB * 2.0
        });
        need.fold(YuragiCanvas::ARRANGE_ALONG, f32::max)
    }
}

impl Arrange {
    pub const ALL: [Self; 10] = [
        Self::Flow(Toward::Down),
        Self::Flow(Toward::Right),
        Self::Flow(Toward::Up),
        Self::Flow(Toward::Left),
        Self::Tree(Toward::Down),
        Self::Tree(Toward::Right),
        Self::Radial,
        Self::Organic,
        Self::Circle,
        Self::Grid,
    ];

    /// The frame of each thing, with the first corner of all at zero.
    #[must_use]
    pub fn frames(self, graph: &Graph) -> Vec<Rect> {
        let count = graph.sizes.len();
        let is_right = |(from, to): &&(usize, usize)| from != to && *from < count && *to < count;
        let links = graph.links.iter().filter(is_right).copied().collect();
        let graph = &Graph { sizes: graph.sizes.clone(), links, along: graph.along };
        let centers = match self {
            Self::Flow(toward) => flow::centers(graph, toward),
            Self::Tree(toward) => tree::centers(graph, toward),
            Self::Radial => circle::radial(graph),
            Self::Organic => organic::centers(graph),
            Self::Circle => circle::around(graph),
            Self::Grid => grid(graph),
        };
        let frames = centers.into_iter().zip(&graph.sizes);
        let frames: Vec<_> =
            frames.map(|(center, size)| Rect::from_center_size(center, *size)).collect();
        let Some(all) = frames.iter().copied().reduce(Rect::union) else { return frames };
        let snap = on_step;
        let place = |frame: Rect| {
            let corner = frame.min - all.min.to_vec2();
            Rect::from_min_size(Pos2::new(snap(corner.x), snap(corner.y)), frame.size())
        };
        frames.into_iter().map(place).collect()
    }
}

fn on_step(value: f32) -> f32 {
    (value / YuragiCanvas::SNAP).round() * YuragiCanvas::SNAP
}

/// In rows, about as wide as tall.
fn grid(graph: &Graph) -> Vec<Pos2> {
    let columns = (graph.sizes.len() as f32).sqrt().ceil().max(1.0) as usize;
    let widest = |index: usize| {
        let column = graph.sizes.iter().skip(index).step_by(columns);
        column.map(|size| size.x).fold(0.0, f32::max)
    };
    let widths: Vec<_> = (0..columns).map(widest).collect();
    let mut centers = Vec::new();
    let mut top = 0.0;
    for row in graph.sizes.chunks(columns) {
        let height = row.iter().map(|size| size.y).fold(0.0, f32::max);
        let mut left = 0.0;
        for width in widths.iter().take(row.len()) {
            centers.push(Pos2::new(left + width / 2.0, top + height / 2.0));
            left += width + YuragiCanvas::ARRANGE_BESIDE;
        }
        top += height + YuragiCanvas::ARRANGE_BESIDE;
    }
    centers
}
