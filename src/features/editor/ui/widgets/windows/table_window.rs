use std::path::Path;

use egui::{Context, Rect, Ui};

use super::super::super::super::data::models::Source;
use super::super::super::super::data::services::Table;
use super::super::super::state::EditorState;
use super::side_card;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiSelect, YuragiText,
};

/// The table that the figures follow, and what each column is for.
pub struct TableWindow;

impl TableWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState, view: Rect) {
        if !state.live.is_open {
            return;
        }
        if !side_card::show(ctx, texts, state, (texts.live_title, view), content) {
            state.live.is_open = false;
        }
    }
}

fn content(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
    let colors = YuragiColors::of(ui.ctx());
    let note = |ui: &mut Ui, words: &str| {
        YuragiText::new(words, YuragiTypography::CAPTION).color(colors.muted).show(ui);
    };
    let button =
        |ui: &mut Ui, words: &str, variant| YuragiButton::new(words, variant).show(ui).clicked();
    let Some(source) = state.diagram().source.as_deref().cloned() else {
        note(ui, texts.live_about);
        if button(ui, texts.live_choose, YuragiButtonVariant::Primary) {
            state.live.want();
        }
        note(ui, texts.live_hint);
        return;
    };
    let path = Path::new(&source.path);
    let name =
        path.file_name().map_or_else(|| source.path.clone(), |one| one.to_string_lossy().into());
    YuragiText::new(&name, YuragiTypography::LABEL).truncated().show(ui);
    if !state.is_live() {
        note(ui, texts.live_ask);
        if button(ui, texts.live_allow, YuragiButtonVariant::Primary) {
            state.allow_table();
        }
    } else if let Some(failure) = state.live.failure {
        let words = failure.message(texts);
        YuragiText::new(words, YuragiTypography::CAPTION).color(colors.error.text).show(ui);
    } else {
        let [found, rows] = [state.live.dressed.found, state.live.dressed.rows];
        note(ui, &texts.live_found(&found.to_string(), &rows.to_string()));
    }
    if let Some(table) = state.live.table().filter(|_| state.is_live()).cloned() {
        columns(ui, texts, state, &source, &table);
    }
    if button(ui, texts.live_other, YuragiButtonVariant::Secondary) {
        state.live.want();
    }
    if button(ui, texts.live_leave, YuragiButtonVariant::Text) {
        state.set_source(None);
    }
    note(ui, texts.live_hint);
}

fn columns(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    source: &Source,
    table: &Table,
) {
    let mut new = source.clone();
    if table.sheets.len() > 1 {
        let sheets = table.sheets.iter();
        let sheets: Vec<_> =
            sheets.map(|one| YuragiChoice { value: one.as_str(), label: one.as_str() }).collect();
        let select = YuragiSelect::new(texts.live_sheet, &sheets);
        if let Some(sheet) = select.show(ui, table.sheet.as_str()) {
            sheet.clone_into(&mut new.sheet);
        }
    }
    let named = table.columns.iter().filter(|one| !one.is_empty());
    let named: Vec<_> =
        named.map(|one| YuragiChoice { value: Some(one.as_str()), label: one.as_str() }).collect();
    let select = YuragiSelect::new(texts.live_name, &named);
    if let Some(Some(name)) = select.show(ui, Some(source.name.as_str())) {
        name.clone_into(&mut new.name);
    }
    let none = YuragiChoice { value: None, label: texts.live_none };
    let choices: Vec<_> = std::iter::once(none).chain(named).collect();
    for (label, now, goal) in [
        (texts.live_level, &source.level, &mut new.level),
        (texts.live_words, &source.words, &mut new.words),
        (texts.live_color, &source.color, &mut new.color),
    ] {
        if let Some(name) = YuragiSelect::new(label, &choices).show(ui, now.as_deref()) {
            *goal = name.map(ToOwned::to_owned);
        }
    }
    if new != *source {
        state.set_source(Some(new));
    }
}
