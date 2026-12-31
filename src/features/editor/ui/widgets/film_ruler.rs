use egui::{
    Align2, CursorIcon, EventFilter, Id, Key, Rect, Sense, Stroke, Ui, WidgetInfo, pos2, vec2,
};

use super::super::super::data::models::Film;
use super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes,
    YuragiTypography,
};
use crate::core::widgets::YuragiFocusRing;

/// Where each moment of the timeline is in the panel.
#[derive(Debug, Clone, Copy)]
pub struct FilmRuler {
    /// The room of the times, from the first moment to the last one.
    pub area: Rect,
    pub seconds: f32,
}

/// The steps between two numbers, in seconds.
const STEPS: [u16; 9] = [1, 2, 5, 10, 30, 60, 120, 300, 600];

impl FilmRuler {
    pub fn x(&self, time: f32) -> f32 {
        egui::lerp(self.area.x_range(), time / self.seconds)
    }

    pub fn time(&self, x: f32) -> f32 {
        (x - self.area.left()) / self.scale()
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
        let mut time = 0.0;
        let mut index = 0_u16;
        while time <= self.seconds {
            let x = self.x(time);
            let line = Stroke::new(YuragiBorders::THIN, colors.divider);
            painter.vline(x, self.area.center().y..=self.area.bottom(), line);
            let place = pos2(x + YuragiCanvas::LIGHT_GAP * 2.0, self.area.center().y);
            let font = YuragiTypography::CAPTION.font();
            if x + YuragiSizes::FILM_TICK / 2.0 <= self.area.right() {
                painter.text(place, Align2::LEFT_CENTER, time.to_string(), font, colors.muted);
            }
            index += 1;
            time = f32::from(index) * step;
        }
        let id = Id::unique("yuragi_film_moment");
        let response = ui.interact(self.area, id, Sense::click_and_drag());
        if let Some(place) = response.interact_pointer_pos()
            && response.is_pointer_button_down_on()
        {
            state.go_to(self.time(place.x));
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
            if home {
                state.go_to(0.0);
            }
            if end {
                state.go_to(self.seconds);
            }
        }
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    }

    /// The line of the moment, over everything.
    pub fn moment(&self, ui: &Ui, time: f32, bottom: f32) {
        let color = YuragiColors::of(ui.ctx()).selection;
        let x = self.x(time);
        let knob = Rect::from_center_size(
            pos2(x, self.area.bottom() - YuragiSizes::FILM_EDGE),
            vec2(YuragiSizes::FILM_EDGE, YuragiSizes::FILM_EDGE * 2.0),
        );
        let line = Stroke::new(YuragiCanvas::CONNECTOR, color);
        ui.painter().vline(x, knob.bottom()..=bottom, line);
        ui.painter().rect_filled(knob, YuragiSizes::FILM_EDGE / 2.0, color);
    }
}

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
