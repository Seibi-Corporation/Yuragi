use egui::Ui;

use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiSizes, YuragiSpacing};

/// What draws a side of a window, and how tall its field is.
pub type Side<T> = fn(&mut Ui, &YuragiTexts, &mut T, f32);

/// What is written at one side, and what comes from it at the other. In a small
/// window, one over the other.
pub fn two_sides<T>(ui: &mut Ui, texts: &YuragiTexts, open: &mut T, sides: [Side<T>; 2]) {
    let gap = YuragiSpacing::GAP_16;
    let width = ui.available_width();
    let window = ui.ctx().content_rect().height();
    let [least, most] = YuragiSizes::FROM_TEXT_FIELD;
    let height = (window - YuragiSizes::FROM_TEXT_AROUND).clamp(least, most);
    if width < YuragiSizes::FROM_TEXT_COLUMNS {
        for side in sides {
            side(ui, texts, open, height);
            ui.add_space(YuragiSpacing::GAP_8);
        }
        return;
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for side in sides {
            ui.vertical(|ui| {
                ui.set_width((width - gap) / 2.0);
                side(ui, texts, open, height);
            });
        }
    });
}
