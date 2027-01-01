use egui::{
    Context, CursorIcon, EventFilter, Key, Modifiers, Pos2, Rect, Role, Sense, Shape as Drawing,
    Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::super::super::state::{CurveEditing, EditorState, LibraryState};
use super::animation_fields::curve_choices;
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes,
    YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoiceGroup, YuragiFocusRing, YuragiModal, YuragiText,
    YuragiTextField,
};

/// How many lines draw the curve.
const LINES: u8 = 48;

/// The table where a person bends how a movement speeds up and slows down.
pub struct CurveEditor;

/// What the person did.
enum Answer {
    Use,
    Cancel,
}

impl CurveEditor {
    pub fn show(
        ctx: &Context,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
    ) {
        let Some(editing) = state.curve_editing_mut() else { return };
        let width = YuragiSizes::CURVE_EDITOR;
        let table = |ui: &mut Ui| content(ui, texts, editing, library);
        let (answer, left) = YuragiModal::show(ctx, width, table, |ui| answers(ui, texts));
        match answer {
            Some(Answer::Use) => state.use_curve(),
            Some(Answer::Cancel) => state.cancel_curve(),
            None if left => state.cancel_curve(),
            None => {}
        }
    }
}

fn content(
    ui: &mut Ui,
    texts: &YuragiTexts,
    editing: &mut CurveEditing,
    library: &mut LibraryState,
) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.editor_curve_title, YuragiTypography::TITLE_2).show(ui);
    YuragiText::body(texts.editor_curve_hint).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_8);
    ui.horizontal_top(|ui| {
        plot(ui, texts, &mut editing.curve);
        ui.add_space(YuragiSpacing::GAP_8);
        ui.vertical(|ui| {
            let choices: Vec<_> = curve_choices(texts, library.curves()).collect();
            let group = YuragiChoiceGroup::new(texts.editor_curve, &choices);
            if let Some(curve) = group.show(ui, editing.curve) {
                editing.curve = curve;
            }
        });
    });
    ui.add_space(YuragiSpacing::GAP_8);
    preview(ui, editing.curve);
    ui.add_space(YuragiSpacing::GAP_8);
    YuragiTextField::new(texts.editor_curve_name).show(ui, &mut editing.name);
    let has_name = !editing.name.trim().is_empty();
    let save = YuragiButton::new(texts.editor_curve_save, YuragiButtonVariant::Secondary);
    if save.enabled(has_name).show(ui).clicked() {
        library.add_curve(&editing.name, editing.curve);
        editing.name.clear();
    }
}

fn answers(ui: &mut Ui, texts: &YuragiTexts) -> Option<Answer> {
    let accept = YuragiButton::new(texts.editor_curve_use, YuragiButtonVariant::Primary);
    let cancel = YuragiButton::new(texts.common_cancel, YuragiButtonVariant::Text);
    let accepted = accept.show(ui).clicked().then_some(Answer::Use);
    let cancelled = cancel.show(ui).clicked().then_some(Answer::Cancel);
    accepted.or(cancelled)
}

