use egui::text::{LayoutJob, TextWrapping};
use egui::{Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::super::super::data::models::Widget;
use super::super::state::{LibraryPage, LibraryState};
use super::canvas_overlay::picture_with_words;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTheme,
    YuragiTypography,
};
use crate::core::widgets::{YuragiFade, YuragiFocusRing};

/// The widgets as large cards. When some leave, the others glide to their new
/// places.
pub struct LibraryGrid;

impl LibraryGrid {
    /// The one that the person opened.
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        page: &mut LibraryPage,
        library: &LibraryState,
        shown: &[usize],
    ) -> Option<usize> {
        page.go_on(ui.ctx(), shown);
        let gap = YuragiSpacing::GAP_16;
        let width = ui.available_width();
        let mut columns = 1_u8;
        while f32::from(columns + 1) * (YuragiSizes::CARD + gap) - gap <= width {
            columns += 1;
        }
        let wide = (width + gap) / f32::from(columns) - gap;
        let card = vec2(wide, wide * YuragiSizes::CARD_TALL + words_height());
        let rows = shown.len().div_ceil(usize::from(columns));
        let rows: f32 = (0..rows).map(|_| card.y + gap).sum();
        let (area, _) = ui.allocate_exact_size(vec2(width, rows), Sense::hover());
        let corner = area.min;
        let mut opened = None;
        let mut goal = Vec2::ZERO;
        let mut column = 0;
        for index in shown {
            let Some(widget) = library.widgets().get(*index) else { continue };
            let place = page.place(ui.ctx(), *index, goal.to_pos2());
            let now = Rect::from_min_size(corner + place.to_vec2(), card);
            let response = ui.interact(
                Rect::from_min_size(corner + goal, card),
                egui::Id::unique(("yuragi_card", *index)),
                Sense::click(),
            );
            if show_card(ui, texts, widget, &response, now) {
                opened = Some(*index);
            }
            column += 1;
            goal.x += card.x + gap;
            if column == columns {
                column = 0;
                goal = vec2(0.0, goal.y + card.y + gap);
            }
        }
        opened
    }
}

/// The name, and what it is, under the drawing.
fn words_height() -> f32 {
    YuragiTypography::LABEL.line + YuragiTypography::CAPTION.line + 2.0 * YuragiSpacing::GAP_8
}

fn show_card(
    ui: &Ui,
    texts: &YuragiTexts,
    widget: &Widget,
    response: &Response,
    place: Rect,
) -> bool {
    let about = about(widget, texts);
    let name = texts.library_open_named(&widget.name, &about);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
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
    picture_with_words(&painter, &widget.content, drawing, YuragiTheme::current(ui.ctx()));

    let mut top = words + YuragiSpacing::GAP_4;
    for (text, font, color) in [
        (&widget.name, YuragiTypography::LABEL, colors.text),
        (&about, YuragiTypography::CAPTION, colors.muted),
    ] {
        let mut line = LayoutJob::simple_singleline(text.clone(), font.font(), color);
        line.wrap = TextWrapping::truncate_at_width(place.width() - 2.0 * YuragiSpacing::GAP_12);
        let line = ui.painter().layout_job(line);
        ui.painter().galley(pos2(place.left() + YuragiSpacing::GAP_12, top), line, color);
        top += font.line;
    }
    YuragiFocusRing::show(ui, response, YuragiRadius::CONTROL);
    response.clicked()
}

/// Its group, how many shapes it has, and if it moves.
fn about(widget: &Widget, texts: &YuragiTexts) -> String {
    let count = widget.content.shapes().len();
    let mut about = if count == 1 {
        texts.library_one_shape.to_owned()
    } else {
        texts.library_shapes(&count.to_string())
    };
    if widget.is_alive() {
        about = texts.library_alive(&about);
    }
    about
}
