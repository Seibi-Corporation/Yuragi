use egui::{Area, Context, Frame, Id, Order, Rect, ScrollArea, Stroke, Ui, vec2};

use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::{YuragiIconButton, YuragiText};
use crate::core::widgets::{YuragiScroll, YuragiScrollEdge};

/// A card over the canvas, at its side. In a narrow one it goes above, and it
/// leaves half of the canvas for the drawing. Says if it is still open.
pub fn show(
    ctx: &Context,
    texts: &YuragiTexts,
    state: &mut EditorState,
    (title, view): (&str, Rect),
    content: impl FnOnce(&mut Ui, &YuragiTexts, &mut EditorState),
) -> bool {
    let colors = YuragiColors::of(ctx);
    let frame = Frame::new()
        .fill(colors.surface)
        .stroke(Stroke::new(YuragiBorders::THIN, colors.border))
        .corner_radius(YuragiRadius::PANEL)
        .inner_margin(YuragiSpacing::GAP_12);
    let gap = YuragiSpacing::GAP_12;
    let width = YuragiSizes::SEEK.min(view.width() - 2.0 * (gap + gap));
    let is_beside = view.width() - width > YuragiSizes::CARD_BESIDE;
    let room = if is_beside { view.height() } else { view.height() / 2.0 };
    let tall = (room - 2.0 * (gap + gap)).min(YuragiSizes::REVIEW);
    let area = Area::new(Id::unique("yuragi_side_card")).order(Order::Middle).constrain_to(view);
    let mut is_open = true;
    let card = area.fixed_pos(view.left_top() + vec2(gap, gap)).show(ctx, |ui| {
        frame.show(ui, |ui| {
            ui.set_width(width);
            ui.set_max_height(tall.max(YuragiSizes::CONTROL));
            let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
            let area = ScrollArea::vertical().auto_shrink([false, true]);
            let tall = tall.max(YuragiSizes::CONTROL);
            YuragiScroll::show_to(YuragiScrollEdge::Both, area, tall, ui, |ui| {
                inset.show(ui, |ui| {
                    is_open = head(ui, texts, title);
                    content(ui, texts, state);
                });
            });
        });
    });
    let place = card.response.rect;
    state.camera.set_free(if is_beside {
        view.with_min_x(place.right())
    } else {
        view.with_min_y(place.bottom())
    });
    is_open
}

fn head(ui: &mut Ui, texts: &YuragiTexts, title: &str) -> bool {
    let mut is_open = true;
    ui.horizontal(|ui| {
        YuragiText::new(title, YuragiTypography::TITLE_3).show(ui);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let close = YuragiIconButton::new(YuragiIcons::CLOSE, texts.common_close);
            is_open = !close.show(ui).clicked();
        });
    });
    is_open
}
