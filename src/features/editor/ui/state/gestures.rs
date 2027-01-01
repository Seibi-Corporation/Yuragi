//! What a person does by dragging. The diagram changes while they drag, and it
//! all counts as one step.

use egui::{Pos2, Rect, Vec2, vec2};

use super::super::super::data::models::{
    Chip, Contour, Cube, Diagram, End, ObjectId, Shape, ShapeKind, StoryKind, Tech,
};
use super::super::super::data::services::{Ideas, Pools, Snapping, to_cells};
use super::{EditorState, KnotId, KnotPart};
use crate::core::theme::YuragiCanvas;

/// The corner or edge that is dragged: -1, 0 or 1 across and down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Grip {
    pub x: i8,
    pub y: i8,
}

impl Grip {
    pub const CORNERS: [Self; 4] =
        [Self { x: -1, y: -1 }, Self { x: 1, y: -1 }, Self { x: 1, y: 1 }, Self { x: -1, y: 1 }];
    pub const EDGES: [Self; 4] =
        [Self { x: 0, y: -1 }, Self { x: 1, y: 0 }, Self { x: 0, y: 1 }, Self { x: -1, y: 0 }];

    /// Where it is on a frame.
    #[must_use]
    pub fn position(self, frame: Rect) -> Pos2 {
        frame.center() + vec2(self.x.into(), self.y.into()) * frame.size() / 2.0
    }
}

/// What comes from the panel.
#[derive(Debug, Clone, PartialEq)]
pub enum NewObject {
    Shape(ShapeKind),
    /// With words from the start, and as large as they need.
    Filled(ShapeKind, &'static str),
    Widget(Diagram),
    /// The same, but loose: each one goes where the person takes it.
    Pieces(Diagram),
    Chip(Chip),
    Cube(Cube),
    Story(StoryKind),
    Tech(Tech),
}

/// A drag that has not ended.
#[derive(Debug, Clone, PartialEq)]
pub enum Gesture {
    Move {
        start: Pos2,
        frames: Vec<(ObjectId, Rect)>,
    },
    Resize {
        id: ObjectId,
        grip: Grip,
        start: Pos2,
        frame: Rect,
    },
    /// The same, as something soft.
    Stretch {
        start: Pos2,
        pointer: Pos2,
        frames: Vec<(ObjectId, Rect)>,
    },
    /// A connector that still looks for its end.
    Connect {
        from: End,
        pointer: Pos2,
    },
    /// A box that selects what it touches, besides what was selected.
    Marquee {
        start: Pos2,
        pointer: Pos2,
        kept: Vec<ObjectId>,
    },
    /// A point of a drawing, or one of its handles.
    Knot {
        id: ObjectId,
        which: KnotId,
        part: KnotPart,
        start: Pos2,
        /// How they were when it began.
        contours: Vec<Contour>,
    },
    /// A shape on its way from the panel.
    New(NewObject),
}

impl EditorState {
    pub fn start_move(&mut self, start: Pos2) {
        let ids = self.that_move_with(self.selection.ids());
        let all = ids.iter().filter_map(|id| self.diagram.shape(*id));
        let free = all.filter(|shape| !self.diagram.is_locked(shape.id));
        let frames: Vec<_> = free.map(|shape| (shape.id, shape.frame)).collect();
        let ids: Vec<_> = frames.iter().map(|(id, _)| *id).collect();
        self.start(Gesture::Move { start, frames });
        self.stage.carry(ids);
    }

    pub fn start_resize(&mut self, id: ObjectId, grip: Grip, start: Pos2) {
        let shape = self.diagram.shape(id).filter(|_| !self.diagram.is_locked(id));
        if let Some(frame) = shape.map(|shape| shape.frame) {
            self.start(Gesture::Resize { id, grip, start, frame });
        }
    }

    pub fn start_connector(&mut self, from: impl Into<End>, pointer: Pos2) {
        self.start(Gesture::Connect { from: from.into(), pointer });
    }

    pub fn start_marquee(&mut self, start: Pos2, keep: bool) {
        let kept = if keep { self.selection.ids().to_vec() } else { Vec::new() };
        self.start(Gesture::Marquee { start, pointer: start, kept });
    }

    pub fn start_new(&mut self, object: NewObject) {
        self.start(Gesture::New(object));
    }

    pub(super) fn start(&mut self, gesture: Gesture) {
        self.history.close_step();
        self.before_gesture = Some(self.diagram.clone());
        self.gesture = Some(gesture);
    }

    /// Follows the pointer. `free` turns off the guides and the grid, and
    /// `even` keeps the proportion of a shape.
    pub fn drag_to(&mut self, pointer: Pos2, free: bool, even: bool) {
        match self.gesture.clone() {
            Some(Gesture::Move { start, frames }) => {
                self.move_frames(pointer - start, &frames, free);
                if pointer != start {
                    self.stage.drag(&frames);
                    self.stage.pull_to(pointer);
                }
            }
            Some(Gesture::Resize { id, grip, start, frame }) => {
                // A photo and a formula keep their proportion unless they are
                // asked not to.
                let keeps = |shape: &Shape| shape.picture.is_some() || shape.is_math();
                let even = even != self.diagram.shape(id).is_some_and(keeps);
                let resized = resize(frame, grip, pointer - start, free, even);
                self.resize_to(id, resized);
            }
            Some(Gesture::Connect { from, .. }) => {
                self.gesture = Some(Gesture::Connect { from, pointer });
            }
            Some(Gesture::Stretch { start, frames, .. }) => {
                self.stretch_to(start, pointer, &frames);
            }
            Some(Gesture::Marquee { start, kept, .. }) => self.select_box(start, pointer, kept),
            Some(Gesture::Knot { .. }) => self.drag_knot(pointer, free),
            Some(Gesture::New(_)) | None => {}
        }
    }

