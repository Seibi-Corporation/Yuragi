use egui::{CursorIcon, PointerButton, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, vec2};

use super::super::super::super::data::models::{End, Shape, Side};
use super::super::super::state::{EditorState, Gesture, Grip};
use super::canvas::{follow, object_id, press};
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiIcon, YuragiIcons, YuragiSizes,
};
use crate::core::widgets::YuragiIconView;

/// The outline of the selection, its corners and the dots that connect. Each
/// has its way without dragging: the fields of the panel, and Ctrl and arrows.
pub fn show(ui: &Ui, state: &mut EditorState, panning: bool) {
    let color = YuragiColors::of(ui.ctx()).selection;
    let stroke = Stroke::new(YuragiBorders::THICK, color);
    // Not around what moves: the outline would stay behind.
    let is_playing = state.reel.is_playing;
    let is_still = |shape: &Shape| {
        // What the timeline only makes less visible rests in its place.
        let is_faint = state.stage.presence(shape.id) < 1.0 && !state.stage.is_filmed(shape.id);
        !is_playing && (is_faint || state.stage.moment(shape.id).is_none())
    };
    let still = state.selected_shapes().filter(|shape| is_still(shape));
    for shape in still {
        let frame =
            state.camera.rect_to_screen(state.stage.frame(shape)).expand(YuragiBorders::THICK);
        ui.painter().rect_stroke(frame, 0.0, stroke, StrokeKind::Middle);
    }
    let locked: Vec<_> = state.selected_shapes().filter(|shape| shape.is_locked).collect();
    for shape in locked {
        sign(ui, state.camera.rect_to_screen(shape.frame), YuragiIcons::LOCK);
    }
    if is_playing || panning || state.draft().is_some() || state.stage.is_acting() {
        return;
    }
    // The cubes have always the same size.
    let sized = state.single_shape().filter(|shape| shape.cube.is_none() && !shape.is_locked);
    if let Some(shape) = sized.filter(|shape| is_in_place(state, shape)).cloned() {
        grips(ui, state, &shape);
    }
    let dotted = with_dots(ui, state);
    if let Some(shape) = dotted.filter(|shape| is_in_place(state, shape)) {
        dots(ui, state, &shape);
    }
}

/// A sign at the corner: it does not move, or it is only for who draws.
pub fn sign(ui: &Ui, frame: Rect, icon: YuragiIcon) {
    let colors = YuragiColors::of(ui.ctx());
    let place = Rect::from_center_size(frame.right_top(), Vec2::splat(YuragiSizes::ICON_LARGE));
    ui.painter().circle_filled(place.center(), place.width() / 2.0, colors.selection);
    let inside = Rect::from_center_size(place.center(), place.size() * 0.5);
    YuragiIconView::paint(ui.painter(), icon, inside, colors.surface);
}

/// The timeline does not have it somewhere else now.
fn is_in_place(state: &EditorState, shape: &Shape) -> bool {
    !state.stage.is_filmed(shape.id)
}

fn grips(ui: &Ui, state: &mut EditorState, shape: &Shape) {
    let colors = YuragiColors::of(ui.ctx());
    let frame = state.camera.rect_to_screen(state.stage.frame(shape));
    for grip in Grip::EDGES.into_iter().chain(Grip::CORNERS) {
        let is_corner = grip.x != 0 && grip.y != 0;
        let across = if grip.x == 0 { frame.width() } else { YuragiCanvas::EDGE_HIT };
        let down = if grip.y == 0 { frame.height() } else { YuragiCanvas::EDGE_HIT };
        let area =
            if is_corner { Vec2::splat(YuragiCanvas::HANDLE_HIT) } else { vec2(across, down) };
        let place = grip.position(frame);
        let sense = Sense::drag() - Sense::FOCUSABLE;
        let id = object_id(shape.id).with(grip);
        let response = ui.interact(Rect::from_center_size(place, area), id, sense);
        if response.hovered() || response.dragged() {
            ui.set_cursor_icon(cursor(grip));
        }
        if response.drag_started_by(PointerButton::Primary)
            && let Some(start) = press(ui, state)
        {
            state.start_resize(shape.id, grip, start);
        }
        follow(ui, &response, state);
        if is_corner {
            let square = Rect::from_center_size(place, Vec2::splat(YuragiCanvas::HANDLE));
            let stroke = Stroke::new(YuragiBorders::THICK, colors.selection);
            ui.painter().rect(square, 2.0, colors.surface, stroke, StrokeKind::Middle);
        }
    }
}

