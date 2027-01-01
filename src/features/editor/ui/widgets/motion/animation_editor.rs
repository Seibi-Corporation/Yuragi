use egui::{Context, Ui};

use super::super::super::super::data::models::{OwnAnimation, Recipe};
use super::super::super::super::data::services::copy_of;
use super::super::super::state::{AnimationEditing, EditorState, LibraryState};
use super::super::blocks::gesture_fields::GestureFields;
use super::super::blocks::step_fields::StepFields;
use super::super::names::editor_names::{problem_text, recipe_name};
use super::animation_preview::AnimationPreview;
use super::point_track::PointTrack;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiColors, YuragiMotion, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiModal, YuragiNotice,
    YuragiNumberField, YuragiSelect, YuragiText, YuragiTextField, YuragiTone,
};

/// How many lines of code are in view, at the side of the fields and below.
const ROWS: usize = 11;
const ROWS_BELOW: usize = 5;

/// The panel where a person makes animations of their own.
pub struct AnimationEditor;

/// What the person did.
enum Answer {
    Save,
    Cancel,
    Delete(String),
}

impl AnimationEditor {
    pub fn show(
        ctx: &Context,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
    ) {
        let Some(editing) = state.animation_editing_mut() else { return };
        editing.propose_name(texts.motion_proposed, library.animations());
        let width = YuragiSizes::ANIMATION_EDITOR;
        let can_save = editing.can_save();
        let name = editing.animation.name.trim().to_owned();
        let is_kept = library.animations().iter().any(|kept| kept.name == name);
        let mut gestures = None;
        let shows_gestures = editing.shows_gestures;
        let table = |ui: &mut Ui| {
            pages(ui, texts, &mut editing.shows_gestures);
            if editing.shows_gestures {
                let (now, kept) = (library.gestures(), library.animations());
                gestures = GestureFields::show(ui, texts, now, kept);
            } else {
                content(ui, texts, editing, library.animations());
            }
        };
        let (answer, left) = YuragiModal::show(ctx, width, table, |ui| {
            if shows_gestures {
                // They count at once: there is nothing to save.
                let done = YuragiButton::new(texts.settings_done, YuragiButtonVariant::Primary);
                return done.show(ui).clicked().then_some(Answer::Cancel);
            }
            let button = YuragiButton::new;
            let save = button(texts.motion_save, YuragiButtonVariant::Primary);
            let cancel = button(texts.common_cancel, YuragiButtonVariant::Text);
            let saved = save.enabled(can_save).show(ui).clicked().then_some(Answer::Save);
            let cancelled = cancel.show(ui).clicked().then_some(Answer::Cancel);
            let delete = button(texts.motion_delete, YuragiButtonVariant::Text);
            let deleted = is_kept && delete.show(ui).clicked();
            saved.or(cancelled).or(deleted.then_some(Answer::Delete(name)))
        });
        if let Some(gestures) = gestures {
            library.set_gestures(gestures);
        }
        match answer {
            Some(Answer::Save) => {
                if let Some(animation) = state.save_animation() {
                    library.add_animation(&animation);
                }
            }
            Some(Answer::Delete(name)) => {
                library.remove_animation(&name);
                state.cancel_animation();
            }
            Some(Answer::Cancel) => state.cancel_animation(),
            None if left => state.cancel_animation(),
            None => {}
        }
    }
}

/// The title, and the two pages of the panel.
fn pages(ui: &mut Ui, texts: &YuragiTexts, shows_gestures: &mut bool) {
    YuragiText::new(texts.motion_title, YuragiTypography::TITLE_2).show(ui);
    let choices = [
        YuragiChoice { value: false, label: texts.motion_create },
        YuragiChoice { value: true, label: texts.motion_gestures },
    ];
    if let Some(page) = YuragiChoiceGroup::new(texts.motion_pages, &choices)
        .without_title()
        .show(ui, *shows_gestures)
    {
        *shows_gestures = page;
    }
    ui.add_space(YuragiSpacing::GAP_4);
}

fn content(
    ui: &mut Ui,
    texts: &YuragiTexts,
    editing: &mut AnimationEditing,
    kept: &[OwnAnimation],
) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::body(texts.motion_hint).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_8);
    if ui.available_width() < YuragiSizes::ANIMATION_COLUMNS {
        table(ui, texts, editing, kept);
        ui.add_space(YuragiSpacing::GAP_12);
        code(ui, texts, editing, ROWS_BELOW);
        return;
    }
    let width = (ui.available_width() - YuragiSpacing::GAP_16) / 2.0;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_16;
        ui.vertical(|ui| {
            ui.set_width(width);
            table(ui, texts, editing, kept);
        });
        ui.vertical(|ui| {
            ui.set_width(width);
            code(ui, texts, editing, ROWS);
        });
    });
}

