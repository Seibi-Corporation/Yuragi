use egui::{Id, Ui};

use super::super::super::super::data::models::{Plan, Shape};
use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcon, YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiCheck, YuragiChoice, YuragiChoiceGroup,
    YuragiNumberField, YuragiSelect, YuragiText, YuragiTextField,
};

/// The tasks of a plan, one at a time.
pub struct PlanFields;

impl PlanFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let Some(was) = &shape.plan else { return };
        let mut plan = was.clone();
        let id = Id::unique(("yuragi_plan_task", shape.id.0));
        let mut chosen: usize = ui.data(|data| data.get_temp(id)).unwrap_or_default();
        chosen = chosen.min(plan.tasks.len().saturating_sub(1));
        ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
        if !plan.tasks.is_empty() {
            let names = names(&plan, texts);
            let choices: Vec<_> = choices(&names).collect();
            if let Some(other) = YuragiSelect::new(texts.plans_task, &choices).show(ui, chosen) {
                chosen = other;
            }
            task(ui, texts, &mut plan, chosen);
            when(ui, texts, &plan, chosen);
            order(ui, texts, &mut plan, &mut chosen);
        }
        if plan.tasks.len() < Plan::MOST && press(ui, texts.plans_add, YuragiIcons::PLUS, true) {
            let name = texts.plans_numbered(&(plan.tasks.len() + 1).to_string());
            chosen = plan.add(name).unwrap_or(chosen);
        }
        if YuragiCheck::new(texts.plans_urgent, plan.is_marked).show(ui).clicked() {
            plan.is_marked = !plan.is_marked;
        }
        let ways = [
            YuragiChoice { value: false, label: texts.stories_asked },
            YuragiChoice { value: true, label: texts.stories_alone },
        ];
        if let Some(repeats) =
            YuragiChoiceGroup::new(texts.stories_starts, &ways).show(ui, plan.repeats)
        {
            plan.repeats = repeats;
        }
        ui.data_mut(|data| data.insert_temp(id, chosen));
        if plan != *was {
            state.set_plan(shape.id, plan);
        }
    }
}

fn names(plan: &Plan, texts: &YuragiTexts) -> Vec<String> {
    let named = plan.tasks.iter().enumerate();
    named.map(|(index, task)| texts.plans_named(&(index + 1).to_string(), &task.name)).collect()
}

fn choices(names: &[String]) -> impl Iterator<Item = YuragiChoice<'_, usize>> {
    names.iter().enumerate().map(|(value, label)| YuragiChoice { value, label })
}

fn task(ui: &mut Ui, texts: &YuragiTexts, plan: &mut Plan, chosen: usize) {
    let names = names(plan, texts);
    let befores: Vec<_> = std::iter::once(YuragiChoice { value: None, label: texts.plans_first })
        .chain(
            choices(&names)
                .filter(|one| plan.can_follow(chosen, one.value))
                .map(|one| YuragiChoice { value: Some(one.value), label: one.label }),
        )
        .collect();
    let Some(task) = plan.tasks.get_mut(chosen) else { return };
    YuragiTextField::new(texts.plans_name).show(ui, &mut task.name);
    if task.name.chars().count() > Plan::LETTERS {
        task.name = task.name.chars().take(Plan::LETTERS).collect();
    }
    ui.horizontal(|ui| {
        let width = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
        let mut days = f32::from(task.days);
        let field = YuragiNumberField::new(texts.plans_long, width);
        field.least(0.0).most(f32::from(Plan::LONGEST)).show(ui, &mut days);
        task.days = days.round() as u16;
        let mut done = f32::from(task.done);
        let field = YuragiNumberField::new(texts.plans_done, width);
        field.least(0.0).most(f32::from(Plan::DONE)).show(ui, &mut done);
        task.done = done.round() as u8;
    });
    if let Some(after) = YuragiSelect::new(texts.plans_after, &befores).show(ui, task.after) {
        task.after = after;
    }
}

/// When it begins and ends, and if it can be late.
fn when(ui: &mut Ui, texts: &YuragiTexts, plan: &Plan, chosen: usize) {
    let (Some(task), Some(start)) = (plan.tasks.get(chosen), plan.starts().get(chosen).copied())
    else {
        return;
    };
    let end = start + u32::from(task.days);
    let words = if task.days == 0 {
        texts.plans_moment(&end.to_string())
    } else {
        texts.plans_when(&(start + 1).to_string(), &end.to_string())
    };
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(&words, YuragiTypography::CAPTION).color(muted).show(ui);
    if plan.urgent().get(chosen) == Some(&true) {
        YuragiText::new(texts.plans_no_wait, YuragiTypography::CAPTION).color(muted).show(ui);
    }
}

fn order(ui: &mut Ui, texts: &YuragiTexts, plan: &mut Plan, chosen: &mut usize) {
    let (place, last) = (*chosen, plan.tasks.len() - 1);
    if press(ui, texts.plans_up, YuragiIcons::RISE, place > 0) {
        plan.swap(place, place - 1);
        *chosen = place - 1;
    }
    if press(ui, texts.plans_down, YuragiIcons::SINK, place < last) {
        plan.swap(place, place + 1);
        *chosen = place + 1;
    }
    if press(ui, texts.plans_remove, YuragiIcons::DELETE, last > 0) {
        plan.remove(place);
        *chosen = place.min(last - 1);
    }
}

fn press(ui: &mut Ui, words: &str, icon: YuragiIcon, is_enabled: bool) -> bool {
    let button = YuragiButton::new(words, YuragiButtonVariant::Secondary);
    button.icon(icon).enabled(is_enabled).show(ui).clicked()
}
