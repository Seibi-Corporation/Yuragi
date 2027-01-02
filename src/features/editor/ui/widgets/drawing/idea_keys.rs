//! The keys of a mind map: a branch, one beside, and to walk over the ideas.

use egui::{EventFilter, Key, Modifiers, Response, Ui, Vec2};

use super::super::super::super::data::models::{ObjectId, Shape, Side};
use super::super::super::state::EditorState;
use super::canvas::object_id;
use super::canvas_text::{field_id, lay_out};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::YuragiCanvas;

/// The idea that is selected has the keyboard. Escape lets it go, and then Tab
/// goes on to the next thing of the window.
pub fn hold(ui: &Ui, response: &Response) {
    let filter = EventFilter {
        tab: true,
        horizontal_arrows: true,
        vertical_arrows: true,
        ..Default::default()
    };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
}

/// The first idea of a new map, with the keyboard.
pub fn start(ui: &Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let id = state.add_map(texts.ideas_first);
    ui.memory_mut(|memory| memory.request_focus(object_id(id)));
}

/// Says if there is a new one.
pub fn answer(ui: &Ui, state: &mut EditorState, id: ObjectId) -> bool {
    let pressed = |modifiers, key| ui.input_mut(|input| input.consume_key(modifiers, key));
    if pressed(Modifiers::NONE, Key::Tab) {
        let new = state.add_branch(id, None);
        write(ui, new);
        true
    } else if pressed(Modifiers::NONE, Key::Enter) {
        let new = state.add_beside(id, false);
        write(ui, new);
        true
    } else {
        false
    }
}

/// The arrows walk over the ideas, and with Shift they change their order.
/// Says if they were for the map.
pub fn arrows(ui: &Ui, state: &mut EditorState) -> bool {
    let Some(id) = state.single_idea() else { return false };
    // The one that is selected has the keyboard, whoever selected it.
    if !ui.memory(|memory| memory.has_focus(object_id(id))) {
        ui.memory_mut(|memory| memory.request_focus(object_id(id)));
    }
    let sides = [
        (Key::ArrowUp, Side::Top),
        (Key::ArrowRight, Side::Right),
        (Key::ArrowDown, Side::Bottom),
        (Key::ArrowLeft, Side::Left),
    ];
    for (key, side) in sides {
        let pressed = |modifiers| ui.input_mut(|input| input.consume_key(modifiers, key));
        if pressed(Modifiers::COMMAND) {
            let new = state.add_neighbor(id, side);
            write(ui, new);
        } else if pressed(Modifiers::SHIFT) {
            if matches!(side, Side::Top | Side::Bottom) {
                state.reorder_idea(id, side == Side::Top);
            }
        } else if pressed(Modifiers::NONE)
            && let Some(next) = state.walk_ideas(id, side)
        {
            ui.memory_mut(|memory| memory.request_focus(object_id(next)));
        }
    }
    true
}

fn write(ui: &Ui, new: Option<ObjectId>) {
    if new.is_some() {
        ui.memory_mut(|memory| memory.request_focus(field_id()));
    }
}

/// The words are written: the idea takes their size, and goes on with another
/// one if the key was the one of a branch.
pub fn finish(
    ui: &Ui,
    state: &mut EditorState,
    shape: &Shape,
    words: &str,
    [done, branch]: [bool; 2],
) {
    let mut wide = shape.clone();
    wide.frame.set_width(YuragiCanvas::IDEA_WIDEST);
    let margin = Vec2::splat(2.0 * YuragiCanvas::TEXT_MARGIN);
    let size = lay_out(ui.painter(), &wide, words.trim(), 1.0).size() + margin;
    state.finish_idea(size.ceil());
    if !done {
        return;
    }
    let id = state.single_idea();
    let new = id.filter(|id| branch && *id == shape.id).and_then(|id| state.add_branch(id, None));
    // The keyboard stays in the map.
    let goal = if new.is_some() { Some(field_id()) } else { id.map(object_id) };
    if let Some(goal) = goal {
        ui.memory_mut(|memory| memory.request_focus(goal));
    }
}
