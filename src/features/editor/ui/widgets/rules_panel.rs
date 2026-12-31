use egui::{Frame, Stroke, Ui};

use super::super::super::data::models::{
    Animation, Check, Condition, Effect, Event, ObjectId, Recipe, Rule, SavedCurve, Shape,
};
use super::super::state::{CurveTarget, EditorState, LibraryState};
use super::animation_fields::{AnimationAsk, AnimationFields, MoveChoice, move_choices};
use super::editor_names::{short_name, swatch_name};
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSpacing,
    YuragiSwatch, YuragiTheme, YuragiTypography,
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
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &LibraryState,
        source: &Shape,
    ) {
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
        // Their own, because the rules change the diagram while they are used.
        let diagram = state.diagram().clone();
        let moves = move_choices(texts, &diagram, library.animations());
        let outline = Stroke::new(YuragiBorders::THIN, colors.divider);
        let card = Frame::new().stroke(outline).corner_radius(YuragiRadius::PANEL);
        for rule in rules {
            let mut changed = rule.clone();
            let asked = card
                .inner_margin(YuragiSpacing::GAP_8)
                .show(ui, |ui| {
                    let mut lists =
                        Lists { texts, objects: &objects, curves: library.curves(), moves: &moves };
                    ui.push_id(rule.id, |ui| edit(ui, &mut lists, source, &mut changed)).inner
                })
                .inner;
            if changed != rule {
                state.set_rule(&changed);
            }
            match asked {
                Some(Asked::Remove) => state.remove_rule(rule.id),
                Some(Asked::Animation(asked)) => {
                    let target = CurveTarget::Rule(rule.id);
                    match asked {
                        AnimationAsk::Curve(curve) => state.edit_curve(target, curve),
                        AnimationAsk::Steps => state.edit_animation(Some(target), texts),
                        AnimationAsk::Use(index) => {
                            if let Some(own) = library.animations().get(index) {
                                state.use_animation(target, own, None);
                            }
                        }
                    }
                }
                None => {}
            }
        }
        let add = YuragiButton::new(texts.editor_action_add, YuragiButtonVariant::Secondary);
        if add.show(ui).clicked() {
            state.add_rule(source.id);
        }
    }
}

/// What the lists of a rule offer.
struct Lists<'a> {
    texts: &'a YuragiTexts,
    objects: &'a [Object],
    curves: &'a [SavedCurve],
    moves: &'a [YuragiChoice<'a, MoveChoice>],
}

/// What a person asks for besides changing a field.
enum Asked {
    Remove,
    Animation(AnimationAsk),
}

/// The fields of a rule.
fn edit(ui: &mut Ui, lists: &mut Lists<'_>, source: &Shape, rule: &mut Rule) -> Option<Asked> {
    let (texts, objects) = (lists.texts, lists.objects);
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
    let curve = effect(ui, lists, rule).map(Asked::Animation);
    let remove = YuragiButton::new(texts.editor_action_remove, YuragiButtonVariant::Text);
    let removed = remove.show(ui).clicked();
    if removed { Some(Asked::Remove) } else { curve }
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

/// What the target does. Gives back what else the person wants.
fn effect(ui: &mut Ui, lists: &Lists<'_>, rule: &mut Rule) -> Option<AnimationAsk> {
    let (texts, objects) = (lists.texts, lists.objects);
    let animation = if let Effect::Animate(animation) = rule.then {
        animation
    } else {
        Animation::new(Recipe::Pulse, YuragiMotion::NORMAL)
    };
    let other = objects.iter().find(|one| one.id != rule.target).map(|one| one.id);
    let morph = match rule.then {
        Effect::Morph { .. } => Some(rule.then),
        _ => other.map(|into| Effect::Morph {
            into,
            seconds: YuragiMotion::NORMAL,
            curve: YuragiCurve::EASE_IN_OUT,
        }),
    };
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
        YuragiChoice { value: Effect::Animate(animation), label: texts.editor_animate },
        YuragiChoice { value: Effect::Show, label: texts.editor_show },
        YuragiChoice { value: Effect::Hide, label: texts.editor_hide },
    ];
    let is_part = objects.iter().any(|one| one.id == rule.target && one.is_part);
    let choices: Vec<_> = for_parts.into_iter().filter(|_| is_part).chain(for_all).collect();
    let morph = morph.map(|value| YuragiChoice { value, label: texts.editor_morph });
    let choices: Vec<_> = choices.into_iter().chain(morph).collect();
    if !choices.iter().any(|choice| choice.value == rule.then) {
        // The new target cannot do what the last one did.
        rule.then = Effect::Paint(swatch);
    }
    if let Some(then) = YuragiSelect::new(texts.editor_does, &choices).show(ui, rule.then) {
        rule.then = then;
    }
    match &mut rule.then {
        Effect::SetLevel(level) => amount(ui, texts, level),
        Effect::Animate(animation) => {
            return AnimationFields::animation(ui, texts, lists.moves, lists.curves, animation);
        }
        Effect::Morph { into, seconds, curve } => {
            let others = objects.iter().filter(|one| one.id != rule.target);
            let others: Vec<_> =
                others.map(|one| YuragiChoice { value: one.id, label: &one.name }).collect();
            let select = YuragiSelect::new(texts.editor_morph_into, &others);
            if let Some(chosen) = select.show(ui, *into) {
                *into = chosen;
            }
            AnimationFields::seconds(ui, texts, seconds);
            let asks = AnimationFields::curve(ui, texts, lists.curves, curve);
            return asks.then_some(AnimationAsk::Curve(*curve));
        }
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
    None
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
