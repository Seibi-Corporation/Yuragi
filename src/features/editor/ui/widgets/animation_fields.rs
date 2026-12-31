use egui::Ui;

use super::super::super::data::models::{
    Animation, Diagram, OwnAnimation, Recipe, SavedCurve, Shape,
};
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
        let all = move_choices(texts, state.diagram(), library.animations());
        choices.extend(
            all.iter().map(|one| YuragiChoice { value: Some(one.value), label: one.label }),
        );
        let mut entrance = shape.entrance;
        let chosen = entrance.map(|entrance| MoveChoice::Recipe(entrance.recipe));
        let select = YuragiSelect::new(texts.editor_entrance, &choices);
        let target = CurveTarget::Entrance(shape.id);
        match select.show(ui, chosen) {
            Some(Some(MoveChoice::Library(index))) => {
                if let Some(own) = library.animations().get(index) {
                    state.use_animation(target, own, None);
                }
                return;
            }
            Some(Some(MoveChoice::Recipe(recipe))) => {
                let chosen = entrance.map_or_else(
                    || Animation::new(recipe, YuragiMotion::NORMAL),
                    |entrance| Animation { recipe, ..entrance },
                );
                // Choosing one shows it.
                state.preview(shape.id, chosen);
                entrance = Some(chosen);
            }
            Some(None) => entrance = None,
            None => {}
        }
        if let Some(animation) = &mut entrance {
            Self::seconds(ui, texts, &mut animation.seconds);
            if Self::curve(ui, texts, library.curves(), &mut animation.curve) {
                state.edit_curve(target, animation.curve);
            }
            if Self::steps(ui, texts) {
                state.edit_animation(Some(target), texts);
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

    /// Which movement it is, how long and with what curve. Says what the
    /// person asks for besides that.
    pub fn animation(
        ui: &mut Ui,
        texts: &YuragiTexts,
        choices: &[YuragiChoice<'_, MoveChoice>],
        curves: &[SavedCurve],
        animation: &mut Animation,
    ) -> Option<AnimationAsk> {
        let select = YuragiSelect::new(texts.editor_movement, choices);
        match select.show(ui, MoveChoice::Recipe(animation.recipe)) {
            Some(MoveChoice::Library(index)) => return Some(AnimationAsk::Use(index)),
            Some(MoveChoice::Recipe(recipe)) => animation.recipe = recipe,
            None => {}
        }
        Self::seconds(ui, texts, &mut animation.seconds);
        let curve = Self::curve(ui, texts, curves, &mut animation.curve);
        let steps = Self::steps(ui, texts);
        if curve {
            return Some(AnimationAsk::Curve(animation.curve));
        }
        steps.then_some(AnimationAsk::Steps)
    }

    /// Says if the person wants to edit its steps.
    fn steps(ui: &mut Ui, texts: &YuragiTexts) -> bool {
        let edit = YuragiButton::new(texts.motion_edit, YuragiButtonVariant::Secondary);
        edit.show(ui).clicked()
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

/// What a list of movements offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveChoice {
    /// One of the app, or one that the diagram already has.
    Recipe(Recipe),
    /// One that the person keeps, by its place.
    Library(usize),
}

/// What a person asks for besides changing a field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnimationAsk {
    Curve(YuragiCurve),
    Steps,
    Use(usize),
}

/// Every movement there is: the ones of the person first.
pub fn move_choices<'a>(
    texts: &YuragiTexts,
    diagram: &'a Diagram,
    kept: &'a [OwnAnimation],
) -> Vec<YuragiChoice<'a, MoveChoice>> {
    let here = diagram.animations();
    let own = here.iter().map(|(id, own)| YuragiChoice {
        value: MoveChoice::Recipe(Recipe::Own(*id)),
        label: own.name.as_str(),
    });
    let rest = kept.iter().enumerate();
    let rest = rest.filter(|(_, one)| !here.values().any(|own| own.name == one.name));
    let rest = rest.map(|(index, one)| YuragiChoice {
        value: MoveChoice::Library(index),
        label: one.name.as_str(),
    });
    let recipes = Recipe::ALL.map(|recipe| YuragiChoice {
        value: MoveChoice::Recipe(recipe),
        label: recipe_name(recipe, texts),
    });
    own.chain(rest).chain(recipes).collect()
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
