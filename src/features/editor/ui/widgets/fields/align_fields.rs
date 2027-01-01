use egui::Ui;

use super::super::super::super::data::services::Aligning;
use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiIconButton, YuragiText};

/// Several things in line, and the look of one for the others.
pub struct AlignFields;

impl AlignFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let count = state.unit_count();
        if count < 2 {
            return;
        }
        YuragiText::new(texts.order_align, YuragiTypography::LABEL).show(ui);
        buttons(ui, texts, state, &Aligning::SIDES);
        if count > 2 {
            YuragiText::new(texts.order_gaps, YuragiTypography::LABEL).show(ui);
            buttons(ui, texts, state, &Aligning::GAPS);
        }
        let same = YuragiButton::new(texts.order_same_size, YuragiButtonVariant::Secondary);
        if same.show(ui).clicked() {
            state.same_size();
        }
        ui.add_space(YuragiSpacing::GAP_16);
    }

    /// Takes a look from one and gives it to others.
    pub fn look(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        ui.add_space(YuragiSpacing::GAP_8);
        YuragiText::new(texts.order_look, YuragiTypography::LABEL).show(ui);
        ui.horizontal_wrapped(|ui| {
            let button = |label| YuragiButton::new(label, YuragiButtonVariant::Secondary);
            if button(texts.order_look_copy).show(ui).clicked() {
                state.copy_look();
            }
            let has_look = state.copied_look().is_some();
            if button(texts.order_look_paste).enabled(has_look).show(ui).clicked() {
                state.paste_look();
            }
        });
    }
}

fn buttons(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, all: &[Aligning]) {
    ui.horizontal_wrapped(|ui| {
        for aligning in all {
            let (icon, label) = match aligning {
                Aligning::Left => (YuragiIcons::ALIGN_LEFT, texts.order_left),
                Aligning::Center => (YuragiIcons::ALIGN_CENTER, texts.order_center),
                Aligning::Right => (YuragiIcons::ALIGN_RIGHT, texts.order_right),
                Aligning::Top => (YuragiIcons::ALIGN_TOP, texts.order_top),
                Aligning::Middle => (YuragiIcons::ALIGN_MIDDLE, texts.order_middle),
                Aligning::Bottom => (YuragiIcons::ALIGN_BOTTOM, texts.order_bottom),
                Aligning::Across => (YuragiIcons::GAPS_ACROSS, texts.order_across),
                Aligning::Down => (YuragiIcons::GAPS_DOWN, texts.order_down),
            };
            if YuragiIconButton::new(icon, label).outlined().show(ui).clicked() {
                state.align(*aligning);
            }
        }
    });
}
