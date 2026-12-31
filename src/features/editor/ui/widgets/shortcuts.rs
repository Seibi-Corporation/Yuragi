use egui::{Event, Key, Modifiers, Ui, Vec2};

use super::super::super::data::models::Side;
use super::super::state::{Camera, EditorState, Held};
use super::EditorCommand;
use super::canvas::object_id;
use super::canvas_text::field_id;
use crate::core::constants::YuragiShortcuts;
use crate::core::theme::YuragiCanvas;

/// The keys of the canvas. They rest while a person writes in a field.
pub struct Shortcuts;

impl Shortcuts {
    pub fn answer(ui: &Ui, state: &mut EditorState) {
        if ui.ctx().text_edit_focused() || state.draft().is_some() {
            return;
        }
        held(ui, state);
        // The ones with Shift first: the others would also take them.
        let redo = [YuragiShortcuts::REDO, YuragiShortcuts::REDO_ALTERNATE];
        for (keys, command) in redo
            .map(|keys| (keys, EditorCommand::Redo))
            .into_iter()
            .chain(EditorCommand::EDIT.map(|command| (command.keys(), command)))
            .chain([
                (YuragiShortcuts::DELETE_ALTERNATE, EditorCommand::Delete),
                (YuragiShortcuts::ZOOM_IN, EditorCommand::ZoomIn),
                (YuragiShortcuts::ZOOM_IN_ALTERNATE, EditorCommand::ZoomIn),
                (YuragiShortcuts::ZOOM_OUT, EditorCommand::ZoomOut),
                (YuragiShortcuts::FIT, EditorCommand::Fit),
            ])
        {
            if ui.input_mut(|input| input.consume_shortcut(&keys)) {
                command.run(state);
            }
        }
        if ui.input_mut(|input| input.consume_shortcut(&YuragiShortcuts::ZOOM_RESET)) {
            state.camera.glide(Camera::reset_zoom);
        }
        if ui.input_mut(|input| input.consume_shortcut(&YuragiShortcuts::CANCEL)) {
            if state.gesture().is_some() {
                state.cancel_gesture();
            } else {
                state.select([]);
            }
        }
        // The one with Shift first, as above.
        if ui.input_mut(|input| input.consume_shortcut(&YuragiShortcuts::UNGROUP)) {
            state.ungroup_selection();
        }
        if ui.input_mut(|input| input.consume_shortcut(&YuragiShortcuts::GROUP)) {
            state.group_selection();
        }
        clipboard(ui, state);
        // Arrows and letters are for the canvas only when it is in use, not
        // while the keyboard is on a button or a field.
        let focused = ui.memory(egui::Memory::focused);
        let on_canvas = focused.is_none_or(|focused| {
            state.diagram().shapes().iter().any(|shape| object_id(shape.id) == focused)
        });
        if on_canvas {
            arrows(ui, state);
            write(ui, state);
        }
    }
}

/// The keys that wait: with a drag or a click they do something else.
fn held(ui: &Ui, state: &mut EditorState) {
    for (keys, held) in [
        (YuragiShortcuts::SELECT_ALL, Held::SelectAll),
        (YuragiShortcuts::DUPLICATE, Held::Duplicate),
    ] {
        // A key that is held repeats itself, and that is not another press.
        let is_new = ui.input(|input| {
            input.events.iter().any(|event| {
                matches!(event, Event::Key { key, pressed: true, repeat: false, .. }
                    if *key == keys.logical_key)
            })
        });
        if ui.input_mut(|input| input.consume_shortcut(&keys)) && is_new {
            state.hold(held);
        }
        let is_down = ui.input(|input| input.key_down(keys.logical_key));
        if state.held() == Some(held) && !is_down {
            state.let_go();
        }
    }
}

fn clipboard(ui: &Ui, state: &mut EditorState) {
    for event in ui.input(|input| input.events.clone()) {
        match event {
            Event::Copy | Event::Cut if !state.selection().is_empty() => {
                // The computer only tells of a paste when it has some text.
                let texts: Vec<_> =
                    state.selected_shapes().map(|shape| shape.text.as_str()).collect();
                ui.ctx().copy_text(texts.join("\n") + "\n");
                if event == Event::Cut { state.cut_selection() } else { state.copy_selection() }
            }
            Event::Paste(_) => state.paste(),
            _ => {}
        }
    }
}

/// Arrows move the selection: a step, or a pixel with Shift. With Ctrl they
/// add a connected shape on that side.
fn arrows(ui: &Ui, state: &mut EditorState) {
    for (key, side) in [
        (Key::ArrowUp, Side::Top),
        (Key::ArrowRight, Side::Right),
        (Key::ArrowDown, Side::Bottom),
        (Key::ArrowLeft, Side::Left),
    ] {
        if ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, key)) {
            if let Some(id) = state.selection().single()
                && let Some(new) = state.add_neighbor(id, side)
            {
                ui.memory_mut(|memory| memory.request_focus(object_id(new)));
            }
            continue;
        }
        let by_pixel = ui.input_mut(|input| input.count_and_consume_key(Modifiers::SHIFT, key));
        let by_step = ui.input_mut(|input| input.count_and_consume_key(Modifiers::NONE, key));
        let mut by = Vec2::ZERO;
        for _ in 0..by_pixel {
            by += side.direction();
        }
        for _ in 0..by_step {
            by += side.direction() * YuragiCanvas::SNAP;
        }
        if by != Vec2::ZERO {
            state.nudge(by);
        }
    }
}

/// Opens the text of the selected shape, with what was typed already in it.
fn write(ui: &Ui, state: &mut EditorState) {
    let Some(id) = state.single_shape().map(|shape| shape.id) else { return };
    if ui.input_mut(|input| input.consume_shortcut(&YuragiShortcuts::WRITE)) {
        state.start_text(id, None);
        return;
    }
    let typed: String = ui.input(|input| {
        let texts = input.events.iter().filter_map(|event| match event {
            Event::Text(text) => Some(text.as_str()),
            _ => None,
        });
        texts.collect()
    });
    if !typed.trim().is_empty() {
        state.start_text(id, Some(typed));
        ui.memory_mut(|memory| memory.request_focus(field_id()));
    }
}
