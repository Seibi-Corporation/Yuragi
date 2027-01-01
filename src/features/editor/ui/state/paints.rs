//! The own colors of the figures, and turning them around.

use egui::{Pos2, Rect, Vec2, pos2};

use super::super::super::data::models::{Contour, Knot, ObjectId, Paint, Shape, ShapeKind};
use super::super::super::data::services::{DrawingMaker, SvgWriter, seen_paint};
use super::{Change, EditorState};
use crate::core::theme::YuragiTheme;

/// Ways to turn figures without bending them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turning {
    /// As in a mirror at its side.
    Across,
    /// As in a mirror under it.
    Down,
    /// As the clock goes.
    Right,
}

impl Turning {
    pub const ALL: [Self; 3] = [Self::Across, Self::Down, Self::Right];

    const fn way(self, Vec2 { x, y }: Vec2) -> Vec2 {
        match self {
            Self::Across => Vec2 { x: -x, y },
            Self::Down => Vec2 { x, y: -y },
            Self::Right => Vec2 { x: -y, y: x },
        }
    }
}

impl EditorState {
    /// Every selected thing is a figure that can have colors of its own.
    #[must_use]
    pub fn can_paint(&self) -> bool {
        let can = |shape: &Shape| SvgWriter::can_write(shape) && !shape.is_locked;
        self.selected_shapes().next().is_some() && self.selected_shapes().all(can)
    }

    /// The colors of the first one, and if they are its own.
    #[must_use]
    pub fn paint_seen(&self, theme: YuragiTheme) -> Option<(Paint, bool)> {
        let shape = self.selected_shapes().next()?;
        let paint = shape.drawing.as_ref().and_then(|drawing| drawing.paint());
        let is_own = paint.is_some_and(|paint| !paint.follows_palette);
        Some((seen_paint(shape, theme), is_own))
    }

    /// Changes the colors of the selected figures. The ones with colors of the
    /// palette keep them as they are seen now.
    pub fn repaint(&mut self, theme: YuragiTheme, edit: impl Fn(&mut Paint)) {
        if !self.can_paint() {
            return;
        }
        let ids = self.selection.ids().to_vec();
        self.change(Some(Change::Paint), |diagram| {
            for id in ids {
                let Some(shape) = diagram.shape_mut(id) else { continue };
                let mut paint = seen_paint(shape, theme);
                edit(&mut paint);
                let Some(contours) = DrawingMaker::contours(shape) else { continue };
                let drawing = match &shape.drawing {
                    Some(drawing) => drawing.painted(Some(paint)),
                    None => match DrawingMaker::fit(&contours, Some(paint)) {
                        Some((drawing, _)) => drawing,
                        None => continue,
                    },
                };
                shape.kind = ShapeKind::Drawing;
                shape.drawing = Some(drawing);
            }
        });
    }

    /// Turns the selected figures around the middle of all of them.
    pub fn turn(&mut self, turning: Turning) {
        if !self.can_paint() {
            return;
        }
        let frames = self.selected_shapes().map(|shape| shape.frame);
        let Some(center) = frames.reduce(Rect::union).map(|all| all.center()) else { return };
        let ids = self.selection.ids().to_vec();
        let before = self.diagram.clone();
        for id in ids {
            self.turn_one(id, center, turning);
        }
        if self.diagram != before {
            self.history.record(before, None);
        }
    }

    fn turn_one(&mut self, id: ObjectId, center: Pos2, turning: Turning) {
        let Some(contours) = self.contours(id) else { return };
        let place = |[x, y]: [f32; 2]| center + turning.way(pos2(x, y) - center);
        let handle = |[x, y]: [f32; 2]| turning.way(Vec2 { x, y });
        let turned: Vec<_> = contours
            .iter()
            .map(|contour| Contour {
                is_closed: contour.is_closed,
                knots: contour
                    .knots
                    .iter()
                    .map(|one| Knot::new(place(one.at), handle(one.before), handle(one.after)))
                    .collect(),
            })
            .collect();
        let paint = self.diagram.shape(id).and_then(|shape| shape.drawing.as_ref()?.paint());
        // The color goes from side to side with the figure.
        let paint = paint.map(|paint| {
            let fade = paint.fade.map(|mut fade| {
                fade.degrees =
                    turning.way(Vec2::angled(fade.degrees.to_radians())).angle().to_degrees();
                fade.round = fade.round.map(|middle| {
                    let half = Vec2::splat(0.5);
                    (half + turning.way(Vec2::from(middle) - half)).into()
                });
                fade
            });
            Paint { fade, ..paint }
        });
        self.set_contours(id, &turned, paint);
    }
}
