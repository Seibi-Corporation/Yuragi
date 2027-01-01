use egui::Ui;

use super::super::super::super::data::models::{
    Diagram, ObjectId, Reach, Shape, StateTag, Story, StoryKind,
};
use super::super::super::super::data::services::{UnfoldWords, unfold};
use super::super::super::state::EditorState;
use super::super::names::editor_names::state_names;
use super::super::names::tale_names::label_words;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiIconButton,
    YuragiSelect, YuragiText, YuragiTextField,
};

/// More states than these go in a list: as buttons they would fill the panel.
const MANY: usize = YuragiSizes::CHOICES_AT_ONCE;

/// The states of a widget, and what is in each one.
pub struct StateFields;

impl StateFields {
    /// The states of the widget. What is changed belongs to the chosen one.
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let ids = state.selected_widget();
        let names = state_names(state.diagram(), &ids, texts);
        let now = state.diagram().state_now(&ids);
        let muted = YuragiColors::of(ui.ctx()).muted;
        let choices: Vec<_> =
            names.iter().map(|(value, label)| YuragiChoice { value: *value, label }).collect();
        let chosen = if names.len() > MANY {
            walk(ui, texts, &choices, now.id)
        } else {
            YuragiChoiceGroup::new(texts.editor_states, &choices).show(ui, now.id)
        };
        if let Some(chosen) = chosen {
            state.show_state(chosen);
        }
        let hint = if names.len() > 1 { texts.editor_states_use } else { texts.editor_states_hint };
        YuragiText::new(hint, YuragiTypography::CAPTION).color(muted).show(ui);
        if names.len() > 1 {
            reach(ui, texts, state);
            away(ui, texts, state, ids.len());
        }
        if now.id != 0 {
            let mut name = now.name.clone();
            if YuragiTextField::new(texts.editor_state_name).show(ui, &mut name).changed() {
                state.rename_state(&StateTag { id: now.id, name });
            }
        }
        ui.horizontal_wrapped(|ui| {
            let add = YuragiButton::new(texts.editor_state_add, YuragiButtonVariant::Secondary);
            if add.icon(YuragiIcons::PLUS).show(ui).clicked() {
                let number = names.len();
                state.add_state(&texts.editor_state_new(&number.to_string()));
            }
            if now.id != 0 {
                let remove =
                    YuragiButton::new(texts.editor_state_remove, YuragiButtonVariant::Text);
                if remove.show(ui).clicked() {
                    state.remove_state(now.id);
                }
            }
        });
    }

    /// A story becomes pieces with states. Says if the person asked for it.
    pub fn take_apart(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        id: ObjectId,
    ) -> bool {
        let button = YuragiButton::new(texts.editor_take_apart, YuragiButtonVariant::Primary);
        let is_asked = button.show(ui).clicked();
        let muted = YuragiColors::of(ui.ctx()).muted;
        let hint = YuragiText::new(texts.editor_take_apart_hint, YuragiTypography::CAPTION);
        hint.color(muted).show(ui);
        if is_asked {
            let step = |step: usize| texts.editor_step(&step.to_string());
            let label = |label| label_words(label, texts);
            state.take_apart(id, &UnfoldWords { label: &label, step: &step });
        }
        is_asked
    }
}

/// A ready-made animation, open: its pieces, to do anything with them.
pub fn template(kind: StoryKind, texts: &YuragiTexts) -> Diagram {
    let label = |label| label_words(label, texts);
    let step = |step: usize| texts.editor_step(&step.to_string());
    unfold(&Story::new(kind), &UnfoldWords { label: &label, step: &step })
}

/// A list, and a button at each side of the steps to go one by one.
fn walk(
    ui: &mut Ui,
    texts: &YuragiTexts,
    choices: &[YuragiChoice<'_, u32>],
    now: u32,
) -> Option<u32> {
    let mut chosen = YuragiSelect::new(texts.editor_states, choices).show(ui, now);
    let at = choices.iter().position(|one| one.value == now).unwrap_or_default();
    ui.horizontal(|ui| {
        let ways = [
            (YuragiIcons::STEP_BACK, texts.editor_state_before, at.checked_sub(1)),
            (YuragiIcons::STEP, texts.editor_state_after, Some(at + 1)),
        ];
        for (icon, label, to) in ways {
            let to = to.and_then(|to| choices.get(to)).map(|one| one.value);
            let button = YuragiIconButton::new(icon, label).enabled(to.is_some());
            if button.show(ui).clicked() {
                chosen = to;
            }
        }
    });
    chosen
}

/// Which states take what is changed now.
fn reach(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    ui.add_space(YuragiSpacing::GAP_8);
    let choices = Reach::ALL.map(|value| {
        let label = match value {
            Reach::This => texts.editor_reach_this,
            Reach::All => texts.editor_reach_all,
        };
        YuragiChoice { value, label }
    });
    let group = YuragiChoiceGroup::new(texts.editor_reach, &choices);
    if let Some(reach) = group.show(ui, state.reach) {
        state.reach = reach;
    }
}

/// For some parts of a widget, and not for all of it.
fn away(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, all: usize) {
    if state.selected_shapes().count() >= all {
        return;
    }
    ui.add_space(YuragiSpacing::GAP_8);
    let choices = [
        YuragiChoice { value: false, label: texts.editor_away_no },
        YuragiChoice { value: true, label: texts.editor_away_yes },
    ];
    let is_away = state.selected_shapes().all(Shape::is_away);
    if let Some(is_away) = YuragiChoiceGroup::new(texts.editor_away, &choices).show(ui, is_away) {
        state.set_away(is_away);
    }
    ui.add_space(YuragiSpacing::GAP_8);
    let like = YuragiButton::new(texts.editor_like, YuragiButtonVariant::Secondary);
    if like.icon(YuragiIcons::DUPLICATE).show(ui).clicked() {
        state.add_like();
    }
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.editor_like_hint, YuragiTypography::CAPTION).color(muted).show(ui);
}
