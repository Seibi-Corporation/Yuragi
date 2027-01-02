use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{
    Align, Align2, Color32, Context, FontId, Frame, Galley, Id, Key, KeyboardShortcut, Margin,
    Modifiers, Painter, Rect, TextBuffer, TextEdit, Ui, Vec2, pos2, vec2,
};

use super::super::super::super::data::models::{Shape, ShapeKind};
use super::super::super::super::data::services::{Pools, Sections};
use super::super::super::state::EditorState;
use super::super::painters::drawing_painter::solid;
use super::super::painters::texture_painter::TexturePainter;
use super::super::written::code_painter;
use super::super::written::sections_painter;
use super::idea_keys;
use crate::core::constants::YuragiShortcuts;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiHand, YuragiRadius, YuragiSpacing, YuragiTheme,
    YuragiTypography,
};

/// The words of a shape, in its middle.
pub fn paint_text(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) {
    if shape.text.is_empty() || font(painter.ctx(), zoom).size < YuragiCanvas::TEXT_VISIBLE {
        return;
    }
    if shape.kind == ShapeKind::Code {
        code_painter::paint(painter, shape, frame, zoom);
        return;
    }
    if shape.kind.has_sections() {
        sections_painter::paint(painter, shape, frame, zoom);
        return;
    }
    let color = color(painter.ctx(), shape);
    let galley = lay_out(painter, shape, &shape.text, zoom);
    let place = place(shape, frame, galley.size().y, zoom);
    let corner = pos2(place.center().x, place.top());
    if shape.has_words_below() {
        // A connector can pass under the words.
        let band = Align2::CENTER_TOP.anchor_size(corner, galley.size());
        let background = YuragiColors::of(painter.ctx()).background;
        painter.rect_filled(band.expand2(vec2(zoom, 0.0)), 0.0, background);
    }
    if TexturePainter::covers(shape) && !shape.has_words_below() {
        // Over any texture, the words are read over their own color.
        let band = Align2::CENTER_TOP.anchor_size(corner, galley.size());
        let fill = shape.swatch.colors(YuragiTheme::current(painter.ctx())).fill;
        let edge = vec2(YuragiSpacing::GAP_8, YuragiSpacing::GAP_4) * zoom;
        painter.rect_filled(band.expand2(edge), YuragiRadius::CONTROL * zoom, fill);
    }
    painter.galley(corner, galley, color);
}

/// The field that opens over a shape to write in it.
pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let Some(draft) = state.draft().cloned() else { return };
    let Some(shape) = state.diagram().shape(draft.id).cloned() else { return };
    let is_code = shape.kind == ShapeKind::Code;
    // Before the field sees them: Enter ends, Shift and Enter starts a line.
    let (branch, done, cancel) = ui.input_mut(|input| {
        let new_line = input.modifiers.shift;
        (
            shape.is_idea && input.consume_key(Modifiers::NONE, Key::Tab),
            // In code, Enter starts a line, and with Ctrl it ends.
            if is_code {
                input.consume_key(Modifiers::COMMAND, Key::Enter)
            } else {
                !new_line && input.consume_key(Modifiers::NONE, Key::Enter)
            },
            input.consume_shortcut(&YuragiShortcuts::CANCEL),
        )
    });
    // To leave some code does not lose it.
    if cancel && !is_code {
        state.cancel_text();
        return;
    }

    let done = done || branch || cancel;
    let zoom = state.camera.zoom();
    let frame = state.camera.rect_to_screen(shape.frame);
    let color = color(ui.ctx(), &shape);
    let width = text_width(&shape) * zoom;
    let height =
        lay_out(ui.painter(), &shape, &draft.text, zoom).size().y.max(font(ui.ctx(), zoom).size);
    let has_sections = shape.kind.has_sections();
    let place = if is_code {
        frame.shrink(YuragiCanvas::TEXT_MARGIN * zoom)
    } else if has_sections {
        frame.shrink2(vec2(YuragiCanvas::TEXT_MARGIN, YuragiCanvas::SECTION) * zoom)
    } else {
        place(&shape, frame, height, zoom)
    };
    let align = if shape.kind.has_lines() { Align2::LEFT_TOP } else { Align2::CENTER_CENTER };
    let mut text = draft.text;
    let id = field_id();
    ui.visuals_mut().text_cursor.stroke.color = color;
    if draft.is_new {
        // Nobody writes under a panel.
        state.camera.glide(|camera| camera.reveal(shape.frame));
    }
    let mut colored = |ui: &Ui, text: &dyn TextBuffer, _: f32| {
        code_painter::lay_out(ui, &shape, text.as_str(), zoom)
    };
    let mut field = TextEdit::multiline(&mut text)
        .id(id)
        .font(font(ui.ctx(), zoom))
        .text_color(color)
        .frame(Frame::NONE)
        .margin(Margin::ZERO)
        .desired_rows(1)
        // In a mind map, this key adds a branch.
        .lock_focus(shape.is_idea || is_code)
        .desired_width(width)
        .align(align)
        .return_key(if is_code { PLAIN_ENTER } else { YuragiShortcuts::NEW_LINE });
    if is_code {
        field = field.layouter(&mut colored);
    }
    // Only as tall as its words: with the height of a button they would be lower
    // than when nobody writes.
    let usual = std::mem::take(&mut ui.spacing_mut().interact_size.y);
    let response = ui.put(place, field);
    ui.spacing_mut().interact_size.y = usual;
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
        if shape.is_idea {
            idea_keys::finish(ui, state, &shape, &text, [done, branch]);
            return;
        }
        if is_code {
            state.finish_code(code_painter::size(&text));
            if done {
                ui.memory_mut(|memory| memory.surrender_focus(id));
            }
            return;
        }
        let margin = 2.0 * YuragiCanvas::TEXT_MARGIN;
        let height = lay_out(ui.painter(), &shape, &text, 1.0).size().y + margin;
        let height = if has_sections { Sections::height(&text) } else { height };
        // Words that go below do not need a larger shape.
        let height = if shape.has_words_below() { 0.0 } else { height };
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

