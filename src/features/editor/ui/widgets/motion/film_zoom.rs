use egui::{
    CursorIcon, EventFilter, Id, Rangef, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};

use super::super::super::state::EditorState;
use super::film_ruler::steps;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes,
};
use crate::core::widgets::YuragiFocusRing;

/// The whole timeline in a bar, with the stretch that is seen. Its middle takes
/// it along, and its two handles make it shorter or longer.
pub struct FilmZoom;

impl FilmZoom {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, wide: Rangef) {
        let size = vec2(ui.available_width(), YuragiSizes::FILM_ZOOM);
        let (row, _) = ui.allocate_exact_size(size, Sense::hover());
        let all = state.diagram().film().seconds;
        let [from, to] = state.film_view();
        let x = |time: f32| egui::lerp(wide, time / all);
        let seconds = all / wide.span();
        let colors = YuragiColors::of(ui.ctx());
        let groove = Rect::from_x_y_ranges(wide, row.y_range()).shrink2(vec2(0.0, GROOVE));
        let radius = groove.height() / 2.0;
        ui.painter().rect_filled(groove, radius, colors.divider);

        // Each handle has room for a finger, and they never go one over the other.
        let hit = YuragiSizes::FILM_ZOOM;
        let least = hit + hit + hit;
        let left = x(from).min(wide.max - least);
        let right = x(to).max(left + least);
        let thumb = Rect::from_x_y_ranges(left..=right, row.y_range());
        let middle = thumb.shrink2(vec2(hit, 0.0));
        let knob = YuragiSizes::FILM_HANDLE / 2.0;
        let grip = |x: f32| Rect::from_center_size(pos2(x, row.center().y), Vec2::splat(hit));
        let id = Id::unique("yuragi_film_view");
        let sense = Sense::click_and_drag();
        let whole = ui.interact(middle, id, sense);
        let ends = [
            ui.interact(grip(left + knob), id.with("from"), sense),
            ui.interact(grip(right - knob), id.with("to"), sense),
        ];
        let is_used = whole.hovered() || whole.dragged();
        let fill = if is_used { colors.pressed } else { colors.surface };
        let line = Stroke::new(YuragiBorders::THIN, colors.border);
        let inner = thumb.shrink2(vec2(0.0, GROOVE));
        ui.painter().rect(inner, radius, fill, line, StrokeKind::Inside);
        for end in &ends {
            let line = Stroke::new(YuragiCanvas::CONNECTOR, colors.text);
            let fill = if end.hovered() || end.dragged() { colors.surface } else { colors.text };
            ui.painter().circle(end.rect.center(), radius, fill, line);
        }

        let words =
            [texts.motion_film_view, texts.motion_film_view_from, texts.motion_film_view_to];
        for ((response, words), value) in
            [&whole, &ends[0], &ends[1]].into_iter().zip(words).zip([from, from, to])
        {
            response.widget_info(|| WidgetInfo::slider(true, f64::from(value), words));
            YuragiFocusRing::show(ui, response, YuragiRadius::CONTROL / 2.0);
        }
        if let Some(by) = moved(ui, &whole, seconds) {
            // To the end it stops, and does not get shorter.
            let by = by.clamp(-from, all - to);
            state.set_film_view([from + by, to + by]);
        }
        let least = YuragiMotion::FILM_LEAST_VIEW.min(all);
        if let Some(by) = moved(ui, &ends[0], seconds) {
            state.set_film_view([(from + by).clamp(0.0, to - least), to]);
        }
        if let Some(by) = moved(ui, &ends[1], seconds) {
            state.set_film_view([from, (to + by).clamp(from + least, all)]);
        }
        if whole.double_clicked() {
            state.set_film_view([0.0, all]);
        }
        let cursors = [CursorIcon::Grab, CursorIcon::ResizeHorizontal];
        if is_used {
            ui.set_cursor_icon(cursors[0]);
        } else if ends.iter().any(|end| end.hovered() || end.dragged()) {
            ui.set_cursor_icon(cursors[1]);
        }
    }
}

/// How much smaller than its row the bar is, at each side.
const GROOVE: f32 = YuragiSizes::FILM_HANDLE / 2.0;

/// How many seconds the pointer or the arrows took it.
fn moved(ui: &Ui, response: &Response, seconds: f32) -> Option<f32> {
    if response.dragged() {
        return Some(response.drag_delta().x * seconds).filter(|by| by.abs() > 0.0);
    }
    if !response.has_focus() {
        return None;
    }
    let filter = EventFilter { horizontal_arrows: true, ..Default::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
    steps(ui)
}
