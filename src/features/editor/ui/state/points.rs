//! A figure pulled by its points, and the pen that draws a new one.

use egui::{Pos2, Vec2};

use super::super::super::data::models::{Contour, Knot, ObjectId, Paint, ShapeKind};
use super::super::super::data::services::{Combining, DrawingMaker, Snapping};
use super::{Change, EditorState, Gesture};
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

/// One point of a drawing: the number of its contour, and its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KnotId {
    pub contour: usize,
    pub knot: usize,
}

/// What is pulled: the point, or one of the handles that bend it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KnotPart {
    At,
    Before,
    After,
}

/// The shape that shows its points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointsEditing {
    pub id: ObjectId,
    pub chosen: Option<KnotId>,
}

impl EditorState {
    /// Shows the points of a figure, which becomes a drawing.
    pub fn edit_points(&mut self, id: ObjectId) {
        let Some(shape) = self.diagram.shape(id).filter(|_| !self.diagram.is_locked(id)) else {
            return;
        };
        if shape.is_math() {
            // Its points say what its text says.
            return;
        }
        if shape.kind != ShapeKind::Drawing {
            let Some(contours) = DrawingMaker::contours(shape) else { return };
            let before = self.diagram.clone();
            self.set_contours(id, &contours, None);
            self.history.record(before, None);
        }
        self.select([id]);
        self.points = Some(PointsEditing { id, chosen: None });
    }

    pub fn stop_points(&mut self) {
        self.points = None;
    }

    /// Only while its shape is the selected one.
    #[must_use]
    pub fn points(&self) -> Option<PointsEditing> {
        self.points.filter(|points| self.selection.single() == Some(points.id))
    }

    pub const fn choose_knot(&mut self, chosen: Option<KnotId>) {
        if let Some(points) = &mut self.points {
            points.chosen = chosen;
        }
    }

    /// Its contours, in the diagram.
    #[must_use]
    pub fn contours(&self, id: ObjectId) -> Option<Vec<Contour>> {
        self.diagram.shape(id).and_then(DrawingMaker::contours)
    }

    fn paint_of(&self, id: ObjectId) -> Option<Paint> {
        self.diagram.shape(id)?.drawing.as_ref()?.paint()
    }

    /// The frame follows the points. No step is kept here.
    pub(super) fn set_contours(
        &mut self,
        id: ObjectId,
        contours: &[Contour],
        paint: Option<Paint>,
    ) {
        if let Some((drawing, frame)) = DrawingMaker::fit(contours, paint)
            && let Some(shape) = self.diagram.shape_mut(id)
        {
            shape.kind = ShapeKind::Drawing;
            shape.drawing = Some(drawing);
            shape.frame = frame;
        }
    }

    /// Changes the contours in one step.
    fn change_contours(
        &mut self,
        id: ObjectId,
        change: Option<Change>,
        edit: impl FnOnce(&mut Vec<Contour>),
    ) {
        let Some(mut contours) = self.contours(id) else { return };
        let (paint, before) = (self.paint_of(id), self.diagram.clone());
        edit(&mut contours);
        self.set_contours(id, &contours, paint);
        if self.diagram != before {
            self.history.record(before, change);
        }
    }

    pub fn start_knot(&mut self, which: KnotId, part: KnotPart, start: Pos2) {
        let Some(PointsEditing { id, .. }) = self.points() else { return };
        let Some(contours) = self.contours(id) else { return };
        self.choose_knot(Some(which));
        self.start(Gesture::Knot { id, which, part, start, contours });
    }

    pub(super) fn drag_knot(&mut self, pointer: Pos2, free: bool) {
        let Some(Gesture::Knot { id, which, part, start, contours }) = &self.gesture else {
            return;
        };
        let (id, mut contours) = (*id, contours.clone());
        if let Some(knot) = knot_mut(&mut contours, *which) {
            pull(knot, *part, pointer - *start, free);
        }
        self.set_contours(id, &contours, self.paint_of(id));
    }

    /// Moves a point or a handle a little, as the arrow keys do.
    pub fn nudge_knot(&mut self, which: KnotId, part: KnotPart, by: Vec2) {
        let Some(PointsEditing { id, .. }) = self.points() else { return };
        self.change_contours(id, Some(Change::Knot(id, which)), |contours| {
            if let Some(knot) = knot_mut(contours, which) {
                pull(knot, part, by, true);
            }
        });
    }

    /// Adds a point in the middle of the stretch that starts there, and the
    /// line stays as it was.
    pub fn split_stretch(&mut self, which: KnotId) {
        let Some(PointsEditing { id, .. }) = self.points() else { return };
        let new = KnotId { knot: which.knot + 1, ..which };
        self.change_contours(id, None, |contours| {
            let Some(contour) = contours.get_mut(which.contour) else { return };
            let count = contour.knots.len();
            let next = (which.knot + 1) % count.max(1);
            let ends = (contour.knots.get(which.knot), contour.knots.get(next));
            let (Some(from), Some(to)) = ends else { return };
            let (from, middle, to) = halves(*from, *to);
            contour.knots[which.knot] = from;
            contour.knots[next] = to;
            contour.knots.insert(new.knot, middle);
        });
        self.choose_knot(Some(new));
    }

