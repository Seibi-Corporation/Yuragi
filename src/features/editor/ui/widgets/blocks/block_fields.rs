use egui::{Sense, Ui, vec2};

use super::super::super::super::data::models::{
    Animation, BlockKind, Check, Condition, Effect, Noise, ObjectId, Recipe,
};
use super::super::motion::animation_fields::{AnimationAsk, MoveChoice, curve_choices};
use super::super::names::block_names::{BlockLists, check_name, effect_name};
use super::super::names::editor_names::swatch_name;
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiCanvas, YuragiIcons, YuragiSizes, YuragiSwatch, YuragiTypography};
use crate::core::widgets::{YuragiChoice, YuragiIconButton, YuragiNumberField, YuragiSelect};

/// The words and the fields of a piece, as a sentence.
pub struct BlockFields;

impl BlockFields {
    /// Gives back what else the person asks for.
    pub fn show(ui: &mut Ui, lists: &BlockLists<'_>, kind: &mut BlockKind) -> Option<AnimationAsk> {
        let texts = lists.texts;
        match kind {
            BlockKind::Do { target, effect } => return deed(ui, lists, target, effect),
            BlockKind::Move { target, by, seconds, curve } => {
                word(ui, texts.blocks_move);
                object(ui, lists, target, false);
                let far = BlockKind::FARTHEST;
                for (label, by) in [texts.blocks_right, texts.blocks_down].into_iter().zip(by) {
                    word(ui, label);
                    number(ui, label, by, [-far, far], 0);
                }
                time(ui, texts, seconds);
                return curve_field(ui, lists, curve);
            }
            BlockKind::Wait { seconds } => {
                word(ui, texts.blocks_wait);
                let limits = [0.0, Animation::LONGEST];
                number(ui, texts.blocks_seconds, seconds, limits, 2);
                word(ui, texts.blocks_seconds);
            }
            BlockKind::Repeat { times, .. } => {
                word(ui, texts.blocks_repeat);
                let mut shown = f32::from(*times);
                let limits = [1.0, f32::from(BlockKind::MOST_TIMES)];
                if number(ui, texts.blocks_times, &mut shown, limits, 0) {
                    *times = whole(shown);
                }
                word(ui, texts.blocks_times);
            }
            BlockKind::Turn { to } => {
                word(ui, texts.pages_go);
                let select = YuragiSelect::new(texts.pages_go, lists.pages).inline();
                if let Some(page) = select.show(ui, *to) {
                    *to = page;
                }
            }
            BlockKind::Forever { .. } => word(ui, texts.blocks_forever),
            BlockKind::If { condition, .. } => condition_fields(ui, lists, condition),
        }
        None
    }
}

/// Painted, because the piece already says it all to who hears it, and as tall
/// as the fields, so every row is even.
pub fn word(ui: &mut Ui, text: &str) {
    let color = ui.visuals().text_color();
    let font = YuragiTypography::LABEL.font();
    let words = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let size = vec2(words.size().x, YuragiSizes::CONTROL_SMALL);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let corner = rect.left_center() - vec2(0.0, words.size().y / 2.0);
    ui.painter().galley(corner, words, color);
}

/// Says if the person changed it.
fn number(ui: &mut Ui, label: &str, value: &mut f32, limits: [f32; 2], decimals: usize) -> bool {
    let field = YuragiNumberField::new(label, YuragiSizes::BLOCK_NUMBER).inline();
    let field = field.least(limits[0]).most(limits[1]).decimals(decimals);
    field.show(ui, value).changed()
}

fn time(ui: &mut Ui, texts: &YuragiTexts, seconds: &mut f32) {
    word(ui, texts.blocks_in);
    number(ui, texts.blocks_seconds, seconds, [Animation::SHORTEST, Animation::LONGEST], 2);
    word(ui, texts.blocks_seconds);
}

fn object(ui: &mut Ui, lists: &BlockLists<'_>, chosen: &mut ObjectId, only_parts: bool) {
    let all = lists.objects.iter().filter(|one| one.is_part || !only_parts || one.id == *chosen);
    let choices: Vec<_> =
        all.map(|one| YuragiChoice { value: one.id, label: one.name.as_str() }).collect();
    let select = YuragiSelect::new(lists.texts.blocks_object, &choices).inline();
    if let Some(id) = select.show(ui, *chosen) {
        *chosen = id;
    }
}

fn condition_fields(ui: &mut Ui, lists: &BlockLists<'_>, condition: &mut Condition) {
    let texts = lists.texts;
    word(ui, texts.blocks_if);
    object(ui, lists, &mut condition.object, true);
    let limit = match condition.check {
        Check::Above(limit) | Check::Below(limit) => limit,
        Check::IsOn | Check::IsOff => YuragiCanvas::LEVEL_FULL / 2.0,
    };
    let checks = [Check::IsOn, Check::IsOff, Check::Above(limit), Check::Below(limit)];
    let checks = checks.map(|value| YuragiChoice { value, label: check_name(value, texts) });
    let select = YuragiSelect::new(texts.editor_check, &checks).inline();
    if let Some(check) = select.show(ui, condition.check) {
        condition.check = check;
    }
    if let Check::Above(limit) | Check::Below(limit) = &mut condition.check {
        number(ui, texts.editor_amount, limit, [0.0, YuragiCanvas::LEVEL_FULL], 0);
    }
}

