use egui::{Context, Key, Modifiers, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};

use super::super::super::data::models::Diagram;
use super::super::super::data::services::{TextKind, TextProblem, TextProblemKind};
use super::super::state::{EditorState, FromText};
use super::canvas_overlay::picture_with_words;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiCodeField, YuragiModal, YuragiNotice,
    YuragiSelect, YuragiText, YuragiTone,
};

/// A text at one side, and at the other the diagram that it says.
pub struct FromTextWindow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Insert,
    Change,
    Words,
    Leave,
}

impl FromTextWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState) {
        let can_renew = state.can_renew();
        let Some(open) = state.from_text_mut() else { return };
        open.go_on();
        let (is_ready, is_pasted) = (open.is_ready(), open.is_pasted);
        // Enter is a new line here, and with Ctrl it is done.
        let is_done = ctx.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::Enter));
        let content = |ui: &mut Ui| content(ui, texts, open);
        let (answer, left) = YuragiModal::show(ctx, YuragiSizes::FROM_TEXT, content, |ui| {
            let mut answer = None;
            let mut button = |ui: &mut Ui, label, variant, is_enabled, value| {
                let button = YuragiButton::new(label, variant).enabled(is_enabled);
                if button.show(ui).clicked() {
                    answer = Some(value);
                }
            };
            let (first, second) = (YuragiButtonVariant::Primary, YuragiButtonVariant::Secondary);
            let quiet = YuragiButtonVariant::Text;
            if can_renew && !is_pasted {
                button(ui, texts.reading_change, first, is_ready, Answer::Change);
                button(ui, texts.reading_insert, second, is_ready, Answer::Insert);
            } else {
                button(ui, texts.reading_insert, first, is_ready, Answer::Insert);
            }
            if is_pasted {
                button(ui, texts.reading_words, second, true, Answer::Words);
            }
            button(ui, texts.common_cancel, quiet, true, Answer::Leave);
            answer
        });
        let usual = if can_renew && !is_pasted { Answer::Change } else { Answer::Insert };
        let answer = answer.or_else(|| (is_done && is_ready).then_some(usual));
        match answer {
            Some(Answer::Insert) => state.use_text(false),
            Some(Answer::Change) => state.use_text(true),
            Some(Answer::Words) => {
                let words = state.from_text().map(|open| open.text.clone()).unwrap_or_default();
                state.close_text();
                state.add_words(&words);
            }
            Some(Answer::Leave) => state.close_text(),
            None if left => state.close_text(),
            None => {}
        }
    }
}

fn content(ui: &mut Ui, texts: &YuragiTexts, open: &mut FromText) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.reading_title, YuragiTypography::TITLE_2).show(ui);
    YuragiText::body(texts.reading_hint).color(muted).show(ui);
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
            for part in [writing, drawing] {
                ui.vertical(|ui| {
                    ui.set_width(column);
                    part(ui, texts, open, height);
                });
            }
        });
    } else {
        writing(ui, texts, open, height);
        ui.add_space(YuragiSpacing::GAP_8);
        drawing(ui, texts, open, height);
    }
}

fn writing(ui: &mut Ui, texts: &YuragiTexts, open: &mut FromText, height: f32) {
    let found = open.found().filter(|_| open.kind.is_none());
    let found = found.map(|kind| texts.reading_auto_found(name(kind, texts)));
    let mut kinds =
        vec![YuragiChoice { value: None, label: found.as_deref().unwrap_or(texts.reading_auto) }];
    kinds.extend(
        TextKind::ALL.map(|kind| YuragiChoice { value: Some(kind), label: name(kind, texts) }),
    );
    let select = YuragiSelect::new(texts.reading_kind, &kinds);
    if let Some(kind) = select.show(ui, open.kind) {
        open.kind = kind;
        ui.ctx().request_repaint();
    }
    ui.add_space(YuragiSpacing::GAP_4);
    let field = YuragiCodeField::new(texts.reading_text, height);
    let field = if std::mem::take(&mut open.is_new) { field.with_focus() } else { field };
    if field.show(ui, &mut open.text) {
        ui.ctx().request_repaint();
    }
    ui.add_space(YuragiSpacing::GAP_4);
    if let Some(problem) = open.problem() {
        YuragiNotice::new(&said(problem, texts), YuragiTone::Warning).show(ui);
    } else if open.text.trim().is_empty() {
        let example = YuragiButton::new(texts.reading_example, YuragiButtonVariant::Text);
        if example.show(ui).clicked() {
            sample(open.kind.unwrap_or(TextKind::Flow), texts).clone_into(&mut open.text);
            ui.ctx().request_repaint();
        }
    }
}

