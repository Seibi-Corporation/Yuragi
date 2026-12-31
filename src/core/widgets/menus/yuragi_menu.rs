use egui::{
    Frame, LayerId, Popup, PopupCloseBehavior, RectAlign, Response, ScrollArea, Stroke, Ui,
};

use crate::core::theme::{YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing};

/// A panel that opens under a button and closes with a click outside or with
/// Escape. When it has more than what fits, its edge fades to say so.
pub struct YuragiMenu;

impl YuragiMenu {
    pub fn show(button: &Response, content: impl FnOnce(&mut Ui)) {
        let colors = YuragiColors::of(&button.ctx);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.border))
            .corner_radius(YuragiRadius::PANEL)
            .inner_margin(YuragiSpacing::GAP_12);
        // The room under the button, so a small window never cuts the menu.
        let below = button.ctx.content_rect().bottom() - button.rect.bottom();
        let room = below - 2.0 * YuragiSpacing::GAP_12 - YuragiSpacing::GAP_16;
        let menu = Popup::from_toggle_button_response(button)
            .align(RectAlign::BOTTOM_END)
            .gap(YuragiSpacing::GAP_4)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .width(YuragiSizes::MENU)
            .frame(frame)
            .show(|ui| {
                let scroll = ScrollArea::vertical().max_height(room.min(YuragiSizes::MENU_TALL));
                scroll.show(ui, |ui| {
                    // Room for the focus ring, which the edge would cut.
                    Frame::new().inner_margin(YuragiSpacing::GAP_4).show(ui, content);
                });
            });
        if let Some(menu) = menu
            && Self::was_left(button, menu.response.layer_id)
        {
            Popup::close_id(&button.ctx, Popup::default_response_id(button));
        }
    }

    /// The keyboard went on to something else, which the menu could cover.
    fn was_left(button: &Response, menu: LayerId) -> bool {
        let focused = button.ctx.memory(egui::Memory::focused).filter(|id| *id != button.id);
        let focused = focused.and_then(|id| button.ctx.read_response(id));
        focused.is_some_and(|response| response.layer_id != menu)
    }
}
