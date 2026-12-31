use egui::{Frame, Stroke, Ui};

use super::super::super::data::models::{Check, Condition, Effect, Event, ObjectId, Rule, Shape};
use super::super::state::EditorState;
use super::editor_names::{short_name, swatch_name};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiRadius, YuragiSpacing, YuragiSwatch,
    YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiNumberField, YuragiSelect,
    YuragiSwatchChoice, YuragiSwatchPicker, YuragiText,
};

/// What an object does: when, only if, then.
pub struct RulesPanel;

/// An object of the lists.
struct Object {
    id: ObjectId,
    name: String,
    is_part: bool,
}

impl RulesPanel {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, source: &Shape) {
        YuragiText::new(texts.editor_actions, YuragiTypography::LABEL).show(ui);
        let colors = YuragiColors::of(ui.ctx());
        let hint = YuragiText::new(texts.editor_actions_hint, YuragiTypography::CAPTION);
        hint.color(colors.muted).show(ui);
        let shapes = state.diagram().shapes().iter();
        let objects: Vec<Object> = shapes
            .map(|shape| Object {
                id: shape.id,
                name: short_name(shape, texts),
                is_part: shape.kind.is_part(),
            })
            .collect();
        let rules: Vec<Rule> = state.diagram().rules_of(source.id).cloned().collect();
        let outline = Stroke::new(YuragiBorders::THIN, colors.divider);
        let card = Frame::new().stroke(outline).corner_radius(YuragiRadius::PANEL);
        for rule in rules {
            let mut changed = rule.clone();
            let removes = card
                .inner_margin(YuragiSpacing::GAP_8)
                .show(ui, |ui| {
                    ui.push_id(rule.id, |ui| edit(ui, texts, &objects, source, &mut changed)).inner
                })
                .inner;
            if removes {
                state.remove_rule(rule.id);
            } else if changed != rule {
                state.set_rule(&changed);
            }
        }
        let add = YuragiButton::new(texts.editor_action_add, YuragiButtonVariant::Secondary);
        if add.show(ui).clicked() {
            state.add_rule(source.id);
        }
    }
}

/// The fields of a rule. Says if the person removes it.
fn edit(
    ui: &mut Ui,
    texts: &YuragiTexts,
    objects: &[Object],
    source: &Shape,
    rule: &mut Rule,
) -> bool {
    let events = Event::ALL.map(|value| YuragiChoice { value, label: event_name(value, texts) });
    let is_part = source.kind.is_part();
    // A figure has no level that can change.
    let events: Vec<_> = events
        .into_iter()
        .filter(|one| is_part || matches!(one.value, Event::Pressed | Event::Started))
        .collect();
    if let Some(when) = YuragiSelect::new(texts.editor_when, &events).show(ui, rule.when) {
        rule.when = when;
    }
    condition(ui, texts, objects, rule);

    let targets: Vec<_> =
        objects.iter().map(|one| YuragiChoice { value: one.id, label: &one.name }).collect();
    if let Some(target) = YuragiSelect::new(texts.editor_then, &targets).show(ui, rule.target) {
        rule.target = target;
    }
    effect(ui, texts, objects, rule);
    let remove = YuragiButton::new(texts.editor_action_remove, YuragiButtonVariant::Text);
    remove.show(ui).clicked()
}