    /// Takes a point out. Without enough of them the figure goes too.
    pub fn remove_knot(&mut self, which: KnotId) {
        let Some(PointsEditing { id, .. }) = self.points() else { return };
        let mut is_empty = false;
        self.change_contours(id, None, |contours| {
            if let Some(contour) = contours.get_mut(which.contour)
                && which.knot < contour.knots.len()
            {
                contour.knots.remove(which.knot);
            }
            let least = |contour: &Contour| if contour.is_closed { 3 } else { 2 };
            let mut left = contours.clone();
            left.retain(|contour| contour.knots.len() >= least(contour));
            is_empty = left.is_empty();
            if !is_empty {
                *contours = left;
            }
        });
        if is_empty {
            self.undo();
            self.points = None;
            self.delete_selection();
        } else {
            self.choose_knot(None);
        }
    }

    /// From a corner to a curve, and back.
    pub fn toggle_bend(&mut self, which: KnotId) {
        let Some(PointsEditing { id, .. }) = self.points() else { return };
        self.change_contours(id, None, |contours| {
            let Some(contour) = contours.get_mut(which.contour) else { return };
            let count = contour.knots.len();
            let place = |index: usize| contour.knots.get(index % count.max(1)).map(Knot::place);
            let ends = (place(which.knot + count - 1), place(which.knot + 1));
            let Some(knot) = contour.knots.get(which.knot).copied() else { return };
            let bent = match ends {
                (Some(last), Some(next)) if !knot.is_bent() => {
                    let way = (next - last).normalized() / f32::from(3_u8);
                    let far = |other: Pos2| way * other.distance(knot.place());
                    Knot::new(knot.place(), -far(last), far(next))
                }
                _ => Knot::corner(knot.place()),
            };
            contour.knots[which.knot] = bent;
        });
    }

    /// There are several figures to put together.
    #[must_use]
    pub fn can_combine(&self) -> bool {
        self.selected_shapes().nth(1).is_some()
            && self
                .selected_shapes()
                .all(|shape| shape.kind.has_points() && shape.picture.is_none() && !shape.is_locked)
    }

    /// Makes one figure of the selected ones. The one below keeps its look and
    /// what it does. Says if something was left.
    pub fn combine(&mut self, combining: Combining) -> bool {
        if !self.can_combine() {
            return false;
        }
        let shapes = self.diagram.shapes().iter().map(|shape| shape.id);
        let ids: Vec<_> = shapes.filter(|id| self.selection.contains(*id)).collect();
        let figures: Vec<_> = ids.iter().filter_map(|id| self.contours(*id)).collect();
        let contours = combining.of(&figures);
        let Some((first, rest)) = ids.split_first().filter(|_| !contours.is_empty()) else {
            return false;
        };
        let (paint, before) = (self.paint_of(*first), self.diagram.clone());
        self.set_contours(*first, &contours, paint);
        self.diagram.remove(rest);
        self.history.record(before, None);
        self.select([*first]);
        true
    }

    /// Adds a drawing with these contours and selects it.
    pub fn add_drawing(&mut self, contours: &[Contour]) -> Option<ObjectId> {
        let (drawing, frame) = DrawingMaker::fit(contours, None)?;
        let id = self.change(None, |diagram| {
            let id = diagram.add(ShapeKind::Drawing, frame, YuragiSwatch::default());
            if let Some(shape) = diagram.shape_mut(id) {
                shape.drawing = Some(drawing);
            }
            id
        });
        self.select([id]);
        Some(id)
    }
}

fn knot_mut(contours: &mut [Contour], which: KnotId) -> Option<&mut Knot> {
    contours.get_mut(which.contour)?.knots.get_mut(which.knot)
}

fn pull(knot: &mut Knot, part: KnotPart, by: Vec2, free: bool) {
    match part {
        KnotPart::At => {
            let mut place = knot.place() + by;
            if !free {
                place = Pos2::new(Snapping::on_grid(place.x), Snapping::on_grid(place.y));
            }
            knot.at = place.into();
        }
        KnotPart::Before => (knot.before, knot.after) = pulled(knot.before, knot.after, by),
        KnotPart::After => (knot.after, knot.before) = pulled(knot.after, knot.before, by),
    }
}

/// The handle that is pulled, and the other one: when both made one line they
/// still do.
fn pulled(handle: [f32; 2], other: [f32; 2], by: Vec2) -> ([f32; 2], [f32; 2]) {
    let (was, far) = (Vec2::from(handle), Vec2::from(other));
    let now = was + by;
    let cross = was.x * far.y - was.y * far.x;
    let is_line = was.dot(far) < 0.0
        && cross.abs() <= was.length() * far.length() * YuragiCanvas::HANDLES_LINE;
    let far = if is_line { now.normalized() * -far.length() } else { far };
    (now.into(), far.into())
}

/// Cuts a stretch in its middle without changing its line.
fn halves(from: Knot, to: Knot) -> (Knot, Knot, Knot) {
    let (start, end) = (from.place(), to.place());
    if from.after == [0.0, 0.0] && to.before == [0.0, 0.0] {
        return (from, Knot::corner(start.lerp(end, 0.5)), to);
    }
    let (leave, arrive) = (start + from.after.into(), end + to.before.into());
    let top = leave.lerp(arrive, 0.5);
    let (first, last) = (start.lerp(leave, 0.5), arrive.lerp(end, 0.5));
    let (before, after) = (first.lerp(top, 0.5), top.lerp(last, 0.5));
    let middle = before.lerp(after, 0.5);
    (
        Knot { after: (first - start).into(), ..from },
        Knot::new(middle, before - middle, after - middle),
        Knot { before: (last - end).into(), ..to },
    )
}
