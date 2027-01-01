use egui::{
    CursorIcon, EventFilter, Key, Modifiers, PointerButton, Pos2, Rect, Response, Role, Sense,
    Stroke, Ui, Vec2, WidgetInfo,
};

use super::super::super::super::data::models::{Contour, Knot, ObjectId};
use super::super::super::state::{EditorState, KnotId, KnotPart};
use super::canvas::{follow, object_id, press};
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiBorders, YuragiCanvas, YuragiColors, YuragiRadius};
use crate::core::widgets::{YuragiFocusRing, YuragiTooltip};

/// The points of a drawing: each one can be pulled, or moved with the arrows.
/// The chosen one shows the handles that bend it.
pub fn show(ui: &Ui, texts: &YuragiTexts, state: &mut EditorState, id: ObjectId) {
    let Some(contours) = state.contours(id) else { return };
    lines(ui, state, &contours);
    for (contour, line) in contours.iter().enumerate() {
        for (knot, (from, to)) in line.stretches().enumerate() {
            new_point(ui, texts, state, id, KnotId { contour, knot }, middle(from, to));
        }
    }
    let mut all = Vec::new();
    let mut number = 0;
    for (contour, line) in contours.iter().enumerate() {
        for (index, knot) in line.knots.iter().enumerate() {
            number += 1;
            let which = KnotId { contour, knot: index };
            let is_chosen = state.points().and_then(|points| points.chosen) == Some(which);
            let name = texts.editor_point(&number.to_string());
            let part = KnotPart::At;
            all.push(point(ui, state, id, which, part, knot.place(), &name));
            if is_chosen {
                for (part, by, name) in [
                    (KnotPart::Before, knot.before, texts.editor_point_before(&number.to_string())),
                    (KnotPart::After, knot.after, texts.editor_point_after(&number.to_string())),
                ] {
                    if by != [0.0, 0.0] {
                        let place = knot.place() + Vec2::from(by);
                        let line = [knot.place(), place].map(|place| state.camera.to_screen(place));
                        let color = YuragiColors::of(ui.ctx()).selection;
                        ui.painter().line_segment(line, Stroke::new(YuragiBorders::THIN, color));
                        all.push(point(ui, state, id, which, part, place, &name));
                    }
                }
            }
        }
    }
    // After every point, or the next ones would cover it.
    let background = YuragiColors::of(ui.ctx()).background;
    for one in all.iter().filter(|one| one.has_focus()) {
        YuragiFocusRing::show_over_drawing(ui, one, YuragiRadius::CONTROL, background);
    }
}

/// The line itself, over whatever covers it.
fn lines(ui: &Ui, state: &EditorState, contours: &[Contour]) {
    let stroke = Stroke::new(YuragiBorders::THIN, YuragiColors::of(ui.ctx()).selection);
    for (from, to) in contours.iter().flat_map(Contour::stretches) {
        let points = curve(from, to).map(|place| state.camera.to_screen(place));
        ui.painter().add(egui::epaint::CubicBezierShape::from_points_stroke(
            points,
            false,
            egui::Color32::TRANSPARENT,
            stroke,
        ));
    }
}

fn curve(from: Knot, to: Knot) -> [Pos2; 4] {
    let (leave, arrive) = (Vec2::from(from.after), Vec2::from(to.before));
    [from.place(), from.place() + leave, to.place() + arrive, to.place()]
}

fn middle(from: Knot, to: Knot) -> Pos2 {
    let [start, leave, arrive, end] = curve(from, to);
    let (first, last) = (start.lerp(end, 0.5), leave.lerp(arrive, 0.5));
    first.lerp(last, YuragiCanvas::CURVE_MIDDLE)
}

/// A small dot in the middle of a stretch, which adds a point.
fn new_point(
    ui: &Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    id: ObjectId,
    which: KnotId,
    place: Pos2,
) {
    let colors = YuragiColors::of(ui.ctx());
    let place = state.camera.to_screen(place);
    let area = Rect::from_center_size(place, Vec2::splat(YuragiCanvas::HANDLE_HIT));
    // The keyboard adds one from the point before, with Insert.
    let sense = Sense::click() - Sense::FOCUSABLE;
    let response = ui.interact(area, object_id(id).with(("new", which)), sense);
    let response = YuragiTooltip::show(response, texts.editor_point_add);
    if response.hovered() {
        ui.set_cursor_icon(CursorIcon::Copy);
    }
    let radius = if response.hovered() { YuragiCanvas::KNOT } else { YuragiCanvas::KNOT_NEW };
    ui.painter().circle_filled(place, radius, colors.selection);
    if response.clicked() {
        state.split_stretch(which);
    }
}

fn point(
    ui: &Ui,
    state: &mut EditorState,
    id: ObjectId,
    which: KnotId,
    part: KnotPart,
    place: Pos2,
    name: &str,
) -> Response {
    let colors = YuragiColors::of(ui.ctx());
    let at = state.camera.to_screen(place);
    let area = Rect::from_center_size(at, Vec2::splat(YuragiCanvas::HANDLE_HIT));
    let response = ui.interact(area, object_id(id).with((which, part)), Sense::click_and_drag());
    let is_chosen = state.points().and_then(|points| points.chosen) == Some(which);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_chosen, name));
    if response.hovered() {
        ui.set_cursor_icon(CursorIcon::Move);
    }
    if response.clicked() || response.gained_focus() {
        state.choose_knot(Some(which));
        response.request_focus();
    }
    if response.gained_focus() {
        state.camera.glide(|camera| camera.reveal(Rect::from_pos(place)));
    }
    if part == KnotPart::At && response.double_clicked() {
        state.toggle_bend(which);
    }
    if response.drag_started_by(PointerButton::Primary)
        && let Some(start) = press(ui, state)
    {
        state.start_knot(which, part, start);
    }
    follow(ui, &response, state);
    if response.has_focus() {
        keys(ui, state, &response, which, part);
    }
    let stroke = Stroke::new(YuragiBorders::THICK, colors.selection);
    let is_full = is_chosen && part == KnotPart::At;
    let fill = if is_full { colors.selection } else { colors.surface };
    let radius = if part == KnotPart::At { YuragiCanvas::KNOT } else { YuragiCanvas::KNOT_HANDLE };
    ui.painter().circle(at, radius, fill, stroke);
    response
}

/// The arrows move it, Enter bends it, and there is a key to add and another to
/// take it out.
fn keys(ui: &Ui, state: &mut EditorState, response: &Response, which: KnotId, part: KnotPart) {
    let filter =
        EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
    for (key, way) in [
        (Key::ArrowUp, Vec2::UP),
        (Key::ArrowRight, Vec2::RIGHT),
        (Key::ArrowDown, Vec2::DOWN),
        (Key::ArrowLeft, Vec2::LEFT),
    ] {
        let by_step = ui.input_mut(|input| input.count_and_consume_key(Modifiers::NONE, key));
        let by_pixel = ui.input_mut(|input| input.count_and_consume_key(Modifiers::SHIFT, key));
        for _ in 0..by_step {
            state.nudge_knot(which, part, way * YuragiCanvas::SNAP);
        }
        for _ in 0..by_pixel {
            state.nudge_knot(which, part, way);
        }
    }
    let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    if part == KnotPart::At && pressed(Key::Enter) {
        state.toggle_bend(which);
    }
    if pressed(Key::Insert) || pressed(Key::Plus) {
        state.split_stretch(which);
    }
    if YuragiKeys::pressed(ui, YuragiAction::Delete) {
        state.remove_knot(which);
    }
}