fn deed(
    ui: &mut Ui,
    lists: &BlockLists<'_>,
    target: &mut ObjectId,
    effect: &mut Effect,
) -> Option<AnimationAsk> {
    let texts = lists.texts;
    word(ui, effect_name(*effect, texts));
    if let Effect::Sound { noise, volume } = effect {
        return noise_fields(ui, lists, noise, volume);
    }
    let needs_part = matches!(
        effect,
        Effect::TurnOn | Effect::TurnOff | Effect::Toggle | Effect::Copy | Effect::SetLevel(_)
    );
    object(ui, lists, target, needs_part);
    match effect {
        Effect::SetLevel(level) => {
            number(ui, texts.editor_amount, level, [0.0, YuragiCanvas::LEVEL_FULL], 0);
        }
        Effect::Paint(swatch) => {
            let choices = YuragiSwatch::ALL
                .map(|value| YuragiChoice { value, label: swatch_name(value, texts) });
            let select = YuragiSelect::new(texts.editor_color, &choices).inline();
            if let Some(picked) = select.show(ui, *swatch) {
                *swatch = picked;
            }
        }
        Effect::Animate(animation) => {
            let select = YuragiSelect::new(texts.editor_movement, lists.moves).inline();
            match select.show(ui, MoveChoice::Recipe(animation.recipe)) {
                Some(MoveChoice::Library(index)) => return Some(AnimationAsk::Use(index)),
                Some(MoveChoice::Recipe(recipe)) => {
                    // The curves of the ones of a person are in their steps.
                    let is_own = matches!(recipe, Recipe::Own(_));
                    let new = if is_own { Animation::even } else { Animation::new };
                    *animation = new(recipe, animation.seconds);
                }
                None => {}
            }
            time(ui, texts, &mut animation.seconds);
            let steps = YuragiIconButton::new(YuragiIcons::ANIMATION, texts.motion_edit).small();
            return steps.show(ui).clicked().then_some(AnimationAsk::Steps);
        }
        Effect::Morph { into, seconds, curve } => {
            word(ui, texts.blocks_into);
            let others = lists.objects.iter().filter(|one| one.id != *target);
            let others: Vec<_> = others
                .map(|one| YuragiChoice { value: one.id, label: one.name.as_str() })
                .collect();
            let select = YuragiSelect::new(texts.editor_morph_into, &others).inline();
            if let Some(chosen) = select.show(ui, *into) {
                *into = chosen;
            }
            time(ui, texts, seconds);
            return curve_field(ui, lists, curve);
        }
        Effect::EachState { seconds, rests, curve } => {
            time(ui, texts, seconds);
            word(ui, texts.blocks_resting);
            number(ui, texts.blocks_resting, rests, [0.0, Animation::LONGEST], 2);
            word(ui, texts.blocks_seconds);
            return curve_field(ui, lists, curve);
        }
        Effect::NextState { seconds, curve } | Effect::PreviousState { seconds, curve } => {
            time(ui, texts, seconds);
            return curve_field(ui, lists, curve);
        }
        Effect::GoTo { state, seconds, curve } => {
            let states = lists.states(*target).iter();
            let states: Vec<_> =
                states.map(|(value, label)| YuragiChoice { value: *value, label }).collect();
            let select = YuragiSelect::new(texts.editor_states, &states).inline();
            if let Some(chosen) = select.show(ui, *state) {
                *state = chosen;
            }
            time(ui, texts, seconds);
            return curve_field(ui, lists, curve);
        }
        _ => {}
    }
    None
}

/// A list with the curves, and a button that opens their editor.
fn curve_field(
    ui: &mut Ui,
    lists: &BlockLists<'_>,
    curve: &mut YuragiCurve,
) -> Option<AnimationAsk> {
    let texts = lists.texts;
    let mut choices: Vec<_> = curve_choices(texts, lists.curves).collect();
    if !choices.iter().any(|choice| choice.value == *curve) {
        choices.push(YuragiChoice { value: *curve, label: texts.editor_curve_own });
    }
    let select = YuragiSelect::new(texts.editor_curve, &choices).inline();
    if let Some(chosen) = select.show(ui, *curve) {
        *curve = chosen;
    }
    let edit = YuragiIconButton::new(YuragiIcons::CURVE, texts.editor_curve_edit).small();
    edit.show(ui).clicked().then_some(AnimationAsk::Curve(*curve))
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "inside its limits")]
const fn whole(number: f32) -> u16 {
    number.round() as u16
}

/// Which sound, how loud, and a button to hear it.
fn noise_fields(
    ui: &mut Ui,
    lists: &BlockLists<'_>,
    noise: &mut Noise,
    volume: &mut f32,
) -> Option<AnimationAsk> {
    let texts = lists.texts;
    let all = lists.noises.iter();
    let mut choices: Vec<_> =
        all.map(|one| YuragiChoice { value: Some(one.value), label: one.label }).collect();
    choices.push(YuragiChoice { value: None, label: texts.motion_noise_file });
    let select = YuragiSelect::new(texts.motion_noise_list, &choices).inline();
    match select.show(ui, Some(*noise)) {
        Some(Some(chosen)) => {
            *noise = chosen;
            return Some(AnimationAsk::Hear(chosen, *volume));
        }
        Some(None) => return Some(AnimationAsk::Bring),
        None => {}
    }
    word(ui, texts.blocks_volume);
    number(ui, texts.blocks_volume, volume, [0.0, Noise::LOUDEST], 0);
    let hear = YuragiIconButton::new(YuragiIcons::SOUND, texts.motion_noise_hear).small();
    hear.show(ui).clicked().then_some(AnimationAsk::Hear(*noise, *volume))
}