fn font(ctx: &Context, zoom: f32) -> FontId {
    let mut font = YuragiHand::font(ctx, YuragiTypography::BODY.font());
    font.size *= zoom;
    font
}

/// Where words this tall go: in the middle of the shape, in the tab of a
/// package, or under it.
fn place(shape: &Shape, frame: Rect, height: f32, zoom: f32) -> Rect {
    let size = vec2(text_width(shape) * zoom, height);
    if shape.has_words_below() {
        let top = frame.center_bottom() + vec2(0.0, YuragiCanvas::TEXT_BELOW * zoom);
        return Align2::CENTER_TOP.anchor_size(top, size);
    }
    if shape.kind == ShapeKind::Package {
        let [wide, high] = YuragiCanvas::PACKAGE_TAB;
        let tab = frame.min + vec2(frame.width() * wide, high * zoom) / 2.0;
        return Rect::from_center_size(tab, size);
    }
    if shape.kind.is_lane() {
        let name = Pools::name_of(shape.kind, shape.frame).size() * zoom;
        return Rect::from_center_size(frame.min + name / 2.0, size);
    }
    Rect::from_center_size(frame.center(), size)
}

/// The color of the words: the one of the shape, or of the canvas under it.
fn color(ctx: &Context, shape: &Shape) -> Color32 {
    if shape.has_words_below() {
        return YuragiColors::of(ctx).text;
    }
    let colors = shape.swatch.colors(YuragiTheme::current(ctx));
    let paint = shape.drawing.as_ref().and_then(|drawing| drawing.paint());
    let own = paint.filter(|paint| !paint.follows_palette).and_then(|paint| {
        let fill = paint.fill?;
        Some(paint.fade.map_or(fill, |fade| fade.at(fill, Vec2::splat(0.5))))
    });
    // Over a color of its own, the one of these two that is read best.
    own.map_or(colors.text, |fill| YuragiColors::over(solid(fill)))
}

/// How wide a text can be, at 100 %.
fn text_width(shape: &Shape) -> f32 {
    if shape.has_words_below() {
        return shape.frame.width().max(YuragiCanvas::SHAPE[0]);
    }
    if shape.kind.is_lane() {
        let name = Pools::name_of(shape.kind, shape.frame).width();
        return (name - 2.0 * YuragiCanvas::TEXT_MARGIN).max(YuragiCanvas::TEXT_MARGIN);
    }
    let room = shape.frame.width() * shape.kind.text_width() - 2.0 * YuragiCanvas::TEXT_MARGIN;
    room.max(YuragiCanvas::TEXT_MARGIN)
}

pub fn lay_out(painter: &Painter, shape: &Shape, text: &str, zoom: f32) -> Arc<Galley> {
    let color = color(painter.ctx(), shape);
    let width = text_width(shape) * zoom;
    let mut job = LayoutJob::simple(text.to_owned(), font(painter.ctx(), zoom), color, width);
    job.halign = Align::Center;
    painter.layout_job(job)
}

/// The one that starts a line of code.
const PLAIN_ENTER: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Enter);
