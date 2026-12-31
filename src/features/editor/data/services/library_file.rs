use serde::{Deserialize, Serialize};

use super::super::models::{Gestures, Library, OwnAnimation, SavedCurve, Widget};
use super::DiagramFile;
use crate::core::errors::Failure;
use crate::core::motion::YuragiCurve;

/// The library of a person as it is written in a file.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct LibraryFile {
    #[serde(default)]
    widgets: Vec<WidgetEntry>,
    #[serde(default)]
    curves: Vec<CurveEntry>,
    #[serde(default)]
    animations: Vec<OwnAnimation>,
    #[serde(default)]
    gestures: Gestures,
}

#[derive(Debug, Serialize, Deserialize)]
struct WidgetEntry {
    name: String,
    content: DiagramFile,
}

#[derive(Debug, Serialize, Deserialize)]
struct CurveEntry {
    name: String,
    curve: YuragiCurve,
}

impl LibraryFile {
    #[must_use]
    pub fn from_library(library: &Library) -> Self {
        let widgets = library.widgets.iter().map(|widget| WidgetEntry {
            name: widget.name.clone(),
            content: DiagramFile::from_diagram(&widget.content),
        });
        let curves = library
            .curves
            .iter()
            .map(|saved| CurveEntry { name: saved.name.clone(), curve: saved.curve });
        let animations = library.animations.clone();
        Self {
            widgets: widgets.collect(),
            curves: curves.collect(),
            animations,
            gestures: library.gestures.clone(),
        }
    }

    pub fn into_library(self) -> Result<Library, Failure> {
        let widgets = self.widgets.into_iter().map(|entry| {
            let content = entry.content.into_draft()?.diagram;
            Ok(Widget { name: entry.name, content })
        });
        let curves = self.curves.into_iter().map(|entry| {
            let is_right = entry.curve.is_finite();
            let curve = entry.curve.within_limits();
            is_right.then_some(SavedCurve { name: entry.name, curve }).ok_or(Failure::Unreadable)
        });
        let widgets: Result<_, _> = widgets.collect();
        let curves: Result<_, _> = curves.collect();
        let are_right = self.gestures.appear.is_right() && self.gestures.leave.is_right();
        if !are_right || !self.animations.iter().all(OwnAnimation::is_right) {
            return Err(Failure::Unreadable);
        }
        Ok(Library {
            widgets: widgets?,
            curves: curves?,
            animations: self.animations,
            gestures: self.gestures,
        })
    }
}
