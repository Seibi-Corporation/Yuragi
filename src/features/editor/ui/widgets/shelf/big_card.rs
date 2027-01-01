use egui::text::{LayoutJob, TextWrapping};
use egui::{Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::super::super::super::data::models::Diagram;
use super::super::drawing::canvas_overlay::picture_with_words;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTheme,
    YuragiTypography,
};
use crate::core::widgets::{YuragiFade, YuragiFocusRing};

/// A diagram as a large card, that opens it.
pub struct BigCard<'a> {
    pub name: &'a str,
    /// A line under its name.
    pub about: &'a str,
    /// What a screen reader says.
    pub label: &'a str,
    pub content: &'a Diagram,
}

impl BigCard<'_> {
    /// How many go in a line, and how large each one is.
    pub fn columns(width: f32) -> (u8, Vec2) {
        let gap = YuragiSpacing::GAP_16;
        let mut columns = 1_u8;
        while f32::from(columns + 1) * (YuragiSizes::CARD + gap) - gap <= width {
            columns += 1;
        }
        (columns, Self::size(width, columns))
    }

    fn size(width: f32, columns: u8) -> Vec2 {
        let gap = YuragiSpacing::GAP_16;
        let wide = (width + gap) / f32::from(columns) - gap;
        vec2(wide, wide * YuragiSizes::CARD_TALL + words_height())
    }

    /// Several of them, in lines. Gives the one that was pressed.
    pub fn grid(ui: &mut Ui, cards: &[BigCard<'_>]) -> Option<usize> {
        let width = ui.available_width();
        // Six of them are two whole lines.
        let columns = Self::columns(width).0.min(YuragiSizes::CARDS_ACROSS);
        let size = Self::size(width, columns);
        let gap = YuragiSpacing::GAP_16;
        let mut pressed = None;
        for (row, line) in cards.chunks(usize::from(columns)).enumerate() {
            let all = vec2(width, size.y);
            let (area, _) = ui.allocate_exact_size(all, Sense::hover());
            let mut left = area.left();
            for (column, card) in line.iter().enumerate() {
                let place = Rect::from_min_size(pos2(left, area.top()), size);
                let id = ui.scope_id().with(("yuragi_card", row, column));
                let response = ui.interact(place, id, Sense::click());
                if card.show(ui, &response, place) {
                    pressed = Some(row * usize::from(columns) + column);
                }
                left += size.x + gap;
            }
            ui.add_space(gap - ui.spacing().item_spacing.y);
        }
        pressed
    }

    /// Paints it in a place, and says if it was pressed.
    pub fn show(&self, ui: &Ui, response: &Response, place: Rect) -> bool {
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, self.label));
        if response.gained_focus() {
            // With its focus ring.
            ui.scroll_to_rect(response.rect.expand(YuragiSpacing::GAP_32), None);
        }
        if !ui.is_rect_visible(place) {
            return response.clicked();
        }
        let colors = YuragiColors::of(ui.ctx());
        let over = YuragiFade::part(response, "over", response.hovered() || response.has_focus());
        let line = egui::lerp(YuragiBorders::THIN..=YuragiBorders::THICK, over);
        let border = Stroke::new(line, colors.border.lerp_to_gamma(colors.text, over));
        let fill = YuragiFade::color(response, colors.surface, colors.surface, colors.pressed);
        ui.painter().rect(place, YuragiRadius::CONTROL, fill, border, StrokeKind::Inside);

        let words = place.bottom() - words_height();
        let window = Rect::from_min_max(place.min, pos2(place.right(), words));
        let window = window.shrink(YuragiSpacing::GAP_8);
        ui.painter().rect_filled(window, YuragiRadius::CONTROL, colors.background);
        let drawing = window.shrink(YuragiSpacing::GAP_12);
        let drawing = drawing.scale_from_center(1.0 + YuragiSizes::CARD_GROWS * over);
        let painter = ui.painter().with_clip_rect(window.intersect(ui.clip_rect()));
        picture_with_words(&painter, self.content, drawing, YuragiTheme::current(ui.ctx()));

        let mut top = words + YuragiSpacing::GAP_4;
        for (text, font, color) in [
            (self.name, YuragiTypography::LABEL, colors.text),
            (self.about, YuragiTypography::CAPTION, colors.muted),
        ] {
            let mut line = LayoutJob::simple_singleline(text.to_owned(), font.font(), color);
            line.wrap =
                TextWrapping::truncate_at_width(place.width() - 2.0 * YuragiSpacing::GAP_12);
            let line = ui.painter().layout_job(line);
            ui.painter().galley(pos2(place.left() + YuragiSpacing::GAP_12, top), line, color);
            top += font.line;
        }
        YuragiFocusRing::show(ui, response, YuragiRadius::CONTROL);
        response.clicked()
    }
}

/// The name, and what it is, under the drawing.
fn words_height() -> f32 {
    YuragiTypography::LABEL.line + YuragiTypography::CAPTION.line + 2.0 * YuragiSpacing::GAP_8
}
