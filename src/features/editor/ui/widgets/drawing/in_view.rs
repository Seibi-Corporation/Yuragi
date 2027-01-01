use egui::{Id, Rect, Ui};

use super::super::super::super::data::models::ObjectId;
use super::super::super::state::Camera;
use super::canvas::object_id;
use crate::core::theme::YuragiCanvas;

/// Leaves out the objects that nobody would see, so a large diagram costs as
/// much as the part that is in view.
pub struct InView {
    /// In the diagram, and a little more than what the window shows.
    area: Rect,
    /// What has the keyboard or is being dragged.
    used: [Option<Id>; 2],
}

impl InView {
    pub fn of(ui: &Ui, camera: &Camera) -> Self {
        let focused = ui.memory(egui::Memory::focused);
        Self { area: Self::area(camera), used: [focused, ui.ctx().dragged_id()] }
    }

    /// The part of the diagram that shows. The margin is for the words under a
    /// shape and the turns of a connector.
    pub fn area(camera: &Camera) -> Rect {
        let view = camera.view();
        let shown = Rect::from_min_max(camera.to_diagram(view.min), camera.to_diagram(view.max));
        shown.expand(YuragiCanvas::BEYOND)
    }

    /// The ones in view, and those the keyboard needs: the one in use, its
    /// neighbors, the first and the last. Tab then reaches every object, and
    /// the canvas goes to it.
    pub fn pick<T: Clone>(
        &self,
        all: &[T],
        id: impl Fn(&T) -> ObjectId,
        place: impl Fn(&T) -> Option<Rect>,
    ) -> Vec<T> {
        let is_used = |one: &T| self.used.contains(&Some(object_id(id(one))));
        let is_idle = self.used.iter().all(Option::is_none);
        let used = if is_idle { None } else { all.iter().position(is_used) };
        let last = all.len().saturating_sub(1);
        let is_needed = |index: usize| {
            index == 0 || index == last || used.is_some_and(|used| used.abs_diff(index) <= 1)
        };
        let shows = |one: &T| place(one).is_some_and(|place| self.area.intersects(place));
        let kept = all.iter().enumerate().filter(|(index, one)| is_needed(*index) || shows(one));
        kept.map(|(_, one)| one.clone()).collect()
    }
}