fn condition(ui: &mut Ui, texts: &YuragiTexts, objects: &[Object], rule: &mut Rule) {
    let mut choices = vec![YuragiChoice { value: None, label: texts.editor_always }];
    let parts = objects.iter().filter(|one| one.is_part);
    choices.extend(parts.map(|one| YuragiChoice { value: Some(one.id), label: &one.name }));
    let chosen = rule.only_if.map(|condition| condition.object);
    if let Some(object) = YuragiSelect::new(texts.editor_only_if, &choices).show(ui, chosen) {
        let check = rule.only_if.map_or(Check::IsOn, |condition| condition.check);
        rule.only_if = object.map(|object| Condition { object, check });
    }
    let Some(condition) = &mut rule.only_if else { return };
    let half = YuragiCanvas::LEVEL_FULL / 2.0;
    let limit = match condition.check {
        Check::Above(limit) | Check::Below(limit) => limit,
        Check::IsOn | Check::IsOff => half,
    };
    let checks = [
        YuragiChoice { value: Check::IsOn, label: texts.editor_is_on },
        YuragiChoice { value: Check::IsOff, label: texts.editor_is_off },
        YuragiChoice { value: Check::Above(limit), label: texts.editor_above },
        YuragiChoice { value: Check::Below(limit), label: texts.editor_below },
    ];
    let select = YuragiSelect::new(texts.editor_check, &checks);
    if let Some(check) = select.show(ui, condition.check) {
        condition.check = check;
    }
    if let Check::Above(limit) | Check::Below(limit) = &mut condition.check {
        amount(ui, texts, limit);
    }
}

fn effect(ui: &mut Ui, texts: &YuragiTexts, objects: &[Object], rule: &mut Rule) {
    let level = if let Effect::SetLevel(level) = rule.then {
        level
    } else {
        YuragiCanvas::LEVEL_FULL / 2.0
    };
    let swatch = if let Effect::Paint(swatch) = rule.then { swatch } else { YuragiSwatch::Amber };
    let for_parts = [
        YuragiChoice { value: Effect::Toggle, label: texts.editor_toggle },
        YuragiChoice { value: Effect::TurnOn, label: texts.editor_turn_on },
        YuragiChoice { value: Effect::TurnOff, label: texts.editor_turn_off },
        YuragiChoice { value: Effect::Copy, label: texts.editor_copy },
        YuragiChoice { value: Effect::SetLevel(level), label: texts.editor_set_level },
    ];
    let for_all = [
        YuragiChoice { value: Effect::Paint(swatch), label: texts.editor_paint },
        YuragiChoice { value: Effect::Show, label: texts.editor_show },
        YuragiChoice { value: Effect::Hide, label: texts.editor_hide },
    ];
    let is_part = objects.iter().any(|one| one.id == rule.target && one.is_part);
    let choices: Vec<_> = for_parts.into_iter().filter(|_| is_part).chain(for_all).collect();
    if !choices.iter().any(|choice| choice.value == rule.then) {
        // The new target cannot do what the last one did.
        rule.then = Effect::Paint(swatch);
    }
    if let Some(then) = YuragiSelect::new(texts.editor_does, &choices).show(ui, rule.then) {
        rule.then = then;
    }
    match &mut rule.then {
        Effect::SetLevel(level) => amount(ui, texts, level),
        Effect::Paint(swatch) => {
            let theme = YuragiTheme::current(ui.ctx());
            let choices = YuragiSwatch::ALL.map(|value| YuragiSwatchChoice {
                value,
                label: swatch_name(value, texts),
                colors: value.colors(theme),
            });
            let picker = YuragiSwatchPicker::new(texts.editor_color, &choices);
            if let Some(picked) = picker.show(ui, Some(*swatch)) {
                *swatch = picked;
            }
        }
        _ => {}
    }
}

fn amount(ui: &mut Ui, texts: &YuragiTexts, level: &mut f32) {
    let width = ui.available_width();
    YuragiNumberField::new(texts.editor_amount, width)
        .least(0.0)
        .most(YuragiCanvas::LEVEL_FULL)
        .show(ui, level);
}

const fn event_name(event: Event, texts: &YuragiTexts) -> &'static str {
    match event {
        Event::Pressed => texts.editor_pressed,
        Event::TurnedOn => texts.editor_turned_on,
        Event::TurnedOff => texts.editor_turned_off,
        Event::Changed => texts.editor_changed,
        Event::Started => texts.editor_started,
    }
}
