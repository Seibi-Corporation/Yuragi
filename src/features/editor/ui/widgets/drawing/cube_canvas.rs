use egui::{Color32, CursorIcon, Id, PointerButton, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use super::super::super::super::data::models::{Cube, Shape, ShapeKind};
use super::super::super::super::data::services::{cell_at, corner_of};
use super::super::super::state::{CubeBrush, EditorState};
use super::super::painters::moving_shape::paint_in;
use crate::core::theme::{YuragiBorders, YuragiCanvas, YuragiColors, YuragiSwatch};

/// The brush of the blocks: it puts one in each cell where it goes.
pub fn show(ui: &Ui, state: &mut EditorState) {
    let Some(brush) = state.cube_brush() else { return };
    // Over the blocks that are there, or they would take the button.
    let sense = Sense::click_and_drag() - Sense::FOCUSABLE;
    let canvas = ui.interact(state.camera.view(), Id::unique("yuragi_cube_brush"), sense);
    ui.set_cursor_icon(CursorIcon::Crosshair);
    let place = ui.input(|input| input.pointer.latest_pos());
    let Some(place) = place.filter(|place| state.camera.view().contains(*place)) else { return };
    if !canvas.hovered() && !canvas.dragged() {
        return;
    }
    let is_down = canvas.is_pointer_button_down_on()
        && ui.input(|input| input.pointer.button_down(PointerButton::Primary));
    let here = state.camera.to_diagram(place);
    if is_down {
        // A fast hand jumps over cells: the ones in between are done too.
        let (is_first, step) =
            ui.input(|input| (input.pointer.primary_pressed(), input.pointer.delta()));
        let step = if is_first { Vec2::ZERO } else { step / state.camera.zoom() };
        let parts = (step.length() / (YuragiCanvas::CUBE / 2.0)).ceil().max(1.0) as u16;
        for part in 0..parts {
            state.stroke(here - step * (f32::from(part) / f32::from(parts)));
        }
    }
    if canvas.drag_stopped() || canvas.clicked() {
        state.end_stroke();
    }
    let corner = corner_of(cell_at(here - Cube::size() / 2.0));
    let frame = Rect::from_min_size(corner, Cube::size());
    let frame = state.camera.rect_to_screen(frame);
    if let CubeBrush::Put(cube) = brush
        && !is_down
    {
        let mut painter = ui.painter().clone();
        painter.multiply_opacity(YuragiCanvas::STALE);
        paint_in(&painter, &sample(cube, frame), frame, state.camera.zoom(), false);
    }
    let colors = YuragiColors::of(ui.ctx());
    let under = Stroke::new(YuragiBorders::THICK * 2.0, colors.surface);
    ui.painter().rect(frame, 0.0, Color32::TRANSPARENT, under, StrokeKind::Middle);
    let line = Stroke::new(YuragiBorders::THICK, colors.selection);
    ui.painter().rect(frame, 0.0, Color32::TRANSPARENT, line, StrokeKind::Middle);
}

/// One that is in no diagram. What is on by itself is seen on.
pub fn sample(cube: Cube, frame: Rect) -> Shape {
    let mut shape = Shape::sample(ShapeKind::Cube, frame, YuragiSwatch::Paper);
    shape.cube = Some(cube);
    shape.level = if cube.is_lit() { Shape::FULL } else { 0.0 };
    shape
}
