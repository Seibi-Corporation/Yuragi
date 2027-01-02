use egui::{EventFilter, Key, PointerButton, Rect, Response, Role, Sense, Ui, WidgetInfo};

use super::super::super::super::data::models::Shape;
use super::super::super::super::data::services::Pools;
use super::super::super::state::{EditorState, Held};
use super::super::names::editor_names::shape_name;
use super::super::painters::moving_shape::{paint_leaving, paint_moving};
use super::canvas::{follow, object_id, open_menu, press};
use super::canvas_handles::sign;
use super::idea_keys;
use super::in_view::InView;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiIcons, YuragiSpacing};

/// Draws the shapes and lets them be chosen, moved and written on. Returns the
/// one with the keyboard.
pub fn show(
    ui: &Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    panning: bool,
) -> Option<Response> {
    let mut focused = None;
    for (shape, pose) in state.stage.leaving() {
        paint_leaving(ui.painter(), shape, &state.camera, pose);
    }
    let in_view = InView::of(ui, &state.camera);
    let shapes = in_view.pick(state.diagram().shapes(), |shape| shape.id, |one| Some(one.frame));
    for shape in &shapes {
        if state.diagram().is_out_of_reach(shape) {
            // The pointer and the keyboard go through it.
            paint(ui, shape, state);
            continue;
        }
        let frame = state.camera.rect_to_screen(state.stage.frame(shape));
        // Of a lane, only its name: what is over it is chosen with a box.
        let area = if shape.kind.is_lane() {
            let name = Pools::name_of(shape.kind, shape.frame).size();
            // Apart from the one beside it, or its ring would go over it.
            Rect::from_min_size(frame.min, name * state.camera.zoom()).shrink(YuragiSpacing::GAP_4)
        } else {
            frame
        };
        let response = ui.interact(area, object_id(shape.id), Sense::click_and_drag());
        let is_selected = state.selection().contains(shape.id);
        response.widget_info(|| {
            let name = shape_name(shape, texts);
            let name = if shape.is_away() { texts.editor_away_named(&name) } else { name };
            WidgetInfo::selected(Role::Button, true, is_selected, name)
        });
        if !panning {
            answer(ui, &response, shape, state);
        }
        paint(ui, shape, state);
        if shape.is_private {
            sign(ui, frame, YuragiIcons::EYE_CLOSED);
        }
        if response.has_focus() {
            focused = Some(response);
        }
    }
    focused
}

/// The lanes go under everything, also under the lines.
pub fn lanes(ui: &Ui, state: &EditorState) {
    let in_view = InView::of(ui, &state.camera);
    let shapes = in_view.pick(state.diagram().shapes(), |shape| shape.id, |one| Some(one.frame));
    for shape in shapes.iter().filter(|shape| shape.kind.is_lane()) {
        paint_now(ui, shape, state);
    }
}

fn paint(ui: &Ui, shape: &Shape, state: &EditorState) {
    if !shape.kind.is_lane() {
        paint_now(ui, shape, state);
    }
}

fn paint_now(ui: &Ui, shape: &Shape, state: &EditorState) {
    // The answer of this frame may have moved it, or taken it away.
    let Some(shape) = state.scene().shape(shape.id) else { return };
    if state.is_away(shape.id) {
        return;
    }
    let has_words = state.draft().is_none_or(|draft| draft.id != shape.id);
    let Some(tint) = state.stage.tint(shape.id) else {
        paint_moving(ui.painter(), shape, &state.camera, &state.stage, has_words);
        return;
    };
    // The second color comes over the first one, little by little.
    let from = Shape { swatch: tint.from, ..shape.clone() };
    paint_moving(ui.painter(), &from, &state.camera, &state.stage, has_words);
    if tint.done > 0.0 && tint.to != tint.from {
        let mut painter = ui.painter().clone();
        painter.multiply_opacity(tint.done);
        let to = Shape { swatch: tint.to, ..shape.clone() };
        paint_moving(&painter, &to, &state.camera, &state.stage, has_words);
    }
}

fn answer(ui: &Ui, response: &Response, shape: &Shape, state: &mut EditorState) {
    if response.gained_focus() {
        state.camera.glide(|camera| camera.reveal(shape.frame));
    }
    if response.has_focus() {
        // The arrows move the shape instead of the focus.
        let filter =
            EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
        if state.single_idea() == Some(shape.id) && state.draft().is_none() {
            idea_keys::hold(ui, response);
            if idea_keys::answer(ui, state, shape.id) {
                return;
            }
        }
    }
    if response.secondary_clicked() {
        if !state.selection().contains(shape.id) {
            state.choose(shape.id);
        }
        open_menu(ui, state, true);
        return;
    }
    let (add, by_enter) = ui.input(|input| {
        let modifiers = input.modifiers;
        (modifiers.shift || modifiers.command, input.key_pressed(Key::Enter))
    });
    if response.clicked() && state.held() == Some(Held::Duplicate) {
        state.split_copy(shape.id);
    } else if response.double_clicked() {
        state.start_text(shape.id, None);
    } else if response.clicked() {
        let is_only_one = state.selection().single() == Some(shape.id);
        if add {
            state.toggle_selected(shape.id);
        } else if is_only_one && by_enter && response.has_focus() {
            state.start_text(shape.id, None);
        } else {
            state.choose(shape.id);
            if shape.is_idea {
                // Its keys work from now on.
                response.request_focus();
            }
        }
    }
    if response.drag_started_by(PointerButton::Primary)
        && let Some(start) = press(ui, state)
    {
        if !state.selection().contains(shape.id) {
            state.choose(shape.id);
        }
        if state.held() == Some(Held::SelectAll) {
            state.start_stretch(start);
        } else {
            state.start_move(start);
        }
    }
    follow(ui, response, state);
}
