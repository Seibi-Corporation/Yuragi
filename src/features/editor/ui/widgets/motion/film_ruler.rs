use egui::{
    Align2, CursorIcon, EventFilter, Id, Key, Rangef, Rect, Sense, Stroke, Ui, WidgetInfo, pos2,
    vec2,
};

use super::super::super::super::data::models::Film;
use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes,
    YuragiTypography,
};
use crate::core::widgets::YuragiFocusRing;

/// Where each moment of the timeline is in the panel.
#[derive(Debug, Clone, Copy)]
pub struct FilmRuler {
    /// The room of the stretch that is seen.
    pub area: Rect,
    /// Where it starts, and how long it is.
    pub start: f32,
    pub seconds: f32,
}

/// The steps between two numbers, in seconds.
const STEPS: [u16; 9] = [1, 2, 5, 10, 30, 60, 120, 300, 600];

impl FilmRuler {
    pub fn x(&self, time: f32) -> f32 {
        egui::lerp(self.area.x_range(), (time - self.start) / self.seconds)
    }

    pub fn time(&self, x: f32) -> f32 {
        self.start + (x - self.area.left()) / self.scale()
    }

    /// How wide a second is.
    pub fn scale(&self) -> f32 {
        self.area.width() / self.seconds
    }

    /// The numbers, and the knob that says what moment is seen.
    pub fn show(&self, ui: &Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let colors = YuragiColors::of(ui.ctx());
        let painter = ui.painter();
        let step = STEPS.into_iter().map(f32::from);
        let step = step.into_iter().find(|step| step * self.scale() >= YuragiSizes::FILM_TICK);
        let step = step.unwrap_or(self.seconds);
        let mut index = (self.start / step).ceil() as u16;
        while f32::from(index) * step <= self.start + self.seconds {
            let time = f32::from(index) * step;
            let x = self.x(time);
            let line = Stroke::new(YuragiBorders::THIN, colors.divider);
            painter.vline(x, self.area.center().y..=self.area.bottom() - RING_ROOM, line);
            let place = pos2(x + YuragiCanvas::LIGHT_GAP * 2.0, self.area.center().y);
            let font = YuragiTypography::CAPTION.font();
            if x + YuragiSizes::FILM_TICK / 2.0 <= self.area.right() {
                painter.text(place, Align2::LEFT_CENTER, time.to_string(), font, colors.muted);
            }
            index += 1;
        }
        self.stops(ui, state);
        let id = Id::unique("yuragi_film_moment");
        let response = ui.interact(self.area, id, Sense::click_and_drag());
        if let Some(place) = response.interact_pointer_pos()
            && response.is_pointer_button_down_on()
        {
            state.go_to(self.time(place.x));
        } else if response.has_focus() {
            state.reveal_moment(state.reel.time);
        }
        if response.double_clicked() {
            state.toggle_stop();
        }
        if response.hovered() {
            ui.set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        response.widget_info(|| {
            WidgetInfo::slider(true, f64::from(state.reel.time), texts.motion_film_moment)
        });
        if response.has_focus() {
            let filter = EventFilter { horizontal_arrows: true, ..Default::default() };
            ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
            if let Some(by) = steps(ui) {
                state.go_to(state.reel.time + by);
            }
            let (home, end) =
                ui.input(|input| (input.key_pressed(Key::Home), input.key_pressed(Key::End)));
            let adds = ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, Key::Enter));
            if adds {
                state.toggle_stop();
            }
            if home {
                state.go_to(0.0);
            }
            if end {
                state.go_to(Film::LONGEST);
            }
        }
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    }

    /// A little flag where it waits for who presents. It goes to the left: the
    /// number of the second is on the right.
    fn stops(&self, ui: &Ui, state: &EditorState) {
        let color = YuragiColors::of(ui.ctx()).selection;
        let painter = self.painter(ui);
        let size = YuragiSizes::FILM_EDGE;
        for stop in &state.diagram().film().stops {
            let foot = pos2(self.x(*stop), self.area.bottom());
            let top = foot - vec2(0.0, self.area.height() / 2.0 + size);
            painter.line_segment([foot, top], Stroke::new(YuragiCanvas::CONNECTOR, color));
            let flag = [top, top + vec2(-size, size / 2.0), top + vec2(0.0, size)];
            painter.add(egui::Shape::convex_polygon(flag.to_vec(), color, Stroke::NONE));
        }
    }

    /// How far a place is from the first moment, that can be out of view.
    pub fn x_from_start(&self, x: f32) -> f32 {
        x - self.x(0.0)
    }

    /// Paints only in the stretch: a piece that goes on is cut there.
    pub fn painter(&self, ui: &Ui) -> egui::Painter {
        let seen = self.area.expand(1.0).x_range();
        let clip = Rect::from_x_y_ranges(seen, ui.clip_rect().y_range());
        ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()))
    }

    /// Where the ring of the piece with the focus is, from top to bottom.
    fn gaps(&self, ui: &Ui, x: f32) -> Vec<Rangef> {
        let focused = ui.memory(egui::Memory::focused);
        let piece = focused.and_then(|id| ui.ctx().read_response(id)).map(|one| one.rect);
        // The one of the knob itself.
        if piece == Some(self.area) {
            return vec![Rangef::new(self.area.bottom(), self.area.bottom() + RING_ROOM)];
        }
        let is_under = |piece: &Rect| {
            let is_crossed = piece.expand(RING_ROOM).x_range().contains(x);
            is_crossed && piece.top() > self.area.bottom() - RING_ROOM
        };
        let Some(piece) = piece.filter(is_under) else { return Vec::new() };
        let ring = piece.expand(RING_ROOM).y_range();
        if piece.width() < YuragiSizes::FILM_ROW {
            return vec![ring];
        }
        vec![Rangef::new(ring.min, piece.top()), Rangef::new(piece.bottom(), ring.max)]
    }

    /// The line of the moment, over everything.
    pub fn moment(&self, ui: &Ui, time: f32, bottom: f32) {
        let color = YuragiColors::of(ui.ctx()).selection;
        let x = self.x(time);
        // Out of the stretch that is seen.
        if !self.area.expand(1.0).x_range().contains(x) {
            return;
        }
        let knob = Rect::from_center_size(
            pos2(x, self.area.bottom() - YuragiSizes::FILM_EDGE),
            vec2(YuragiSizes::FILM_EDGE, YuragiSizes::FILM_EDGE * 2.0),
        );
        let line = Stroke::new(YuragiCanvas::CONNECTOR, color);
        // It opens for the ring of a piece, or it would cross it.
        let mut from = knob.bottom();
        for gap in self.gaps(ui, x) {
            if gap.min > from && gap.min < bottom {
                ui.painter().vline(x, from..=gap.min, line);
            }
            from = from.max(gap.max);
        }
        if from < bottom {
            ui.painter().vline(x, from..=bottom, line);
        }
        ui.painter().rect_filled(knob, YuragiSizes::FILM_EDGE / 2.0, color);
    }
}

/// The ring of a piece, and a little of what is beside it.
const RING_ROOM: f32 = YuragiBorders::FOCUS_BAND + YuragiBorders::FOCUS_OFFSET;

/// How far the arrows ask to go: one picture, or ten with Shift.
pub fn steps(ui: &Ui) -> Option<f32> {
    ui.input(|input| {
        let right = input.key_pressed(Key::ArrowRight);
        let left = input.key_pressed(Key::ArrowLeft);
        let count = if input.modifiers.shift { YuragiMotion::FILM_STRIDE } else { 1.0 };
        match (left, right) {
            (true, false) => Some(-Film::FRAME * count),
            (false, true) => Some(Film::FRAME * count),
            _ => None,
        }
    })
}
