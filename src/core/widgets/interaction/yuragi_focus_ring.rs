use egui::emath::GuiRounding as _;
use egui::{Align, Color32, Response, Stroke, StrokeKind, Ui, vec2};

use crate::core::theme::{YuragiBorders, YuragiColors, YuragiSpacing};

/// Shows where the keyboard is: a line around a control, a little apart.
/// egui gives the focus only to the keyboard, so a click never shows it.
pub struct YuragiFocusRing;

impl YuragiFocusRing {
    /// The same over a drawing: a band of its background on both sides keeps
    /// the ring apart from any line that crosses it.
    pub fn show_over_drawing(
        ui: &Ui,
        response: &Response,
        corner_radius: f32,
        background: Color32,
    ) {
        if response.has_focus() {
            let edge = response.rect.round_to_pixels(ui.pixels_per_point());
            let band = Stroke::new(YuragiBorders::FOCUS_BAND, background);
            let middle = YuragiBorders::FOCUS_OFFSET + YuragiBorders::FOCUS_RING / 2.0;
            ui.painter().rect_stroke(
                edge.expand(middle),
                corner_radius + middle,
                band,
                StrokeKind::Middle,
            );
        }
        Self::show(ui, response, corner_radius);
    }

    /// Paints the ring when the control has the focus, and brings it into view.
    pub fn show(ui: &Ui, response: &Response, corner_radius: f32) {
        if !response.has_focus() {
            return;
        }
        // On whole pixels: between two, the line gets blurry and loses contrast.
        let edge = response.rect.round_to_pixels(ui.pixels_per_point());
        let ring = edge.expand(YuragiBorders::FOCUS_OFFSET);
        if response.gained_focus() {
            // Past the edge of a scroll, where its content fades out.
            // In a small one, as far from one edge as from the other.
            let spare = (ui.clip_rect().height() - response.rect.height()) / 2.0;
            let away = YuragiSpacing::GAP_32.min(spare.max(YuragiBorders::FOCUS_OUTSET));
            // Where it only just fits, in the middle: both of its edges are seen.
            let align = (spare < YuragiSpacing::GAP_32).then_some(Align::Center);
            ui.scroll_to_rect(response.rect.expand2(vec2(YuragiSpacing::GAP_32, away)), align);
        }
        let color = YuragiColors::of(ui.ctx()).focus_ring;
        ui.painter().rect_stroke(
            ring,
            corner_radius + YuragiBorders::FOCUS_OFFSET,
            Stroke::new(YuragiBorders::FOCUS_RING, color),
            StrokeKind::Outside,
        );
    }
}
