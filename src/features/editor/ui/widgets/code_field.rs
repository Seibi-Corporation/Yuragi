use egui::Ui;

use super::super::super::data::models::Shape;
use super::super::super::data::services::{Assembler, CodeProblemKind};
use super::super::state::EditorState;
use super::chip_fields::hint;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiTypography};
use crate::core::widgets::{YuragiText, YuragiTextField};

const ROWS: usize = 8;

/// The program of a processor.
pub struct CodeField;

impl CodeField {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let mut code = shape.code.clone();
        if YuragiTextField::new(texts.chips_code).rows(ROWS).show(ui, &mut code).changed() {
            state.set_code(shape.id, code.clone());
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