const fn cursor(grip: Grip) -> CursorIcon {
    match (grip.x, grip.y) {
        (0, _) => CursorIcon::ResizeVertical,
        (_, 0) => CursorIcon::ResizeHorizontal,
        (-1, -1) | (1, 1) => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    }
}

/// The shape that shows its dots: the one under the pointer, or the selected.
fn with_dots(ui: &Ui, state: &mut EditorState) -> Option<Shape> {
    // While the button is down it stays the same: a quick drag leaves the shape
    // before the connector begins.
    if !ui.input(|input| input.pointer.any_down() || input.pointer.any_released()) {
        state.dots = under_pointer(ui, state)
            .or_else(|| state.single_shape().filter(|shape| !shape.kind.is_lane()))
            .map(|one| one.id);
    }
    let is_free = matches!(state.gesture(), None | Some(Gesture::Connect { .. }));
    let is_single = state.selection().ids().len() < 2;
    state.dots.filter(|_| is_free && is_single).and_then(|id| state.diagram().shape(id)).cloned()
}

fn under_pointer<'a>(ui: &Ui, state: &'a EditorState) -> Option<&'a Shape> {
    let place = ui.input(|input| input.pointer.hover_pos())?;
    let reach = YuragiCanvas::DOT_DISTANCE + YuragiCanvas::HANDLE_HIT / 2.0;
    // The selected one wins, so its dots do not jump to a neighbor.
    let shapes = state.diagram().shapes().iter().rev().map(AsRef::as_ref);
    let mut near = state.single_shape().into_iter().chain(shapes);
    near.find(|shape| {
        !shape.kind.is_lane()
            && state.camera.rect_to_screen(shape.frame).expand(reach).contains(place)
    })
}

fn dots(ui: &Ui, state: &mut EditorState, shape: &Shape) {
    let colors = YuragiColors::of(ui.ctx());
    let frame = state.camera.rect_to_screen(state.stage.frame(shape));
    if !shape.pins.is_empty() {
        pins(ui, state, shape, frame);
        return;
    }
    for side in Side::ALL {
        let place: Pos2 = side.middle(frame) + side.direction() * YuragiCanvas::DOT_DISTANCE;
        let area = Rect::from_center_size(place, Vec2::splat(YuragiCanvas::HANDLE_HIT));
        let sense = Sense::click_and_drag() - Sense::FOCUSABLE;
        // Not the number of the side alone: the grips count from there too.
        let id =
            object_id(shape.id).with(("dot", side.direction().x as i8, side.direction().y as i8));
        let response = ui.interact(area, id, sense);
        if response.clicked() {
            state.add_neighbor(shape.id, side);
        }
        if response.drag_started_by(PointerButton::Primary)
            && let Some(place) = press(ui, state)
        {
            state.start_connector(shape.id, place);
        }
        follow(ui, &response, state);
        let is_active = response.hovered() || response.dragged();
        let fill = if is_active { colors.selection } else { colors.surface };
        if is_active {
            ui.set_cursor_icon(CursorIcon::Crosshair);
        }
        let stroke = Stroke::new(YuragiBorders::THICK, colors.selection);
        ui.painter().circle(place, YuragiCanvas::DOT, fill, stroke);
    }
}

/// The pins take the place of the dots: a drag from one joins it to another.
fn pins(ui: &Ui, state: &mut EditorState, shape: &Shape, frame: Rect) {
    let colors = YuragiColors::of(ui.ctx());
    for pin in &shape.pins {
        let place = pin.place(frame);
        let area = Rect::from_center_size(place, Vec2::splat(YuragiCanvas::HANDLE_HIT));
        let id = object_id(shape.id).with(("pin", pin.id));
        let response = ui.interact(area, id, Sense::drag() - Sense::FOCUSABLE);
        if response.drag_started_by(PointerButton::Primary)
            && let Some(start) = press(ui, state)
        {
            state.start_connector(End { shape: shape.id, pin: Some(pin.id) }, start);
        }
        follow(ui, &response, state);
        if response.hovered() || response.dragged() {
            ui.set_cursor_icon(CursorIcon::Crosshair);
        }
        let stroke = Stroke::new(YuragiBorders::THICK, colors.selection);
        let fill = if response.hovered() { colors.selection } else { colors.surface };
        ui.painter().circle(place, YuragiCanvas::DOT, fill, stroke);
    }
}
