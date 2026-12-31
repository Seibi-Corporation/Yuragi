use egui::emath::GuiRounding as _;
use egui::{Response, Stroke, StrokeKind, Ui};

use crate::core::theme::{YuragiBorders, YuragiColors, YuragiSpacing};

/// Shows where the keyboard is: a line around a control, a little apart.
/// egui gives the focus only to the keyboard, so a click never shows it.
pub struct YuragiFocusRing;

impl YuragiFocusRing {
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
            ui.scroll_to_rect(response.rect.expand(YuragiSpacing::GAP_32), None);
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