fn drawing(ui: &mut Ui, texts: &YuragiTexts, open: &mut FromText, height: f32) {
    let content = open.drawing();
    let colors = YuragiColors::of(ui.ctx());
    // Down to where the field ends.
    let height = height + YuragiSizes::FROM_TEXT_KIND;
    let (area, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let line = Stroke::new(YuragiBorders::THIN, colors.border);
    ui.painter().rect(area, YuragiRadius::CONTROL, colors.background, line, StrokeKind::Inside);
    let [shapes, connectors] = count(content);
    let said_count = texts.reading_count(&shapes, &connectors);
    let about = texts.reading_preview(&shapes, &connectors);
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &about));
    // A small one is not seen larger than it is.
    let room = area.shrink(YuragiSpacing::GAP_16);
    let size = content.bounds().map_or(room.size(), |bounds| bounds.size().min(room.size()));
    let inside = Rect::from_center_size(room.center(), size);
    let mut painter = ui.painter().with_clip_rect(area);
    if open.problem().is_some() {
        // The last one that was right, while this one is half written.
        painter.multiply_opacity(YuragiCanvas::STALE);
    }
    picture_with_words(&painter, content, inside, YuragiTheme::current(ui.ctx()));
    ui.add_space(YuragiSpacing::GAP_4);
    let words =
        if content.shapes().is_empty() { texts.reading_empty.to_owned() } else { said_count };
    YuragiText::new(&words, YuragiTypography::CAPTION).color(colors.muted).show(ui);
}

fn count(content: &Diagram) -> [String; 2] {
    [content.shapes().len(), content.connectors().len()].map(|count| count.to_string())
}

fn said(problem: &TextProblem, texts: &YuragiTexts) -> String {
    let line = problem.line.to_string();
    match &problem.kind {
        TextProblemKind::Empty => texts.reading_empty.to_owned(),
        TextProblemKind::Unknown(words) if words.is_empty() => texts.reading_what.to_owned(),
        TextProblemKind::Unknown(words) => {
            let short: String = words.chars().take(YuragiSizes::SAID).collect();
            texts.reading_unknown(&line, &short)
        }
        TextProblemKind::NotClosed => texts.reading_not_closed(&line),
        TextProblemKind::TooMany => texts.reading_too_many.to_owned(),
    }
}

const fn name(kind: TextKind, texts: &YuragiTexts) -> &'static str {
    match kind {
        TextKind::Flow => texts.reading_flow,
        TextKind::Class => texts.reading_class,
        TextKind::Sequence => texts.reading_sequence,
        TextKind::State => texts.reading_state,
        TextKind::Entity => texts.reading_entity,
        TextKind::Plant => texts.reading_plant,
        TextKind::Sql => texts.reading_sql,
        TextKind::Sheet => texts.reading_sheet,
        TextKind::List => texts.reading_list,
    }
}

const fn sample(kind: TextKind, texts: &YuragiTexts) -> &'static str {
    match kind {
        TextKind::Flow => texts.reading_sample_flow,
        TextKind::Class => texts.reading_sample_class,
        TextKind::Sequence => texts.reading_sample_sequence,
        TextKind::State => texts.reading_sample_state,
        TextKind::Entity => texts.reading_sample_entity,
        TextKind::Plant => texts.reading_sample_plant,
        TextKind::Sql => texts.reading_sample_sql,
        TextKind::Sheet => texts.reading_sample_sheet,
        TextKind::List => texts.reading_sample_list,
    }
}
