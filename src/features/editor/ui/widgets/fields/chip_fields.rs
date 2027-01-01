use egui::Ui;

use super::super::super::super::data::models::{Chip, ChipKind, Shape, ShiftWay, Signal, WaveForm};
use super::super::super::state::EditorState;
use super::super::names::chip_names::{shift_name, wave_name};
use super::cells_field::CellsField;
use super::code_field::CodeField;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiNumberField,
    YuragiSelect, YuragiText,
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
        if chip.kind.has_parts() {
            let most = f32::from(chip.bits.clamp(2, Chip::MOST_INPUTS));
            whole(ui, texts.chips_parts, &mut chip.inputs, [2.0, most]);
        }
        if chip.kind.has_bits() {
            let most = f32::from(chip.kind.most_bits());
            let least = if chip.kind.has_parts() { f32::from(chip.inputs) } else { 1.0 };
            let is_matrix = chip.kind == ChipKind::Matrix;
            let label = if is_matrix { texts.chips_columns } else { texts.chips_bits };
            whole(ui, label, &mut chip.bits, [least, most]);
        }
        numbers(ui, texts, &mut chip);
        let width = ui.available_width();
        if chip.kind.has_hertz() {
            YuragiNumberField::new(texts.chips_hertz, width)
                .least(Chip::SLOWEST)
                .most(Chip::FASTEST)
                .decimals(2)
                .show(ui, &mut chip.hertz);
        }
        if chip.kind == ChipKind::Buzzer {
            let [least, most] = Chip::TONES;
            let mut tone = chip.value as f32;
            let field = YuragiNumberField::new(texts.chips_tone, width).least(least).most(most);
            field.show(ui, &mut tone);
            chip.value = tone.round() as u64;
        }
        if matches!(chip.kind, ChipKind::Wave | ChipKind::Buzzer) {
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
        match chip.kind {
            ChipKind::Tunnel => {
                let sides = [
                    YuragiChoice { value: false, label: texts.chips_tunnel_left },
                    YuragiChoice { value: true, label: texts.chips_tunnel_right },
                ];
                let group = YuragiChoiceGroup::new(texts.chips_tunnel_side, &sides);
                if let Some(is_reversed) = group.show(ui, chip.is_reversed) {
                    chip.is_reversed = is_reversed;
                }
                hint(ui, texts.chips_tunnel_hint);
            }
            ChipKind::Buzzer => hint(ui, texts.chips_buzzer_hint),
            ChipKind::Alu => hint(ui, texts.chips_alu_hint),
            kind if kind.is_drawn_only() => hint(ui, texts.chips_drawn_hint),
            ChipKind::Own => {
                ui.add_space(YuragiSpacing::GAP_8);
                let out = YuragiButton::new(texts.chips_take_out, YuragiButtonVariant::Secondary);
                if out.show(ui).clicked() {
                    state.take_out(shape.id);
                }
            }
            _ => {}
        }
        if chip != was {
            state.set_chip(shape.id, chip);
        }
        if chip.kind.has_cells() {
            CellsField::show(ui, texts, state, shape);
        }
        if chip.kind == ChipKind::Cpu {
            CodeField::show(ui, texts, state, shape);
        }
    }
}

impl ChipFields {
    /// Turns the selected circuit into one part.
    pub fn part(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        if !state.can_make_part() {
            return;
        }
        ui.add_space(YuragiSpacing::GAP_12);
        let make = YuragiButton::new(texts.chips_make_part, YuragiButtonVariant::Secondary);
        if make.show(ui).clicked() {
            state.make_part();
        }
        hint(ui, texts.chips_make_part_hint);
    }
}

/// A few words below a field.
pub fn hint(ui: &mut Ui, words: &str) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(words, YuragiTypography::CAPTION).color(muted).show(ui);
}

/// What the choosers, the sums and the memories have.
fn numbers(ui: &mut Ui, texts: &YuragiTexts, chip: &mut Chip) {
    if let Some(most) = chip.kind.most_choice() {
        let ways = |chip: &Chip| chip.ways().to_string();
        let label = match chip.kind {
            ChipKind::Matrix => texts.chips_row_bits,
            ChipKind::Block => texts.chips_outputs,
            kind if kind.is_chooser() => texts.chips_choice_bits,
            _ => texts.chips_address_bits,
        };
        whole(ui, label, &mut chip.choice, [1.0, f32::from(most)]);
        if chip.kind == ChipKind::Block {
            return;
        }
        let ways = match chip.kind {
            ChipKind::Matrix => texts.chips_ways_rows(&ways(chip)),
            kind if kind.is_chooser() => texts.chips_ways_lines(&ways(chip)),
            _ => texts.chips_ways_words(&ways(chip)),
        };
        hint(ui, &ways);
    }
    if chip.kind == ChipKind::Extender {
        let most = f32::from(Signal::MOST_BITS);
        whole(ui, texts.chips_wide, &mut chip.wide, [1.0, most]);
    }
    if chip.kind == ChipKind::Shifter {
        let ways =
            ShiftWay::ALL.map(|value| YuragiChoice { value, label: shift_name(value, texts) });
        if let Some(way) = YuragiSelect::new(texts.chips_shift, &ways).show(ui, chip.shift) {
            chip.shift = way;
        }
    }
    if chip.kind.has_sign() {
        let signs = [
            YuragiChoice { value: false, label: texts.chips_unsigned },
            YuragiChoice { value: true, label: texts.chips_signed },
        ];
        let group = YuragiChoiceGroup::new(texts.chips_numbers, &signs);
        if let Some(is_signed) = group.show(ui, chip.is_signed) {
            chip.is_signed = is_signed;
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