    fn move_frames(&mut self, by: Vec2, frames: &[(ObjectId, Rect)], free: bool) {
        let Some(moving) = frames.iter().map(|(_, frame)| *frame).reduce(Rect::union) else {
            return;
        };
        let reach = YuragiCanvas::SNAP_REACH / self.camera.zoom();
        if let Some(by) = self.by_cells(frames, by) {
            for (id, frame) in frames {
                if let Some(shape) = self.diagram.shape_mut(*id) {
                    shape.frame = frame.translate(by);
                }
            }
            return;
        }
        let snapping = if free {
            Snapping::default()
        } else {
            Snapping::of(moving.translate(by), &self.other_frames(), reach)
        };
        for (id, frame) in frames {
            if let Some(shape) = self.diagram.shape_mut(*id) {
                shape.frame = frame.translate(by + snapping.offset);
            }
        }
        self.guides = snapping.guides;
    }

    fn select_box(&mut self, start: Pos2, pointer: Pos2, kept: Vec<ObjectId>) {
        let area = Rect::from_two_pos(start, pointer);
        let diagram = &self.diagram;
        let touched = diagram
            .shapes()
            .iter()
            .filter(|shape| area.intersects(shape.frame) && !diagram.is_out_of_reach(shape));
        let mut ids: Vec<_> = Vec::new();
        for id in touched.flat_map(|shape| self.diagram.group_of(shape.id)) {
            if !kept.contains(&id) && !ids.contains(&id) {
                ids.push(id);
            }
        }
        self.selection.set(kept.iter().copied().chain(ids));
        self.gesture = Some(Gesture::Marquee { start, pointer, kept });
    }

    /// The drag ended here. `target` is the shape under the pointer.
    pub fn finish_gesture(&mut self, pointer: Pos2, target: Option<ObjectId>) {
        let gesture = self.gesture.take();
        self.stage.land();
        self.stage.let_go();
        self.guides.clear();
        // Before the step is kept: where it lands is part of it.
        if let Some(Gesture::Stretch { frames, .. }) = &gesture {
            self.finish_stretch(frames);
        }
        if matches!(gesture, Some(Gesture::Move { .. })) {
            self.drop_idea(pointer);
        }
        if let Some(before) = &self.before_gesture {
            Ideas::arrange(&mut self.diagram);
            Pools::settle(before, &mut self.diagram);
            self.diagram.carry_states(before, self.reach);
            to_cells(&mut self.diagram);
            self.diagram.settle(before, self.layer());
        }
        if let Some(before) = self.before_gesture.take()
            && before != self.diagram
        {
            self.history.record(before, None);
        }
        match gesture {
            Some(Gesture::Connect { from, .. }) => self.finish_connector(from, pointer, target),
            Some(Gesture::New(object)) => self.add_new(&object, pointer),
            _ => {}
        }
    }

    pub fn add_new(&mut self, object: &NewObject, center: Pos2) {
        match object {
            NewObject::Shape(kind) => {
                self.add_shape(*kind, center);
            }
            NewObject::Filled(kind, words) => {
                let words = (*words).to_owned();
                self.add_filled(*kind, words, center);
            }
            NewObject::Widget(content) => self.add_widget(content, center),
            NewObject::Pieces(content) => self.add_pieces(content, center),
            NewObject::Chip(chip) => {
                self.add_chip(*chip, center);
            }
            NewObject::Cube(cube) => {
                self.add_cube(*cube, center);
            }
            NewObject::Tech(tech) => {
                self.add_tech(tech.clone(), center);
            }
            NewObject::Story(kind) => {
                self.add_story(*kind, center);
            }
        }
    }

    /// Leaves everything as it was before the drag.
    pub fn cancel_gesture(&mut self) {
        self.gesture = None;
        self.stage.let_go();
        self.guides.clear();
        if let Some(before) = self.before_gesture.take() {
            self.diagram = before;
        }
    }
}

fn resize(frame: Rect, grip: Grip, by: Vec2, free: bool, even: bool) -> Rect {
    let place = |value: f32| if free { value } else { Snapping::on_grid(value) };
    let least = YuragiCanvas::SHAPE_MIN;
    let mut resized = frame;
    match grip.x {
        -1 => resized.min.x = place(frame.min.x + by.x).min(frame.max.x - least),
        1 => resized.max.x = place(frame.max.x + by.x).max(frame.min.x + least),
        _ => {}
    }
    match grip.y {
        -1 => resized.min.y = place(frame.min.y + by.y).min(frame.max.y - least),
        1 => resized.max.y = place(frame.max.y + by.y).max(frame.min.y + least),
        _ => {}
    }
    if even && grip.x != 0 && grip.y != 0 {
        let scale = (resized.size() / frame.size()).max_elem();
        let size = frame.size() * scale;
        let fixed = Grip { x: -grip.x, y: -grip.y }.position(frame);
        resized = Rect::from_two_pos(fixed, fixed + vec2(grip.x.into(), grip.y.into()) * size);
    }
    resized
}
