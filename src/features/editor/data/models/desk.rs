use std::collections::{BTreeMap, BTreeSet};

use egui::{Rect, Vec2};
use serde::{Deserialize, Serialize};

/// The panels around the canvas, that a person puts where they like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PanelKind {
    /// What can be added.
    Shapes,
    /// What is selected, or the background.
    Selection,
    Blocks,
    Film,
    Layers,
}

impl PanelKind {
    pub const ALL: [Self; 5] =
        [Self::Shapes, Self::Selection, Self::Blocks, Self::Film, Self::Layers];

    #[must_use]
    pub const fn usual_place(self) -> DeskPlace {
        match self {
            Self::Shapes => DeskPlace::Left,
            Self::Selection | Self::Blocks | Self::Layers => DeskPlace::Right,
            Self::Film => DeskPlace::Bottom,
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum DeskPlace {
    Left,
    #[default]
    Right,
    Bottom,
    /// Over the canvas, anywhere.
    Loose,
}

impl DeskPlace {
    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Bottom, Self::Loose];
}

/// Where a panel is, and how large. Nothing is its usual size.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelSpot {
    pub place: DeskPlace,
    /// How wide it is at a side, or how tall under the canvas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f32>,
    /// Its corner and its size while it is loose, from the corner of the window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<[f32; 4]>,
    pub is_hidden: bool,
}

impl PanelSpot {
    #[must_use]
    pub fn loose_frame(&self) -> Option<Rect> {
        let [x, y, wide, tall] = self.frame?;
        Some(Rect::from_min_size(egui::pos2(x, y), Vec2::new(wide, tall)))
    }
}

/// The sections of the panel of the selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InspectorPart {
    Place,
    Look,
    /// Movement, states, links and actions.
    Life,
    /// To keep it in the library.
    Reuse,
}

impl InspectorPart {
    pub const ALL: [Self; 4] = [Self::Place, Self::Look, Self::Life, Self::Reuse];

    /// The others are only their name, so all of them are seen from the start.
    const fn is_usually_open(self) -> bool {
        matches!(self, Self::Place | Self::Look)
    }
}

/// Where each panel is. Only the ones that were moved are kept.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Desk {
    spots: BTreeMap<PanelKind, PanelSpot>,
    /// The sections that are not as they come.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    turned: BTreeSet<InspectorPart>,
}

impl Desk {
    #[must_use]
    pub fn spot(&self, kind: PanelKind) -> PanelSpot {
        let usual = PanelSpot { place: kind.usual_place(), ..PanelSpot::default() };
        self.spots.get(&kind).copied().unwrap_or(usual)
    }

    pub fn change(&mut self, kind: PanelKind, change: impl FnOnce(&mut PanelSpot)) {
        let mut spot = self.spot(kind);
        change(&mut spot);
        self.spots.insert(kind, spot);
    }

    #[must_use]
    pub fn is_open(&self, part: InspectorPart) -> bool {
        part.is_usually_open() != self.turned.contains(&part)
    }

    pub fn open(&mut self, part: InspectorPart, is_open: bool) {
        if is_open == part.is_usually_open() {
            self.turned.remove(&part);
        } else {
            self.turned.insert(part);
        }
    }

    #[must_use]
    pub fn is_usual(&self) -> bool {
        self.spots.is_empty() && self.turned.is_empty()
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        self.spots.values().all(|spot| {
            spot.size.is_none_or(f32::is_finite)
                && spot.frame.is_none_or(|frame| frame.into_iter().all(f32::is_finite))
        })
    }
}
