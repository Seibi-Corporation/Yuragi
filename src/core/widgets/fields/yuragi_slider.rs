use egui::epaint::{Vertex, WHITE_UV};
use egui::{
    Color32, EventFilter, Key, Mesh, Modifiers, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, pos2, vec2,
};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiTypography,
};
use crate::core::widgets::interaction::YuragiFocusRing;
use crate::core::widgets::text::YuragiText;

/// A value from 0 to 1 over a band of color. It is pulled, or the arrows move
/// it: a little, and with Shift a lot.
#[must_use]
pub struct YuragiSlider<'a> {
    label: &'a str,
}

/// How many pieces a band has.
const PIECES: u8 = 24;

impl<'a> YuragiSlider<'a> {
    pub const fn new(label: &'a str) -> Self {
        Self { label }
    }

    /// `color` is the one of each place of the band.
    pub fn show(self, ui: &mut Ui, value: &mut f32, color: impl Fn(f32) -> Color32) -> Response {
        let colors = YuragiColors::of(ui.ctx());
        YuragiText::new(self.label, YuragiTypography::CAPTION).color(colors.muted).show(ui);
        let size = vec2(ui.available_width(), YuragiSizes::CONTROL_SMALL);
        let (place, mut response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let knob = YuragiSizes::SLIDER_KNOB;
        let track = place.shrink2(vec2(knob / 2.0, (size.y - YuragiSizes::SLIDER) / 2.0));
        let was = *value;
        if let Some(pointer) = response.interact_pointer_pos() {
            *value = (pointer.x - track.left()) / track.width();
        }
        if response.has_focus() {
            *value += by_arrows(ui, response.id);
        }
        *value = value.clamp(0.0, 1.0);
        if (*value - was).abs() > f32::EPSILON {
            response.mark_changed();
        }
        band(ui, track, color);
        let line = Stroke::new(YuragiBorders::THIN, colors.border);
        ui.painter().rect_stroke(track, 0.0, line, StrokeKind::Outside);
        let center = pos2(egui::lerp(track.x_range(), *value), track.center().y);
        let handle = Rect::from_center_size(center, vec2(knob, size.y));
        let line = Stroke::new(YuragiBorders::THICK, colors.text);
        ui.painter().rect(handle, YuragiRadius::CONTROL, colors.surface, line, StrokeKind::Inside);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
        let percent = f64::from(*value * YuragiMotion::HUNDRED).round();
        response.widget_info(|| WidgetInfo::slider(true, percent, self.label));
        response
    }
}

fn band(ui: &Ui, track: Rect, color: impl Fn(f32) -> Color32) {
    let mut mesh = Mesh::default();
    for piece in 0..=PIECES {
        let along = f32::from(piece) / f32::from(PIECES);
        let x = egui::lerp(track.x_range(), along);
        for y in [track.top(), track.bottom()] {
            mesh.vertices.push(Vertex { pos: pos2(x, y), uv: WHITE_UV, color: color(along) });
        }
        if piece > 0 {
            let last = u32::from(piece) * 2;
            mesh.add_triangle(last - 2, last - 1, last);
            mesh.add_triangle(last - 1, last, last + 1);
        }
    }
    ui.painter().add(mesh);
}

fn by_arrows(ui: &Ui, id: egui::Id) -> f32 {
    let filter =
        EventFilter { horizontal_arrows: true, vertical_arrows: true, ..EventFilter::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
    let [little, lot] = YuragiMotion::SLIDER_STEPS;
    let mut by = 0.0;
    ui.input_mut(|input| {
        for (modifiers, step) in [(Modifiers::SHIFT, lot), (Modifiers::NONE, little)] {
            for (key, way) in [
                (Key::ArrowRight, 1.0),
                (Key::ArrowUp, 1.0),
                (Key::ArrowLeft, -1.0),
                (Key::ArrowDown, -1.0),
            ] {
                if input.consume_key(modifiers, key) {
                    by += step * way;
                }
            }
        }
    });
    by
}
