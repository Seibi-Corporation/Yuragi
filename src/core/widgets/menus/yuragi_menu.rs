use egui::{
    Frame, Key, LayerId, Modifiers, Popup, PopupCloseBehavior, RectAlign, Response, ScrollArea,
    Stroke, Ui,
};

use crate::core::theme::{YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing};
use crate::core::widgets::layout::{YuragiScroll, YuragiScrollEdge};

/// A panel that opens under a button and closes with a click outside or with
/// Escape. When it has more than what fits, its edge fades to say so.
pub struct YuragiMenu;

impl YuragiMenu {
    pub fn show(button: &Response, content: impl FnOnce(&mut Ui)) {
        Self::show_wide(button, YuragiSizes::MENU, content);
    }

    /// With a width of its own.
    pub fn show_wide(button: &Response, width: f32, content: impl FnOnce(&mut Ui)) {
        let colors = YuragiColors::of(&button.ctx);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.border))
            .corner_radius(YuragiRadius::PANEL)
            .inner_margin(YuragiSpacing::GAP_12);
        // The room under the button, so a small window never cuts the menu.
        let below = button.ctx.content_rect().bottom() - button.rect.bottom();
        let above = button.rect.top() - button.ctx.content_rect().top();
        // Where there is more room, when under the button there is little.
        let goes_up = below < YuragiSizes::MENU_TALL && above > below;
        let (room, align) =
            if goes_up { (above, RectAlign::TOP_END) } else { (below, RectAlign::BOTTOM_END) };
        let room = room - 2.0 * YuragiSpacing::GAP_12 - YuragiSpacing::GAP_16;
        let id = Popup::default_response_id(button);
        let was_open = Popup::is_id_open(&button.ctx, id);
        let menu = Popup::from_toggle_button_response(button)
            .align(align)
            .align_alternatives(&[])
            .gap(YuragiSpacing::GAP_4)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .width(width)
            .frame(frame)
            .show(|ui| {
                let tall = room.min(YuragiSizes::MENU_TALL);
                let (edge, scroll) = (YuragiScrollEdge::Both, ScrollArea::vertical());
                YuragiScroll::show_to(edge, scroll, tall, ui, |ui| {
                    // Room for the focus ring, which the edge would cut.
                    Frame::new().inner_margin(YuragiSpacing::GAP_4).show(ui, content);
                });
            });
        if let Some(menu) = menu
            && Self::was_left(button, menu.response.layer_id)
        {
            Self::close(button);
        }
        if was_open && !Popup::is_id_open(&button.ctx, id) {
            // Escape only closes the menu, and nothing under it.
            button.ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        }
    }

    /// Closes the menu of a button.
    pub fn close(button: &Response) {
        Popup::close_id(&button.ctx, Popup::default_response_id(button));
    }

    /// The keyboard went on to something else, which the menu could cover.
    fn was_left(button: &Response, menu: LayerId) -> bool {
        let focused = button.ctx.memory(egui::Memory::focused).filter(|id| *id != button.id);
        let focused = focused.and_then(|id| button.ctx.read_response(id));
        focused.is_some_and(|response| response.layer_id != menu)
    }
}
