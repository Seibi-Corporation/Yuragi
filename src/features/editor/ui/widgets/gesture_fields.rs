use egui::Ui;

use super::super::super::data::models::{GestureKind, GestureMove, Gestures, OwnAnimation, Recipe};
use super::animation_fields::AnimationFields;
use super::editor_names::recipe_name;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiColors, YuragiSpacing};
use crate::core::widgets::{YuragiChoice, YuragiChoiceGroup, YuragiSelect, YuragiText};

/// Which animation answers to each thing that a person does while drawing.
pub struct GestureFields;

/// An option of the lists, small enough to compare.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Nothing,
    Recipe(Recipe),
    Own(usize),
}

impl GestureFields {
    /// The new ones when the person changed something.
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        gestures: &Gestures,
        kept: &[OwnAnimation],
    ) -> Option<Gestures> {
        let mut changed = gestures.clone();
        let muted = YuragiColors::of(ui.ctx()).muted;
        YuragiText::body(texts.motion_gestures_hint).color(muted).show(ui);
        ui.add_space(YuragiSpacing::GAP_8);
        for (label, gesture) in
            [(texts.motion_appear, &mut changed.appear), (texts.motion_leave, &mut changed.leave)]
        {
            ui.push_id(label, |ui| one(ui, texts, label, gesture, kept));
            ui.add_space(YuragiSpacing::GAP_8);
        }
        let keys = ui.ctx().format_shortcut(&YuragiKeys::now(ui.ctx(), YuragiAction::SelectAll));
        let choices = [
            YuragiChoice { value: true, label: texts.motion_soft_body },
            YuragiChoice { value: false, label: texts.motion_stiff },
        ];
        let label = texts.motion_carry(&keys);
        if let Some(is_soft) = YuragiChoiceGroup::new(&label, &choices).show(ui, changed.is_soft) {
            changed.is_soft = is_soft;
        }
        (changed != *gestures).then_some(changed)
    }
}

fn one(
    ui: &mut Ui,
    texts: &YuragiTexts,
    label: &str,
    gesture: &mut GestureMove,
    kept: &[OwnAnimation],
) {
    let mut choices = vec![YuragiChoice { value: Pick::Nothing, label: texts.editor_no_movement }];
    let own = kept.iter().enumerate();
    choices
        .extend(own.map(|(index, own)| YuragiChoice { value: Pick::Own(index), label: &own.name }));
    choices.extend(Recipe::ALL.map(|recipe| YuragiChoice {
        value: Pick::Recipe(recipe),
        label: recipe_name(recipe, texts),
    }));
    let chosen = match &gesture.kind {
        GestureKind::Nothing => Pick::Nothing,
        GestureKind::Recipe(recipe) => Pick::Recipe(*recipe),
        GestureKind::Own(name) => {
            kept.iter().position(|own| own.name == *name).map_or(Pick::Nothing, Pick::Own)
        }
    };
    ui.horizontal_top(|ui| {
        let wide = ui.available_width() - YuragiSpacing::GAP_8;
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        ui.vertical(|ui| {
            ui.set_width(2.0 * wide / f32::from(3_u8));
            match YuragiSelect::new(label, &choices).show(ui, chosen) {
                Some(Pick::Nothing) => gesture.kind = GestureKind::Nothing,
                Some(Pick::Recipe(recipe)) => gesture.kind = GestureKind::Recipe(recipe),
                Some(Pick::Own(index)) => {
                    let own = kept.get(index).map(|own| GestureKind::Own(own.name.clone()));
                    gesture.kind = own.unwrap_or(GestureKind::Nothing);
                }
                None => {}
            }
        });
        if gesture.kind != GestureKind::Nothing {
            ui.vertical(|ui| {
                ui.set_width(wide / f32::from(3_u8));
                AnimationFields::seconds(ui, texts, &mut gesture.seconds);
            });
        }
    });
}
