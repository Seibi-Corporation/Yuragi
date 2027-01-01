use egui::{CursorIcon, EventFilter, Id, Key, Rect, Response, Role, Sense, Ui, WidgetInfo};

use super::super::super::super::data::models::{FilmGrip, FilmPiece};
use super::super::super::state::EditorState;
use super::film_ruler::{FilmRuler, steps};
use crate::core::theme::YuragiSizes;

/// What all the pieces of the timeline do when they are used.
pub struct FilmPieces;

impl FilmPieces {
    pub fn interact(
        ui: &Ui,
        place: Rect,
        piece: FilmPiece,
        words: &str,
        state: &EditorState,
    ) -> Response {
        let response =
            ui.interact(place, Id::unique(("yuragi_film", piece)), Sense::click_and_drag());
        let is_selected = state.reel.selected == Some(piece);
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_selected, words));
        response
    }

    /// A drag takes it, or one of its ends. The keys do the same.
    pub fn answer(
        ui: &Ui,
        ruler: &FilmRuler,
        response: &Response,
        place: Rect,
        piece: FilmPiece,
        state: &mut EditorState,
    ) {
        if response.hovered() || response.dragged() {
            let grip = state.carried_piece().map(|(_, grip)| grip);
            let place = grip.or_else(|| Some(grip_at(place, response.hover_pos()?.x)));
            ui.set_cursor_icon(match place {
                Some(FilmGrip::Whole) | None => CursorIcon::Grab,
                Some(_) => CursorIcon::ResizeHorizontal,
            });
        }
        if response.clicked() {
            state.select_piece(Some(piece));
        }
        if response.gained_focus()
            && let Some((start, _)) = state.diagram().film().span(piece)
        {
            state.reveal_moment(start);
        }
        let start = ui.input(|input| input.pointer.press_origin());
        if response.drag_started()
            && let Some(start) = start
        {
            state.select_piece(Some(piece));
            state.take_piece(piece, grip_at(place, start.x));
        }
        if response.dragged()
            && let (Some(start), Some(now)) = (start, response.interact_pointer_pos())
        {
            let scale = ruler.scale();
            let is_free = ui.input(|input| input.modifiers.alt);
            let near = if is_free { 0.0 } else { YuragiSizes::FILM_EDGE / scale };
            state.carry_piece((now.x - start.x) / scale, near);
        }
        if response.has_focus() {
            keys(ui, response, piece, state);
        }
    }
}

fn grip_at(place: Rect, x: f32) -> FilmGrip {
    // In a small one, most of it is to take it whole.
    let edge = YuragiSizes::FILM_EDGE.min(place.width() * YuragiSizes::FILM_EDGE_MOST);
    if x < place.left() + edge {
        FilmGrip::Start
    } else if x > place.right() - edge {
        FilmGrip::End
    } else {
        FilmGrip::Whole
    }
}

/// The arrows take it. With Alt they move its end, and with Ctrl its start.
fn keys(ui: &Ui, response: &Response, piece: FilmPiece, state: &mut EditorState) {
    let filter = EventFilter { horizontal_arrows: true, ..Default::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
    let modifiers = ui.input(|input| input.modifiers);
    if let Some(by) = steps(ui) {
        let grip = match (modifiers.alt, modifiers.command) {
            (true, _) => FilmGrip::End,
            (_, true) => FilmGrip::Start,
            _ => FilmGrip::Whole,
        };
        state.nudge_piece(piece, grip, by);
    }
    let (remove, repeat) = ui.input_mut(|input| {
        let none = egui::Modifiers::NONE;
        let remove =
            input.consume_key(none, Key::Delete) || input.consume_key(none, Key::Backspace);
        (remove, input.consume_key(egui::Modifiers::COMMAND, Key::D))
    });
    if remove {
        state.remove_piece(piece);
    } else if repeat {
        state.repeat_piece(piece);
    }
}
