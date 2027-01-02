use egui::{CentralPanel, Frame, ScrollArea, Ui};

use super::YuragiScroll;
use crate::core::theme::{YuragiColors, YuragiSizes, YuragiSpacing};

/// The frame of a screen: its background, its margins and one scroll, so
/// nothing is cut in a small window or with large text.
pub struct YuragiPage;

impl YuragiPage {
    /// `name` is the one of the screen: each keeps its own scroll.
    pub fn show<R>(ui: &mut Ui, name: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
        let background = YuragiColors::of(ui.ctx()).background;
        CentralPanel::default()
            .frame(Frame::new().fill(background))
            .show(ui, |ui| {
                let page = |ui: &mut Ui| {
                    ui.take_available_width();
                    let side = ((ui.available_width() - YuragiSizes::PAGE_MAX) / 2.0)
                        .max(YuragiSpacing::GAP_32);
                    let margin = egui::vec2(side, YuragiSpacing::GAP_32);
                    let width = ui.available_width() - 2.0 * side;
                    ui.add_space(margin.y);
                    let inner = ui.horizontal_top(|ui| {
                        ui.add_space(margin.x);
                        ui.vertical(|ui| {
                            ui.set_max_width(width);
                            content(ui)
                        })
                        .inner
                    });
                    ui.add_space(margin.y);
                    inner.inner
                };
                YuragiScroll::show(
                    ScrollArea::vertical().id_salt(name).auto_shrink(false),
                    ui,
                    page,
                )
                .inner
            })
            .inner
    }
}
