use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{
    Align, Align2, FontId, Frame, Galley, Id, Key, Margin, Modifiers, Rect, TextEdit, Ui, vec2,
};

use super::super::super::data::models::Shape;
use super::super::state::EditorState;
use crate::core::constants::YuragiShortcuts;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiCanvas, YuragiTheme, YuragiTypography};

/// The words of a shape, in its middle.
pub fn paint_text(ui: &Ui, shape: &Shape, frame: Rect, zoom: f32) {
    if shape.text.is_empty() || font(zoom).size < YuragiCanvas::TEXT_VISIBLE {
        return;
    }
    let color = shape.swatch.colors(YuragiTheme::current(ui.ctx())).text;
    let galley = lay_out(ui, shape, &shape.text, zoom);
    let corner = frame.center() - vec2(0.0, galley.size().y / 2.0);
    ui.painter().galley(corner, galley, color);
}

/// The field that opens over a shape to write in it.
pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let Some(draft) = state.draft().cloned() else { return };
    let Some(shape) = state.diagram().shape(draft.id).cloned() else { return };
    // Before the field sees them: Enter ends, Shift and Enter starts a line.
    let (done, cancel) = ui.input_mut(|input| {
        let new_line = input.modifiers.shift;
        (
            !new_line && input.consume_key(Modifiers::NONE, Key::Enter),
            input.consume_shortcut(&YuragiShortcuts::CANCEL),
        )
    });
    if cancel {
        state.cancel_text();
        return;
    }

    let zoom = state.camera.zoom();
    let frame = state.camera.rect_to_screen(shape.frame);
    let color = shape.swatch.colors(YuragiTheme::current(ui.ctx())).text;
    let width = text_width(&shape) * zoom;
    let height = lay_out(ui, &shape, &draft.text, zoom).size().y.max(font(zoom).size);
    let place = Rect::from_center_size(frame.center(), vec2(width, height));
    let mut text = draft.text;
    let id = field_id();
    ui.visuals_mut().text_cursor.stroke.color = color;
    let field = TextEdit::multiline(&mut text)
        .id(id)
        .font(font(zoom))
        .text_color(color)
        .frame(Frame::NONE)
        .margin(Margin::ZERO)
        .desired_rows(1)
        .desired_width(width)
        .align(Align2::CENTER_CENTER)
        .return_key(YuragiShortcuts::NEW_LINE);
    let response = ui.put(place, field);
    ui.ctx().accesskit_node_builder(id, |node| node.set_label(texts.editor_text));

    if let Some(open) = state.draft_mut() {
        open.text.clone_from(&text);
        open.is_new = false;
    }
    if draft.is_new {
        response.request_focus();
        let mut memory = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
        let end = egui::text::CCursor::new(text.chars().count());
        memory.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
        memory.store(ui.ctx(), id);
    } else if done || response.lost_focus() {
        let margin = 2.0 * YuragiCanvas::TEXT_MARGIN;
        let height = lay_out(ui, &shape, &text, 1.0).size().y + margin;
        state.finish_text(height);
        // The keyboard stays with the shape.
        if done {
            ui.memory_mut(|memory| memory.surrender_focus(id));
        }
    }
}

/// The identity of the field, to give it the keyboard before it shows: the
/// letters of who types fast come in the very next frame.
pub fn field_id() -> Id {
    Id::unique("yuragi_text_draft")
}

fn font(zoom: f32) -> FontId {
    let mut font = YuragiTypography::BODY.font();
    font.size *= zoom;
    font
}

/// How wide a text can be, at 100 %.
fn text_width(shape: &Shape) -> f32 {
    let room = shape.frame.width() * shape.kind.text_width() - 2.0 * YuragiCanvas::TEXT_MARGIN;
    room.max(YuragiCanvas::TEXT_MARGIN)
}

fn lay_out(ui: &Ui, shape: &Shape, text: &str, zoom: f32) -> Arc<Galley> {
    let color = shape.swatch.colors(YuragiTheme::current(ui.ctx())).text;
    let width = text_width(shape) * zoom;
    let mut job = LayoutJob::simple(text.to_owned(), font(zoom), color, width);
    job.halign = Align::Center;
    ui.painter().layout_job(job)
}
