use egui::Ui;

use super::super::super::super::data::models::Shape;
use super::super::super::super::data::services::{Assembler, CodeProblemKind, Compiled};
use super::super::super::state::EditorState;
use super::super::windows::compiler_window::compile_said;
use super::chip_fields::hint;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSizes, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiCodeField, YuragiText,
};

/// The program of a processor.
pub struct CodeField;

impl CodeField {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let Some(chip) = shape.chip else { return };
        let ways = [
            YuragiChoice { value: true, label: texts.compiler_easy },
            YuragiChoice { value: false, label: texts.compiler_hard },
        ];
        let group = YuragiChoiceGroup::new(texts.compiler_language, &ways);
        if let Some(is_easy) = group.show(ui, chip.is_easy) {
            state.set_easy(shape.id, is_easy, texts.compiler_example);
            return;
        }
        let open = YuragiButton::new(texts.compiler_open, YuragiButtonVariant::Secondary);
        if chip.is_easy && open.show(ui).clicked() {
            state.open_compiler(Some(shape.id), texts.compiler_example);
        }
        let mut code = shape.code.clone();
        if YuragiCodeField::new(texts.chips_code, YuragiSizes::CODE_FIELD).show(ui, &mut code) {
            state.set_code(shape.id, code.clone());
        }
        if chip.is_easy {
            if let Err(problem) = Compiled::of(&code, chip.bits) {
                let color = YuragiColors::of(ui.ctx()).error.text;
                let words = compile_said(&problem, texts);
                YuragiText::new(&words, YuragiTypography::CAPTION).color(color).show(ui);
            }
            hint(ui, texts.compiler_language_hint);
            return;
        }
        if let Err(problem) = Assembler::read(&code) {
            let line = problem.line.to_string();
            let words = match &problem.kind {
                CodeProblemKind::UnknownOrder(word) => texts.chips_code_unknown_order(&line, word),
                CodeProblemKind::UnknownWord(word) => texts.chips_code_unknown_word(&line, word),
                CodeProblemKind::WrongOperands(word) => {
                    texts.chips_code_wrong_operands(&line, word)
                }
            };
            let color = YuragiColors::of(ui.ctx()).error.text;
            YuragiText::new(&words, YuragiTypography::CAPTION).color(color).show(ui);
        }
        hint(ui, texts.chips_code_hint);
    }
}