fn table(ui: &mut Ui, texts: &YuragiTexts, editing: &mut AnimationEditing, kept: &[OwnAnimation]) {
    ui.spacing_mut().item_spacing = egui::Vec2::splat(YuragiSpacing::GAP_8);
    start(ui, texts, editing, kept);
    let now = AnimationPreview::show(ui, editing);
    PointTrack::show(ui, texts, editing, now);
    StepFields::show(ui, texts, editing);
}

/// Which one to edit, and which one to copy.
fn start(ui: &mut Ui, texts: &YuragiTexts, editing: &mut AnimationEditing, kept: &[OwnAnimation]) {
    let half = (ui.available_width() - YuragiSpacing::GAP_8) / 2.0;
    let half_wide = |ui: &mut Ui, content: &mut dyn FnMut(&mut Ui)| {
        ui.vertical(|ui| {
            ui.set_width(half);
            content(ui);
        });
    };
    ui.horizontal_top(|ui| {
        half_wide(ui, &mut |ui| {
            let mut choices = vec![YuragiChoice { value: None, label: texts.motion_new }];
            choices.extend(
                kept.iter()
                    .enumerate()
                    .map(|(index, one)| YuragiChoice { value: Some(index), label: &one.name }),
            );
            let chosen = kept.iter().position(|one| one.name == editing.animation.name);
            let select = YuragiSelect::new(texts.motion_which, &choices);
            if let Some(picked) = select.show(ui, chosen) {
                let other = picked.and_then(|index| kept.get(index)).cloned();
                let other = other.unwrap_or_else(|| copy_of(Recipe::Pop));
                editing.load(other, texts);
            }
        });
        half_wide(ui, &mut |ui| {
            let mut choices = vec![YuragiChoice { value: None, label: texts.motion_nothing }];
            choices.extend(Recipe::POSES.map(|recipe| YuragiChoice {
                value: Some(recipe),
                label: recipe_name(recipe, texts),
            }));
            let select = YuragiSelect::new(texts.motion_start, &choices);
            if let Some(Some(recipe)) = select.show(ui, None) {
                let name = editing.animation.name.clone();
                editing.load(OwnAnimation { name, ..copy_of(recipe) }, texts);
            }
        });
    });
}

fn code(ui: &mut Ui, texts: &YuragiTexts, editing: &mut AnimationEditing, rows: usize) {
    ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
    let quarter = (ui.available_width() - 2.0 * YuragiSpacing::GAP_8) / f32::from(4_u8);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        ui.vertical(|ui| {
            ui.set_width(2.0 * quarter);
            YuragiTextField::new(texts.motion_name).show(ui, &mut editing.animation.name);
        });
        YuragiNumberField::new(texts.editor_seconds, quarter)
            .least(YuragiMotion::SHORTEST)
            .most(YuragiMotion::LONGEST)
            .decimals(2)
            .show(ui, &mut editing.seconds);
        let mut repeats = f32::from(editing.animation.repeats);
        let field = YuragiNumberField::new(texts.motion_repeats, quarter)
            .least(1.0)
            .most(f32::from(OwnAnimation::MOST_REPEATS));
        if field.show(ui, &mut repeats).changed() {
            editing.set_repeats(whole(repeats), texts);
        }
    });
    let mut written = editing.code().to_owned();
    if YuragiTextField::new(texts.motion_code).rows(rows).show(ui, &mut written).changed() {
        editing.set_code(written);
    }
    let muted = YuragiColors::of(ui.ctx()).muted;
    if let Some(problem) = editing.problems().first() {
        YuragiNotice::new(&problem_text(problem, texts), YuragiTone::Error).show(ui);
    } else if editing.animation.flashes(editing.seconds) {
        YuragiNotice::new(texts.motion_flashes, YuragiTone::Warning).show(ui);
    } else {
        YuragiText::new(texts.motion_code_hint, YuragiTypography::CAPTION).color(muted).show(ui);
    }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a small number")]
const fn whole(number: f32) -> u8 {
    number.round() as u8
}
