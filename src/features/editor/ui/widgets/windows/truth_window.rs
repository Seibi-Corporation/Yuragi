use egui::{Align2, Context, Rect, Role, ScrollArea, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};

use super::super::super::super::data::models::{Diagram, ObjectId, Reading};
use super::super::super::super::data::services::{Player, TruthTable};
use super::super::super::state::EditorState;
use super::super::names::chip_names::{short_reading, spoken_reading};
use super::super::names::editor_names::short_name;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::YuragiScroll;
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiFocusRing, YuragiModal, YuragiText,
};

/// The truth table of the circuit that is in use.
pub struct TruthWindow;

impl TruthWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState) {
        let (Some(table), Some(player)) = (&state.table, state.player()) else { return };
        let mut pressed = None;
        let count = table.inputs.len() + table.outputs.len();
        let count = f32::from(u8::try_from(count).unwrap_or(u8::MAX));
        let width = (count * YuragiSizes::TABLE_CELL + YuragiSpacing::GAP_16 * 2.0)
            .clamp(YuragiSizes::DIALOG, YuragiSizes::TABLE_MOST);
        let content = |ui: &mut Ui| pressed = content(ui, texts, table, player);
        let (is_done, left) = YuragiModal::show(ctx, width, content, |ui| {
            let close = YuragiButton::new(texts.common_close, YuragiButtonVariant::Primary);
            close.show(ui).clicked()
        });
        if let Some(row) = pressed
            && let Some(table) = state.table.take()
        {
            if let Some(player) = state.player_mut() {
                player.put(&table, row);
            }
            state.table = Some(table);
        }
        if is_done || left {
            state.table = None;
        }
    }
}

/// Says the row that was pressed.
fn content(ui: &mut Ui, texts: &YuragiTexts, table: &TruthTable, player: &Player) -> Option<usize> {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.chips_table, YuragiTypography::TITLE_2).show(ui);
    if table.rows.is_empty() {
        let [count, most] =
            [table.inputs.len(), TruthTable::MOST_INPUTS].map(|count| count.to_string());
        let words = texts.chips_table_too_large(&count, &most);
        YuragiText::body(&words).color(muted).show(ui);
        return None;
    }
    let hint = if table.remembers { texts.chips_table_remembers } else { texts.chips_table_hint };
    YuragiText::body(hint).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_8);
    let (mut pressed, mut reached) = (None, None);
    // The window scrolls up and down, and this only to the sides.
    YuragiScroll::show(ScrollArea::horizontal().max_height(f32::INFINITY), ui, |ui| {
        // Room for the focus ring, around the table and between its rows.
        let room = egui::Frame::new().inner_margin(YuragiBorders::FOCUS_OUTSET);
        room.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = YuragiBorders::FOCUS_OUTSET * 2.0;
            header(ui, texts, table, player.diagram());
            ui.add_space(YuragiSpacing::GAP_4);
            let now = now(table, player);
            for row in 0..table.rows.len() {
                let response = line(ui, texts, table, player.diagram(), row, now == Some(row));
                if response.clicked() {
                    pressed = Some(row);
                }
                if response.gained_focus() {
                    reached = Some(response.rect);
                }
            }
        });
    });
    // A scroll to the sides keeps for itself what it is asked, up and down too.
    if let Some(reached) = reached {
        ui.scroll_to_rect(reached.expand(YuragiSpacing::GAP_32), None);
    }
    pressed
}

/// The row that is in the diagram.
fn now(table: &TruthTable, player: &Player) -> Option<usize> {
    let mut row = 0;
    for id in &table.inputs {
        let shape = player.diagram().shape(*id)?;
        let is_on = match shape.chip {
            Some(_) => player.circuit()?.is_pressed(*id),
            None => shape.is_on(),
        };
        row = row * 2 + usize::from(is_on);
    }
    Some(row)
}

fn name(texts: &YuragiTexts, diagram: &Diagram, id: ObjectId) -> String {
    diagram.shape(id).map_or_else(String::new, |shape| short_name(shape, texts))
}

