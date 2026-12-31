use egui::Ui;

use super::super::super::data::models::{Chip, ChipKind, Shape, Signal, WaveForm};
use super::super::state::EditorState;
use super::chip_names::wave_name;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiChoice, YuragiChoiceGroup, YuragiNumberField, YuragiSelect, YuragiText,
};

/// What can be set in a part that works with signals.
pub struct ChipFields;

impl ChipFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let Some(was) = shape.chip else { return };
        let mut chip = was;
        if chip.kind.has_inputs() {
            let most = f32::from(Chip::MOST_INPUTS);
            whole(ui, texts.chips_inputs, &mut chip.inputs, [2.0, most]);
        }
        if chip.kind.has_bits() {
            let most = f32::from(Signal::MOST_BITS);
            whole(ui, texts.chips_bits, &mut chip.bits, [1.0, most]);
        }
        let width = ui.available_width();
        if chip.kind.has_hertz() {
            YuragiNumberField::new(texts.chips_hertz, width)
                .least(Chip::SLOWEST)
                .most(Chip::FASTEST)
                .decimals(2)
                .show(ui, &mut chip.hertz);
        }
        if chip.kind == ChipKind::Wave {
            let waves =
                WaveForm::ALL.map(|value| YuragiChoice { value, label: wave_name(value, texts) });
            if let Some(wave) = YuragiSelect::new(texts.chips_form, &waves).show(ui, chip.wave) {
                chip.wave = wave;
            }
        }
        if chip.kind == ChipKind::Constant {
            value(ui, texts, &mut chip);
        }
        if chip.kind.has_shape() {
            ui.add_space(YuragiSpacing::GAP_4);
            let looks = [
                YuragiChoice { value: false, label: texts.chips_own_shape },
                YuragiChoice { value: true, label: texts.chips_box },
            ];
            let group = YuragiChoiceGroup::new(texts.chips_look, &looks);
            if let Some(is_box) = group.show(ui, chip.is_box) {
                chip.is_box = is_box;
            }
        }
        if chip.kind == ChipKind::Tunnel {
            let muted = YuragiColors::of(ui.ctx()).muted;
            let hint = YuragiText::new(texts.chips_tunnel_hint, YuragiTypography::CAPTION);
            hint.color(muted).show(ui);
        }
        if chip != was {
            state.set_chip(shape.id, chip);
        }
    }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "inside its limits")]
fn whole(ui: &mut Ui, label: &str, number: &mut u8, [least, most]: [f32; 2]) {
    let width = ui.available_width();
    let mut shown = f32::from(*number);
    let field = YuragiNumberField::new(label, width).least(least).most(most);
    if field.show(ui, &mut shown).changed() {
        *number = shown.round() as u8;
    }
}

/// The number of a constant, which fits in its bits.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a field shows this many digits"
)]
fn value(ui: &mut Ui, texts: &YuragiTexts, chip: &mut Chip) {
    let most = Signal::mask(chip.bits);
    let mut shown = chip.value as f32;
    let width = ui.available_width();
    let field = YuragiNumberField::new(texts.chips_value, width).least(0.0).most(most as f32);
    if field.show(ui, &mut shown).changed() {
        chip.value = (shown.round() as u64).min(most);
    }
}
