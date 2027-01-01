use egui::{Color32, CursorIcon, Id, Key, Modifiers, Rect, Sense, Stroke, Ui, Vec2, vec2};

use super::super::super::super::data::models::Knot;
use super::super::super::state::EditorState;
use super::canvas::pointer;
use crate::core::constants::YuragiShortcuts;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiRadius, YuragiSpacing, YuragiTypography,
};

/// The pen over the whole canvas: a click puts a point, a drag bends it, and
/// the first point closes the figure.
pub fn show(ui: &Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let Some(pen) = state.pen().cloned() else { return };
    let colors = YuragiColors::of(ui.ctx());
    let view = state.camera.view();
    let sense = Sense::click_and_drag() - Sense::FOCUSABLE;
    let response = ui.interact(view, Id::unique("yuragi_pen"), sense);
    let here = pointer(ui, state);
    let first = pen.knots().first().map(|knot| state.camera.to_screen(knot.place()));
    let reach = YuragiCanvas::HANDLE_HIT / 2.0;
    let closes = pen.knots().len() > 1
        && here
            .zip(first)
            .is_some_and(|(here, first)| state.camera.to_screen(here).distance(first) <= reach);
    if response.hovered() {
        ui.set_cursor_icon(CursorIcon::Crosshair);
    }

    let stroke = Stroke::new(YuragiBorders::THICK, colors.selection);
    let coming = here.filter(|_| response.hovered()).map(Knot::corner);
    let all: Vec<_> = pen.knots().iter().copied().chain(coming).collect();
    for pair in all.windows(2) {
        let points = [
            pair[0].place(),
            pair[0].place() + pair[0].after.into(),
            pair[1].place() + pair[1].before.into(),
            pair[1].place(),
        ];
        let points = points.map(|place| state.camera.to_screen(place));
        ui.painter().add(egui::epaint::CubicBezierShape::from_points_stroke(
            points,
            false,
            Color32::TRANSPARENT,
            stroke,
        ));
    }
    for (index, knot) in pen.knots().iter().enumerate() {
        let place = state.camera.to_screen(knot.place());
        let is_goal = index == 0 && closes;
        let fill = if is_goal { colors.selection } else { colors.surface };
        let grows = if is_goal { 2.0 } else { 1.0 };
        ui.painter().circle(place, YuragiCanvas::KNOT * grows, fill, stroke);
    }
    hint(ui, texts, view);

    let (is_new, is_down, free) = ui.input(|input| {
        let is_new = input.pointer.primary_pressed();
        (
            is_new && !input.pointer.is_decidedly_dragging(),
            input.pointer.primary_down(),
            input.modifiers.alt,
        )
    });
    if let Some(here) = here {
        let is_ours = response.is_pointer_button_down_on();
        if response.double_clicked() {
            // Its second click put a point over the first one.
            if let Some(pen) = state.pen_mut() {
                pen.step_back();
            }
            state.finish_pen(false);
        } else if is_new && is_ours && closes {
            state.finish_pen(true);
        } else if is_new && is_ours {
            if let Some(pen) = state.pen_mut() {
                pen.put(here, free);
            }
        } else if is_down
            && response.dragged()
            && let Some(pen) = state.pen_mut()
        {
            pen.bend(here);
        }
    }
    let (ends, leaves, back) = ui.input_mut(|input| {
        (
            input.consume_key(Modifiers::NONE, Key::Enter),
            input.consume_shortcut(&YuragiShortcuts::CANCEL),
            input.consume_key(Modifiers::NONE, Key::Backspace),
        )
    });
    if back && let Some(pen) = state.pen_mut() {
        pen.step_back();
    }
    if ends || leaves {
        state.finish_pen(false);
    }
}

/// How it works, on a small card over the canvas.
fn hint(ui: &Ui, texts: &YuragiTexts, view: Rect) {
    let colors = YuragiColors::of(ui.ctx());
    let margin = Vec2::splat(YuragiSpacing::GAP_12);
    let width = view.width() - 2.0 * (margin.x + margin.x);
    let font = YuragiTypography::CAPTION.font();
    let words = ui.painter().layout(texts.editor_pen_hint.to_owned(), font, colors.text, width);
    let size = words.size() + 2.0 * margin;
    let place = view.center_top() + vec2(-size.x / 2.0, margin.y);
    let card = Rect::from_min_size(place, size);
    let border = Stroke::new(YuragiBorders::THIN, colors.border);
    ui.painter().rect(
        card,
        YuragiRadius::CONTROL,
        colors.surface,
        border,
        egui::StrokeKind::Inside,
    );
    ui.painter().galley(card.min + margin, words, colors.text);
}
