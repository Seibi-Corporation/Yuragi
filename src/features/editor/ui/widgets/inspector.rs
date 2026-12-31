use egui::{Frame, Rect, ScrollArea, Ui, vec2};

use super::super::super::data::models::Shape;
use super::super::state::EditorState;
use super::editor_names::{kind_name, swatch_name};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiSpacing, YuragiSwatch, YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{YuragiNumberField, YuragiSwatchChoice, YuragiSwatchPicker, YuragiText};

/// What can be changed in the selection.
pub struct Inspector;

impl Inspector {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        // Room for the focus ring, which the edge of the scroll would cut.
        let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
        let content = |ui: &mut Ui| {
            let single = state.single_shape().cloned();
            let count = state.selection().ids().len();
            let title = match &single {
                Some(shape) => kind_name(shape.kind, texts).to_owned(),
                None if count == 1 => texts.editor_connector.to_owned(),
                None => texts.editor_selected(&count.to_string()),
            };
            YuragiText::new(&title, YuragiTypography::TITLE_3).show(ui);
            ui.add_space(YuragiSpacing::GAP_8);
            if let Some(shape) = &single {
                frame(ui, texts, state, shape);
                ui.add_space(YuragiSpacing::GAP_12);
            }
            if state.selected_shapes().next().is_some() {
                swatches(ui, texts, state);
            }
            if single.is_some() {
                ui.add_space(YuragiSpacing::GAP_16);
                let muted = YuragiColors::of(ui.ctx()).muted;
                for hint in [texts.editor_write_hint, texts.editor_connect_hint] {
                    YuragiText::new(hint, YuragiTypography::CAPTION).color(muted).show(ui);
                }
            }
            ui.add_space(YuragiSpacing::GAP_8);
        };
        let scroll = ScrollArea::vertical().auto_shrink(false);
        scroll.show(ui, |ui| inset.show(ui, content));
    }
}

fn frame(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
    let width = (ui.available_width() - YuragiSpacing::GAP_8) / 2.0;
    let mut corner = shape.frame.min;
    let mut size = shape.frame.size();
    let least = YuragiCanvas::SHAPE_MIN;
    let mut is_done = false;
    let mut row =
        |ui: &mut Ui, first: YuragiNumberField<'_>, a, second: YuragiNumberField<'_>, b| {
            ui.horizontal(|ui| {
                for response in [first.show(ui, a), second.show(ui, b)] {
                    is_done |= response.drag_stopped() || response.lost_focus();
                }
            });
        };
    let field = |label| YuragiNumberField::new(label, width);
    row(
        ui,
        field(texts.editor_position_x),
        &mut corner.x,
        field(texts.editor_position_y),
        &mut corner.y,
    );
    row(
        ui,
        field(texts.editor_width).least(least),
        &mut size.x,
        field(texts.editor_height).least(least),
        &mut size.y,
    );
    let changed = Rect::from_min_size(corner, vec2(size.x, size.y));
    if changed != shape.frame {
        state.set_frame(shape.id, changed);
    }
    if is_done {
        state.close_step();
    }
}

fn swatches(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    // As they look on the canvas, which can be dark in a light app.
    let theme = state.diagram().background.color.theme(YuragiTheme::current(ui.ctx()));
    let choices = YuragiSwatch::ALL.map(|value| YuragiSwatchChoice {
        value,
        label: swatch_name(value, texts),
        colors: value.colors(theme),
    });
    let used: Vec<_> = state.selected_shapes().map(|shape| shape.swatch).collect();
    let first = used.first().copied();
    let chosen = first.filter(|first| used.iter().all(|other| other == first));
    if let Some(swatch) = YuragiSwatchPicker::new(texts.editor_color, &choices).show(ui, chosen) {
        state.set_swatch(swatch);
    }
}
