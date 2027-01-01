use egui::Ui;

use super::super::super::super::data::models::Pose;
use super::super::super::state::AnimationEditing;
use super::super::names::editor_names::preset_curves;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiCanvas, YuragiSpacing};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiNumberField, YuragiSelect,
};

/// The numbers of the chosen step of an animation.
pub struct StepFields;

impl StepFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, editing: &mut AnimationEditing) {
        let Some(step) = editing.step() else { return };
        let mut changed = step;
        let columns = f32::from(4_u8);
        let gaps = YuragiSpacing::GAP_8 * (columns - 1.0);
        let width = (ui.available_width() - gaps) / columns;
        let whole = YuragiCanvas::LEVEL_FULL;
        let far = Pose::FARTHEST * whole;
        // Shown in parts of a hundred, and changed only if the person did.
        let field = |ui: &mut Ui, label, value: &mut f32, unit: f32, least, most| {
            let mut shown = (*value * unit * whole).round() / whole;
            let field = YuragiNumberField::new(label, width).least(least).most(most);
            if field.show(ui, &mut shown).changed() {
                *value = shown / unit;
            }
        };
        let pose = &mut changed.pose;
        ui.horizontal_top(|ui| {
            field(ui, texts.motion_moment, &mut changed.at, whole, 0.0, whole);
            field(ui, texts.motion_x, &mut pose.offset.x, whole, -far, far);
            field(ui, texts.motion_y, &mut pose.offset.y, whole, -far, far);
            field(ui, texts.motion_seen, &mut pose.opacity, whole, 0.0, whole);
        });
        ui.horizontal_top(|ui| {
            let most = Pose::LARGEST * whole;
            field(ui, texts.motion_wide, &mut pose.scale.x, whole, 0.0, most);
            field(ui, texts.motion_tall, &mut pose.scale.y, whole, 0.0, most);
            let turn = Pose::MOST_TURN.to_degrees();
            let degrees = f32::to_degrees(1.0);
            field(ui, texts.motion_degrees, &mut pose.turn, degrees, -turn, turn);
            ui.vertical(|ui| {
                ui.set_width(width);
                let presets = preset_curves(texts);
                let mut choices: Vec<_> =
                    presets.map(|(value, label)| YuragiChoice { value, label }).to_vec();
                if !choices.iter().any(|choice| choice.value == changed.curve) {
                    let label = texts.editor_curve_own;
                    choices.push(YuragiChoice { value: changed.curve, label });
                }
                let select = YuragiSelect::new(texts.editor_curve, &choices);
                if let Some(curve) = select.show(ui, changed.curve) {
                    changed.curve = curve;
                }
            });
        });
        if changed != step {
            editing.set_step(changed, texts);
        }
        ui.horizontal(|ui| {
            let button = |label| YuragiButton::new(label, YuragiButtonVariant::Secondary);
            if button(texts.motion_add).enabled(editing.can_add()).show(ui).clicked() {
                editing.add_step(texts);
            }
            if button(texts.motion_remove).enabled(editing.can_remove()).show(ui).clicked() {
                editing.remove_step(texts);
            }
        });
    }
}
