use egui::{EventFilter, Key, PointerButton, Response, Role, Sense, Ui, WidgetInfo};

use super::super::super::data::models::Shape;
use super::super::state::{Camera, EditorState};
use super::canvas::{follow, object_id, press};
use super::canvas_text::paint_text;
use super::editor_names::shape_name;
use super::shape_painter::ShapePainter;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiCanvas, YuragiTheme};

/// Draws the shapes and lets them be chosen, moved and written on. Returns the
/// one with the keyboard.
pub fn show(
    ui: &Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    panning: bool,
) -> Option<Response> {
    let mut focused = None;
    let shapes = state.diagram().shapes().to_vec();
    for shape in &shapes {
        let frame = state.camera.rect_to_screen(shape.frame);
        let response = ui.interact(frame, object_id(shape.id), Sense::click_and_drag());
        let name = shape_name(shape, texts);
        let is_selected = state.selection().contains(shape.id);
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_selected, &name));
        if !panning {
            answer(ui, &response, shape, state);
        }
        paint(ui, shape, state);
        if response.has_focus() {
            focused = Some(response);
        }
    }
    focused
}

fn paint(ui: &Ui, shape: &Shape, state: &EditorState) {
    // The answer of this frame may have moved it, or taken it away.
    let Some(shape) = state.diagram().shape(shape.id) else { return };
    let has_words = state.draft().is_none_or(|draft| draft.id != shape.id);
    paint_shape(ui, shape, &state.camera, has_words);
}

/// A shape where the camera sees it.
pub fn paint_shape(ui: &Ui, shape: &Shape, camera: &Camera, has_words: bool) {
    let zoom = camera.zoom();
    let frame = camera.rect_to_screen(shape.frame);
    let colors = shape.swatch.colors(YuragiTheme::current(ui.ctx()));
    let outline = YuragiCanvas::OUTLINE * zoom.max(0.5);
    ShapePainter::paint(ui.painter(), shape.kind, frame, colors, outline, zoom, shape.level);
    if has_words {
        paint_text(ui, shape, frame, zoom);
    }
}

fn answer(ui: &Ui, response: &Response, shape: &Shape, state: &mut EditorState) {
    if response.gained_focus() {
        state.camera.reveal(shape.frame);
    }
    if response.has_focus() {
        // The arrows move the shape instead of the focus.
        let filter =
            EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
    }
    let (add, by_enter) = ui.input(|input| {
        let modifiers = input.modifiers;
        (modifiers.shift || modifiers.command, input.key_pressed(Key::Enter))
    });
    if response.double_clicked() {
        state.start_text(shape.id, None);
    } else if response.clicked() {
        let is_only_one = state.selection().single() == Some(shape.id);
        if add {
            state.toggle_selected(shape.id);
        } else if is_only_one && by_enter && response.has_focus() {
            state.start_text(shape.id, None);
        } else {
            state.choose(shape.id);
        }
    }
    if response.drag_started_by(PointerButton::Primary)
        && let Some(start) = press(ui, state)
    {
        if !state.selection().contains(shape.id) {
            state.choose(shape.id);
        }
        state.start_move(start);
    }
    follow(ui, response, state);
}
