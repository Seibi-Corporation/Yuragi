//! The list of what could be better, while it is open.

use super::super::super::data::models::{Diagram, Shape};
use super::super::super::data::services::{Finding, Review};
use super::EditorState;
use crate::core::theme::YuragiTheme;

#[derive(Debug, Clone, Default)]
pub struct Reviewer {
    pub findings: Vec<Finding>,
    /// The diagram that they are of, and how it was seen.
    of: Option<(Diagram, YuragiTheme)>,
}

impl EditorState {
    pub fn toggle_review(&mut self) {
        self.reviewer = match self.reviewer.take() {
            Some(_) => None,
            None => Some(Reviewer::default()),
        };
    }

    /// Looks again, only when something changed.
    pub fn review(&mut self, theme: YuragiTheme, height: impl Fn(&Shape) -> f32) {
        let Some(reviewer) = &mut self.reviewer else { return };
        let is_same =
            reviewer.of.as_ref().is_some_and(|(of, how)| *how == theme && *of == self.diagram);
        // Not in the middle of a drag: the list would jump.
        if !is_same && (self.gesture.is_none() || reviewer.of.is_none()) {
            reviewer.findings = Review::of(&self.diagram, theme, height);
            reviewer.of = Some((self.diagram.clone(), theme));
        }
    }

    /// Selects what a finding says, and goes there.
    pub fn show_finding(&mut self, finding: &Finding) {
        self.select(finding.ids.iter().copied());
        let frames = finding.ids.iter().filter_map(|id| self.diagram.shape(*id));
        if let Some(place) = frames.map(|shape| shape.frame).reduce(egui::Rect::union) {
            self.camera.glide(|camera| camera.reveal(place));
        }
    }

    /// Puts some of them right, in one step.
    pub fn fix_findings(&mut self, findings: &[Finding], height: impl Fn(&Shape) -> f32) {
        self.change(None, |diagram| {
            for finding in findings.iter().filter(|finding| finding.kind.has_fix()) {
                Review::fix(diagram, finding, &height);
            }
        });
    }
}
