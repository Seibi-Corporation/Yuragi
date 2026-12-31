use egui::Ui;

use super::super::super::data::models::{Animation, Recipe, SavedCurve, Shape};
use super::super::state::{CurveTarget, EditorState, LibraryState};
use super::editor_names::{preset_curves, recipe_name};
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiIcons, YuragiMotion, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiNumberField, YuragiSelect, YuragiText,
};

/// The fields of a movement, for any panel.
pub struct AnimationFields;

impl AnimationFields {
    /// How a shape comes in, with a button to see it.
    pub fn entrance(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &LibraryState,
        shape: &Shape,
    ) {
        YuragiText::new(texts.editor_movement, YuragiTypography::LABEL).show(ui);
        let mut choices = vec![YuragiChoice { value: None, label: texts.editor_no_movement }];
        choices.extend(
            recipes(texts).map(|one| YuragiChoice { value: Some(one.value), label: one.label }),
        );
        let mut entrance = shape.entrance;
        let chosen = entrance.map(|entrance| entrance.recipe);
        let select = YuragiSelect::new(texts.editor_entrance, &choices);
        if let Some(recipe) = select.show(ui, chosen) {
            entrance = recipe.map(|recipe| match entrance {
                Some(entrance) => Animation { recipe, ..entrance },
                None => Animation::new(recipe, YuragiMotion::NORMAL),
            });
            // Choosing one shows it.
            if let Some(entrance) = entrance {
                state.preview(shape.id, entrance);
            }
        }
        if let Some(animation) = &mut entrance {
            Self::seconds(ui, texts, &mut animation.seconds);
            if Self::curve(ui, texts, library.curves(), &mut animation.curve) {
                state.edit_curve(CurveTarget::Entrance(shape.id), animation.curve);
            }
            let play = YuragiButton::new(texts.editor_preview, YuragiButtonVariant::Accent);
            if play.icon(YuragiIcons::PLAY).show(ui).clicked() {
                state.preview(shape.id, *animation);
            }
        }
        if entrance != shape.entrance {
            state.set_entrance(shape.id, entrance);
        }
    }

    /// Which movement it is, how long and with what curve. Says if the person
    /// wants to edit the curve.
    pub fn animation(
        ui: &mut Ui,
        texts: &YuragiTexts,
        curves: &[SavedCurve],
        animation: &mut Animation,
    ) -> bool {
        let choices: Vec<_> = recipes(texts).collect();
        let select = YuragiSelect::new(texts.editor_movement, &choices);
        if let Some(recipe) = select.show(ui, animation.recipe) {
            animation.recipe = recipe;
        }
        Self::seconds(ui, texts, &mut animation.seconds);
        Self::curve(ui, texts, curves, &mut animation.curve)
    }

    pub fn seconds(ui: &mut Ui, texts: &YuragiTexts, seconds: &mut f32) {
        let width = ui.available_width();
        YuragiNumberField::new(texts.editor_seconds, width)
            .least(Animation::SHORTEST)
            .most(Animation::LONGEST)
            .decimals(2)
            .show(ui, seconds);
    }

    /// Says if the person wants to edit it.
    pub fn curve(
        ui: &mut Ui,
        texts: &YuragiTexts,
        saved: &[SavedCurve],
        curve: &mut YuragiCurve,
    ) -> bool {
        let mut choices: Vec<_> = curve_choices(texts, saved).collect();
        if !choices.iter().any(|choice| choice.value == *curve) {
            choices.push(YuragiChoice { value: *curve, label: texts.editor_curve_own });
        }
        if let Some(chosen) = YuragiSelect::new(texts.editor_curve, &choices).show(ui, *curve) {
            *curve = chosen;
        }
        let edit = YuragiButton::new(texts.editor_curve_edit, YuragiButtonVariant::Secondary);
        edit.show(ui).clicked()
    }
}

fn recipes(texts: &YuragiTexts) -> impl Iterator<Item = YuragiChoice<'static, Recipe>> {
    let all = Recipe::ALL.map(|value| YuragiChoice { value, label: recipe_name(value, texts) });
    all.into_iter()
}

/// The curves of the app, and then the ones of the person.
pub fn curve_choices<'a>(
    texts: &YuragiTexts,
    saved: &'a [SavedCurve],
) -> impl Iterator<Item = YuragiChoice<'a, YuragiCurve>> {
    let presets = preset_curves(texts).map(|(value, label)| YuragiChoice { value, label });
    let saved = saved.iter().map(|one| YuragiChoice { value: one.curve, label: &one.name });
    presets.into_iter().chain(saved)
}
