use egui::Ui;

use super::super::super::super::data::models::{Flow, Pin, Shape, Side};
use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiIcons, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiIconButton, YuragiNumberField,
    YuragiSelect, YuragiText, YuragiTextField,
};

/// The places where the connectors of a shape arrive.
pub struct PinFields;

impl PinFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        YuragiText::new(texts.editor_pins, YuragiTypography::LABEL).show(ui);
        if shape.pins.is_empty() {
            let muted = YuragiColors::of(ui.ctx()).muted;
            let hint = YuragiText::new(texts.editor_pins_hint, YuragiTypography::CAPTION);
            hint.color(muted).show(ui);
        }
        for pin in &shape.pins {
            ui.push_id(pin.id, |ui| fields(ui, texts, state, shape, pin));
            ui.add_space(YuragiSpacing::GAP_8);
        }
        ui.horizontal_wrapped(|ui| {
            for (flow, label) in
                [(Flow::In, texts.editor_pin_in), (Flow::Out, texts.editor_pin_out)]
            {
                let add = YuragiButton::new(label, YuragiButtonVariant::Secondary).compact();
                if add.icon(YuragiIcons::PLUS).show(ui).clicked() {
                    state.add_pin(shape.id, flow);
                }
            }
        });
    }
}

fn fields(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape, pin: &Pin) {
    let mut changed = pin.clone();
    let number = pin.id.to_string();
    YuragiTextField::new(&texts.editor_pin_name(&number)).show(ui, &mut changed.name);
    let flows = [
        YuragiChoice { value: Flow::In, label: texts.editor_pin_in },
        YuragiChoice { value: Flow::Out, label: texts.editor_pin_out },
    ];
    if let Some(flow) = YuragiSelect::new(texts.editor_pin_flow, &flows).show(ui, pin.flow) {
        changed.flow = flow;
    }
    let sides = Side::ALL.map(|value| YuragiChoice { value, label: side_name(value, texts) });
    if let Some(side) = YuragiSelect::new(texts.editor_pin_side, &sides).show(ui, pin.side) {
        changed.side = side;
    }
    let width = ui.available_width();
    let mut along = pin.along * YuragiCanvas::LEVEL_FULL;
    let field = YuragiNumberField::new(texts.editor_pin_along, width)
        .least(0.0)
        .most(YuragiCanvas::LEVEL_FULL);
    if field.show(ui, &mut along).changed() {
        changed.along = along / YuragiCanvas::LEVEL_FULL;
    }
    if changed != *pin {
        state.set_pin(shape.id, &changed);
    }
    let label = texts.editor_pin_remove(if pin.name.is_empty() { &number } else { &pin.name });
    if YuragiIconButton::new(YuragiIcons::DELETE, &label).small().show(ui).clicked() {
        state.remove_pin(shape.id, pin.id);
    }
}

const fn side_name(side: Side, texts: &YuragiTexts) -> &'static str {
    match side {
        Side::Top => texts.editor_side_top,
        Side::Right => texts.editor_side_right,
        Side::Bottom => texts.editor_side_bottom,
        Side::Left => texts.editor_side_left,
    }
}
