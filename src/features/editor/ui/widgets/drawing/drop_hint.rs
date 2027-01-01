use egui::{Align2, LayerId, Order, Rect, Stroke, StrokeKind, Ui};

use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiMotion, YuragiRadius, YuragiSpacing, YuragiTypography,
};

/// Says that a file can be let go here.
pub struct DropHint;

impl DropHint {
    pub fn show(ui: &Ui, texts: &YuragiTexts, view: Rect) {
        let colors = YuragiColors::of(ui.ctx());
        let layer = LayerId::new(Order::Foreground, egui::Id::unique("yuragi_drop_hint"));
        let painter = ui.ctx().layer_painter(layer);
        let area = view.shrink(YuragiSpacing::GAP_12);
        let line = Stroke::new(YuragiBorders::THICK, colors.selection);
        let veil = colors.selection.gamma_multiply(YuragiMotion::FLASH / 2.0);
        painter.rect(area, YuragiRadius::PANEL, veil, line, StrokeKind::Inside);
        let font = YuragiTypography::TITLE_3.font();
        let words = painter.layout_no_wrap(texts.editor_let_go.to_owned(), font, colors.text);
        let place = Align2::CENTER_CENTER.anchor_size(area.center(), words.size());
        let card = place.expand(YuragiSpacing::GAP_12);
        let border = Stroke::new(YuragiBorders::THIN, colors.border);
        painter.rect(card, YuragiRadius::CONTROL, colors.surface, border, StrokeKind::Inside);
        painter.galley(place.min, words, colors.text);
    }
}
