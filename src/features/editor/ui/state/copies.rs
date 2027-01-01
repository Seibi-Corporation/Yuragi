//! Copies, groups and widgets: what is drawn once and used many times.

use egui::{Pos2, Rect, Vec2};

use super::super::super::data::models::{Background, Diagram, ObjectId, Reach};
use super::super::super::data::services::{Snapping, cell_at, corner_of};
use super::EditorState;
use crate::core::theme::YuragiCanvas;

impl EditorState {
    pub fn copy_selection(&mut self) {
        let copied = self.diagram.only(&self.with_contents(self.selection.ids()));
        if !copied.shapes().is_empty() {
            self.clipboard = copied;
            self.copied_here = true;
            self.copied_whole = self.selected_shapes().any(|shape| !shape.looks.is_empty())
                && self.selected_widget().iter().all(|id| self.selection.contains(*id));
        }
    }

    pub fn cut_selection(&mut self) {
        self.copy_selection();
        self.delete_selection();
    }

    /// Pastes a step away. Pasting again goes one step further.
    pub fn paste(&mut self) {
        if let Some(widget) = self.pasted_into() {
            self.paste_into(&widget);
            return;
        }
        let has_cubes = self.clipboard.shapes().iter().any(|shape| shape.cube.is_some());
        let step = if has_cubes { YuragiCanvas::CUBE } else { YuragiCanvas::COPY_STEP };
        let step = Vec2::splat(step);
        let ids: Vec<_> = self.clipboard.shapes().iter().map(|shape| shape.id).collect();
        for id in ids {
            if let Some(shape) = self.clipboard.shape_mut(id) {
                shape.translate(step);
            }
        }
        let copied = self.clipboard.clone();
        let is_here = self.copied_here;
        let ids = self.change(None, |diagram| {
            let new = diagram.insert(&copied, Vec2::ZERO);
            if is_here {
                diagram.join_widget(&copied, &new);
            }
            new
        });
        if !ids.is_empty() {
            self.select(ids);
        }
    }

    /// The other widget with states where a part was chosen. What is pasted
    /// goes to it, unless it is a whole widget.
    fn pasted_into(&self) -> Option<Vec<ObjectId>> {
        let first = self.selected_shapes().next()?;
        let widget = self.diagram.group_of(first.id);
        let is_in_one = self.selected_shapes().all(|shape| widget.contains(&shape.id));
        let is_from_it = self.copied_here
            && self.clipboard.shapes().iter().any(|shape| widget.contains(&shape.id));
        let has_states = widget.len() > 1 && self.diagram.states(&widget).len() > 1;
        (is_in_one && has_states && !is_from_it && !self.copied_whole).then_some(widget)
    }

    fn paste_into(&mut self, widget: &[ObjectId]) {
        let frames = self.selected_shapes().map(|shape| shape.frame);
        let (Some(at), Some(bounds)) = (frames.reduce(Rect::union), self.clipboard.bounds()) else {
            return;
        };
        let under = Rect::from_min_size(at.min, bounds.size());
        let by = at.min - bounds.min + self.room_below(under);
        let copied = self.clipboard.clone();
        let ids = self.change(None, |diagram| {
            let new = diagram.insert(&copied, by);
            diagram.adopt(&new, widget);
            new
        });
        self.select(ids);
        self.camera.glide(|camera| camera.reveal(bounds.translate(by)));
    }

    pub fn duplicate_selection(&mut self) {
        let kept = self.clipboard.clone();
        self.copy_selection();
        if self.selected_shapes().next().is_some() {
            self.paste();
        }
        self.clipboard = kept;
    }

    /// Adds a widget around a point, as one group when it has several shapes.
    pub fn add_widget(&mut self, content: &Diagram, center: Pos2) {
        self.add_around(content, center, content.shapes().len() > 1);
    }

    /// Adds a circuit in its loose pieces.
    pub fn add_pieces(&mut self, content: &Diagram, center: Pos2) {
        self.add_around(content, center, false);
    }

    fn add_around(&mut self, content: &Diagram, center: Pos2, is_one: bool) {
        let Some(bounds) = content.bounds() else { return };
        let corner = center - bounds.size() / 2.0;
        let corner = Pos2::new(Snapping::on_grid(corner.x), Snapping::on_grid(corner.y));
        let place = self.free_place(Rect::from_min_size(corner, bounds.size()), None);
        let mut by = place.min - bounds.min;
        if content.shapes().iter().any(|shape| shape.cube.is_some()) {
            by = corner_of(cell_at(by.to_pos2())).to_vec2();
        }
        let ids = self.change(None, |diagram| {
            let ids = diagram.insert(content, by);
            if is_one {
                diagram.group(&ids);
            }
            ids
        });
        self.select(ids);
        if content.shapes().iter().any(|shape| !shape.looks.is_empty()) {
            // A piece that is put somewhere is there in all its states.
            self.reach = Reach::All;
        }
    }

    /// The same in the middle of the view, or in an empty diagram that was
    /// never seen.
    pub fn use_widget(&mut self, content: &Diagram) {
        self.fits_soon |= self.diagram.shapes().is_empty();
        self.add_widget(content, self.camera.center());
    }

    /// The selected shapes on their own, to keep them as a widget.
    #[must_use]
    pub fn selection_content(&self) -> Diagram {
        let mut content = self.diagram.only(self.selection.ids());
        content.background = Background::default();
        content
    }

    pub fn group_selection(&mut self) {
        if self.can_group() {
            let ids = self.selection.ids().to_vec();
            self.change(None, |diagram| diagram.group(&ids));
        }
    }

    pub fn ungroup_selection(&mut self) {
        let ids = self.selection.ids().to_vec();
        self.change(None, |diagram| diagram.ungroup(&ids));
    }

    /// There are several shapes, and they are not one group already.
    #[must_use]
    pub fn can_group(&self) -> bool {
        let first = self.selected_shapes().next().and_then(|shape| shape.group);
        let is_one = first.is_some() && self.selected_shapes().all(|shape| shape.group == first);
        self.can_connect() && !is_one
    }

    #[must_use]
    pub fn can_ungroup(&self) -> bool {
        self.selected_shapes().any(|shape| shape.group.is_some())
    }
}
