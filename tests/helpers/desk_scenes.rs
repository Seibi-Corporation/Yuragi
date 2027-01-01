//! Panels in other places.

use egui::{Rect, pos2, vec2};
use yuragi::features::editor::{DeskPlace, PanelKind};

use super::{AppHarness, Scene};

impl Scene {
    /// The figures loose, the selection at the left and the timeline at the right.
    pub fn open_desk(self) -> AppHarness {
        let mut harness = self.open_selected();
        let desk = harness.state_mut().desk_mut();
        desk.put(PanelKind::Selection, DeskPlace::Left);
        let middle = pos2(self.size.x / 2.0 - 60.0, 110.0);
        let size = vec2(216.0, (self.size.y - 220.0).min(420.0));
        desk.put_loose(PanelKind::Shapes, Rect::from_min_size(middle, size));
        harness.run();
        harness
    }

    /// What is selected and its blocks, in the same place.
    pub fn open_tabs(self) -> AppHarness {
        let mut harness = self.open_selected();
        harness.state_mut().editor_mut().toggle_blocks();
        harness.run();
        harness
    }

    /// The figures under the canvas.
    pub fn open_low(self) -> AppHarness {
        let mut harness = self.open_sample();
        harness.state_mut().desk_mut().put(PanelKind::Shapes, DeskPlace::Bottom);
        harness.run();
        harness
    }
}