/// The square with the curve and its two handles.
fn plot(ui: &mut Ui, texts: &YuragiTexts, curve: &mut YuragiCurve) {
    let colors = YuragiColors::of(ui.ctx());
    let tall = YuragiCurve::HIGHEST - YuragiCurve::LOWEST;
    let margin = YuragiCanvas::HANDLE_HIT / 2.0;
    let wide = YuragiSizes::CURVE_PLOT;
    let size = vec2(wide, wide * tall / 2.0) + Vec2::splat(2.0 * margin);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let inner = area.shrink(margin);
    let to_screen = |[x, y]: [f32; 2]| {
        let up = (y - YuragiCurve::LOWEST) / tall;
        pos2(egui::lerp(inner.x_range(), x), egui::lerp(inner.bottom()..=inner.top(), up))
    };
    let from_screen = |place: Pos2| {
        let across = (place.x - inner.left()) / inner.width();
        [across, YuragiCurve::LOWEST + (inner.bottom() - place.y) / inner.height() * tall]
    };

    let thin = Stroke::new(YuragiBorders::THIN, colors.border);
    ui.painter().rect_stroke(area, YuragiRadius::CONTROL, thin, StrokeKind::Inside);
    // Where it starts and where it has to arrive.
    let (start, end) = (to_screen([0.0, 0.0]), to_screen([1.0, 1.0]));
    for y in [start.y, end.y] {
        ui.painter().hline(inner.x_range(), y, Stroke::new(YuragiBorders::THIN, colors.divider));
    }
    let points = (0..=LINES).map(|line| to_screen(curve.point(f32::from(line) / f32::from(LINES))));
    let line = Stroke::new(YuragiCanvas::CONNECTOR + YuragiBorders::THIN, colors.selection);
    ui.painter().add(Drawing::line(points.collect(), line));
    for (from, handle) in [(start, curve.start), (end, curve.end)] {
        ui.painter().line_segment([from, to_screen(handle)], thin);
        ui.painter().circle_filled(from, YuragiCanvas::DOT / 2.0, colors.text);
    }

    let mut moved = *curve;
    for (name, handle) in
        [(texts.editor_curve_start, &mut moved.start), (texts.editor_curve_end, &mut moved.end)]
    {
        let place = to_screen(*handle);
        let hit = Rect::from_center_size(place, Vec2::splat(YuragiCanvas::HANDLE_HIT));
        let id = ui.scope_id().with(name);
        let response = ui.interact(hit, id, Sense::click_and_drag());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
        if response.hovered() || response.dragged() {
            ui.set_cursor_icon(CursorIcon::Grab);
        }
        if let Some(pointer) = response.interact_pointer_pos().filter(|_| response.dragged()) {
            *handle = from_screen(pointer);
        }
        if response.has_focus() {
            let filter = EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..Default::default()
            };
            ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
            for (key, [x, y]) in [
                (Key::ArrowRight, [1.0, 0.0]),
                (Key::ArrowLeft, [-1.0, 0.0]),
                (Key::ArrowUp, [0.0, 1.0]),
                (Key::ArrowDown, [0.0, -1.0]),
            ] {
                if ui.input_mut(|input| input.consume_key(Modifiers::NONE, key)) {
                    let step = YuragiCanvas::CURVE_STEP;
                    *handle = [handle[0] + x * step, handle[1] + y * step];
                }
            }
        }
        let fill = if response.hovered() { colors.selection } else { colors.surface };
        let stroke = Stroke::new(YuragiBorders::THICK, colors.selection);
        ui.painter().circle(place, YuragiCanvas::DOT, fill, stroke);
        let (corner, background) = (YuragiRadius::CONTROL, colors.surface);
        YuragiFocusRing::show_over_drawing(ui, &response, corner, background);
    }
    *curve = moved.within_limits();
}

/// A ball that goes from side to side with the curve. With less movement it
/// stays, and marks where it would be at equal moments.
fn preview(ui: &mut Ui, curve: YuragiCurve) {
    let colors = YuragiColors::of(ui.ctx());
    let radius = YuragiSizes::ICON / 2.0;
    let size = vec2(ui.available_width(), YuragiSizes::CONTROL);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    // Room on both sides for the curves that go past.
    let track = area.shrink2(vec2(area.width() / f32::from(6_u8), 0.0));
    let place = |done: f32| pos2(egui::lerp(track.x_range(), done), track.center().y);
    let line = Stroke::new(YuragiBorders::THICK, colors.divider);
    ui.painter().line_segment([place(0.0), place(1.0)], line);
    if YuragiMotion::is_reduced(ui.ctx()) {
        const MOMENTS: u8 = 10;
        for moment in 0..=MOMENTS {
            let done = curve.at(f32::from(moment) / f32::from(MOMENTS));
            ui.painter().circle_filled(place(done), radius / 2.0, colors.accent.rest);
        }
        return;
    }
    let whole = f64::from(YuragiMotion::NORMAL + YuragiMotion::REST);
    let time = ui.input(|input| input.time).rem_euclid(whole) / f64::from(YuragiMotion::NORMAL);
    ui.painter().circle_filled(place(curve.at(small(time))), radius, colors.accent.rest);
    ui.ctx().request_repaint();
}

#[expect(clippy::cast_possible_truncation, reason = "a small number of seconds")]
const fn small(time: f64) -> f32 {
    time as f32
}
