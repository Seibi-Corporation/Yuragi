use egui::{Context, Key, Modifiers, Ui};

use super::super::super::data::services::{CompileProblem, CompileProblemKind};
use super::super::state::{Compiling, EditorState};
use super::compiler_stages::seeing;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiCodeField, YuragiModal, YuragiNotice, YuragiText,
    YuragiTone,
};

/// A program at one side, and at the other what the compiler does with it: its
/// words, its tree, and the orders for the processor.
pub struct CompilerWindow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Use,
    Tree,
    Leave,
}

impl CompilerWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState) {
        let Some(open) = state.compiling_mut() else { return };
        open.go_on();
        let is_ready = open.is_ready();
        // Enter is a new line here, and with Ctrl it is done.
        let is_done = ctx.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::Enter));
        let content = |ui: &mut Ui| content(ui, texts, open);
        let (answer, left) = YuragiModal::show(ctx, YuragiSizes::FROM_TEXT, content, |ui| {
            let mut answer = None;
            for (label, variant, is_enabled, value) in [
                (texts.compiler_use, YuragiButtonVariant::Primary, is_ready, Answer::Use),
                (texts.compiler_tree_use, YuragiButtonVariant::Secondary, is_ready, Answer::Tree),
                (texts.common_cancel, YuragiButtonVariant::Text, true, Answer::Leave),
            ] {
                if YuragiButton::new(label, variant).enabled(is_enabled).show(ui).clicked() {
                    answer = Some(value);
                }
            }
            answer
        });
        match answer.or_else(|| (is_done && is_ready).then_some(Answer::Use)) {
            Some(Answer::Use) => state.use_program(),
            Some(Answer::Tree) => state.use_tree(),
            Some(Answer::Leave) => state.close_compiler(),
            None if left => state.close_compiler(),
            None => {}
        }
    }
}

fn content(ui: &mut Ui, texts: &YuragiTexts, open: &mut Compiling) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.compiler_title, YuragiTypography::TITLE_2).show(ui);
    YuragiText::body(texts.compiler_hint).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_8);
    let gap = YuragiSpacing::GAP_16;
    let width = ui.available_width();
    let has_columns = width >= YuragiSizes::FROM_TEXT_COLUMNS;
    let column = if has_columns { (width - gap) / 2.0 } else { width };
    let window = ui.ctx().content_rect().height();
    let [least, most] = YuragiSizes::FROM_TEXT_FIELD;
    let height = (window - YuragiSizes::FROM_TEXT_AROUND).clamp(least, most);
    if has_columns {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for part in [writing, seeing] {
                ui.vertical(|ui| {
                    ui.set_width(column);
                    part(ui, texts, open, height);
                });
            }
        });
    } else {
        writing(ui, texts, open, height);
        ui.add_space(YuragiSpacing::GAP_8);
        seeing(ui, texts, open, height);
    }
}

fn writing(ui: &mut Ui, texts: &YuragiTexts, open: &mut Compiling, height: f32) {
    let field = YuragiCodeField::new(texts.compiler_program, height);
    let field = if std::mem::take(&mut open.is_new) { field.with_focus() } else { field };
    if field.show(ui, &mut open.text) {
        ui.ctx().request_repaint();
    }
    ui.add_space(YuragiSpacing::GAP_4);
    if let Some(problem) = open.problem() {
        YuragiNotice::new(&compile_said(problem, texts), YuragiTone::Warning).show(ui);
    }
}

pub fn compile_said(problem: &CompileProblem, texts: &YuragiTexts) -> String {
    let line = problem.line.to_string();
    match &problem.kind {
        CompileProblemKind::Unexpected(word) if word.is_empty() => {
            texts.compiler_problem_missing(&line)
        }
        CompileProblemKind::Unexpected(word) => texts.compiler_problem_unexpected(&line, word),
        CompileProblemKind::NotClosed => texts.compiler_problem_not_closed(&line),
        CompileProblemKind::UnknownName(word) => texts.compiler_problem_name(&line, word),
        CompileProblemKind::WrongCount(word) => texts.compiler_problem_count(&line, word),
        CompileProblemKind::OutOfList(word) => texts.compiler_problem_list(&line, word),
        CompileProblemKind::TooLong => texts.compiler_problem_long(&line),
    }
}