/// The place of each column of a row, and where the outputs start.
fn cells(ui: &mut Ui, table: &TruthTable, sense: Sense) -> (egui::Response, Vec<Rect>) {
    let count = table.inputs.len() + table.outputs.len();
    let wide = f32::from(u8::try_from(count).unwrap_or(u8::MAX));
    // The table takes all the room when it is small.
    let cell = (ui.available_width() / wide).max(YuragiSizes::TABLE_CELL);
    let size = vec2(cell * wide, YuragiSizes::TABLE_ROW);
    let (area, response) = ui.allocate_exact_size(size, sense);
    let places = (0..count).map(|index| {
        let left = area.left() + cell * f32::from(u8::try_from(index).unwrap_or(u8::MAX));
        Rect::from_min_size(pos2(left, area.top()), vec2(cell, area.height()))
    });
    (response, places.collect())
}

fn header(ui: &mut Ui, texts: &YuragiTexts, table: &TruthTable, diagram: &Diagram) {
    let colors = YuragiColors::of(ui.ctx());
    let (response, places) = cells(ui, table, Sense::hover());
    let ids = table.inputs.iter().chain(&table.outputs);
    for (id, place) in ids.zip(&places) {
        let room = place.shrink2(vec2(YuragiSpacing::GAP_4, 0.0));
        let mut ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(room)
                .layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight)),
        );
        let words = name(texts, diagram, *id);
        YuragiText::new(&words, YuragiTypography::LABEL).truncated().show(&mut ui);
    }
    let line = Stroke::new(YuragiBorders::THIN, colors.border);
    let area = response.rect;
    ui.painter().hline(area.x_range(), area.bottom(), line);
    divider(ui, table, &places);
}

/// Between what comes in and what comes out.
fn divider(ui: &Ui, table: &TruthTable, places: &[Rect]) {
    let Some(first) = places.get(table.inputs.len()) else { return };
    let line = Stroke::new(YuragiBorders::THIN, YuragiColors::of(ui.ctx()).border);
    let range = first.shrink(YuragiSpacing::GAP_4).y_range();
    ui.painter().vline(first.left(), range, line);
}

fn line(
    ui: &mut Ui,
    texts: &YuragiTexts,
    table: &TruthTable,
    diagram: &Diagram,
    row: usize,
    is_now: bool,
) -> egui::Response {
    let colors = YuragiColors::of(ui.ctx());
    let inputs =
        (0..table.inputs.len()).map(|index| Reading::Value(table.is_on(row, index).into()));
    let readings: Vec<_> = inputs.chain(table.rows[row].iter().copied()).collect();
    let (response, places) = cells(ui, table, Sense::click());
    response.widget_info(|| {
        let ids = table.inputs.iter().chain(&table.outputs);
        let cells: Vec<_> = ids
            .zip(&readings)
            .map(|(id, reading)| {
                texts.chips_table_cell(&name(texts, diagram, *id), &spoken_reading(*reading, texts))
            })
            .collect();
        let (inputs, outputs) = cells.split_at(table.inputs.len());
        let [inputs, outputs] = [inputs, outputs].map(|cells| cells.join(&' '.to_string()));
        WidgetInfo::selected(Role::Button, true, is_now, texts.chips_table_row(&inputs, &outputs))
    });
    let area = response.rect;
    if is_now || response.hovered() {
        let fill = if is_now { colors.pressed } else { colors.hover };
        ui.painter().rect_filled(area, YuragiRadius::CONTROL, fill);
    }
    for (index, (reading, place)) in readings.iter().zip(&places).enumerate() {
        let is_output = index >= table.inputs.len();
        let is_on = !matches!(reading, Reading::Value(0));
        // The answers that are on are the ones that people look for.
        let (style, color) = if is_output && is_on {
            // Over the fill of its row, that color would not be read well.
            let is_filled = is_now || response.hovered();
            (YuragiTypography::LABEL, if is_filled { colors.text } else { colors.selection })
        } else {
            (YuragiTypography::BODY, colors.text)
        };
        let words = short_reading(*reading, u8::BITS as u8);
        ui.painter().text(place.center(), Align2::CENTER_CENTER, words, style.font(), color);
    }
    divider(ui, table, &places);
    YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    response
}
