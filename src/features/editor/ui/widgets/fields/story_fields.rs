use egui::Ui;

use super::super::super::super::data::models::{Shape, Story, StoryKind};
use super::super::super::super::data::services::{story_place, story_steps};
use super::super::super::state::EditorState;
use super::super::names::story_names::story_name;
use super::state_fields::StateFields;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiChoice, YuragiChoiceGroup, YuragiNumberField, YuragiSelect, YuragiText, YuragiTextField,
};

/// What is being written, which may not be a number yet.
#[derive(Debug, Clone, Default)]
struct Draft {
    text: String,
    values: Vec<u8>,
    wrong: Option<String>,
}

/// What can be set in a story of computing.
pub struct StoryFields;

impl StoryFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let Some(was) = &shape.story else { return };
        let mut story = was.clone();
        ui.add_space(YuragiSpacing::GAP_8);
        if StateFields::take_apart(ui, texts, state, shape.id) {
            return;
        }
        ui.add_space(YuragiSpacing::GAP_12);
        let kinds: Vec<_> = StoryKind::all()
            .map(|kind| YuragiChoice { value: kind, label: story_name(kind, texts) })
            .collect();
        if let Some(kind) = YuragiSelect::new(texts.stories_what, &kinds).show(ui, story.kind) {
            let new = Story::new(kind);
            story = Story { pace: story.pace, repeats: story.repeats, ..new };
        }
        if story.kind.has_values() {
            values(ui, texts, shape, &mut story);
        }
        if story.kind.has_target() {
            let [least, most] = story.kind.target_ends().map(f32::from);
            let label = match story.kind {
                StoryKind::Fibonacci => texts.stories_until,
                StoryKind::Hanoi => texts.stories_disks,
                StoryKind::Queens => texts.stories_queens,
                StoryKind::Calls => texts.stories_of,
                StoryKind::List => texts.stories_new,
                _ => texts.stories_target,
            };
            let mut target = f32::from(story.target);
            let field = YuragiNumberField::new(label, ui.available_width());
            field.least(least).most(most).show(ui, &mut target);
            story.target = target.round() as u8;
        }
        let field = YuragiNumberField::new(texts.stories_pace, ui.available_width());
        field.least(Story::PACES[0]).most(Story::PACES[1]).show(ui, &mut story.pace);
        let ways = [
            YuragiChoice { value: false, label: texts.stories_asked },
            YuragiChoice { value: true, label: texts.stories_alone },
        ];
        ui.add_space(YuragiSpacing::GAP_8);
        if let Some(repeats) =
            YuragiChoiceGroup::new(texts.stories_starts, &ways).show(ui, story.repeats)
        {
            story.repeats = repeats;
        }
        if story != *was {
            state.set_story(shape.id, story);
            return;
        }
        step(ui, texts, state, shape, was);
    }
}

fn values(ui: &mut Ui, texts: &YuragiTexts, shape: &Shape, story: &mut Story) {
    let id = egui::Id::unique(("yuragi_values", shape.id.0));
    let kept: Option<Draft> = ui.data(|data| data.get_temp(id));
    // Undo, or another story, can bring something else.
    let mut draft = kept.filter(|draft| draft.values == story.values).unwrap_or_else(|| Draft {
        text: Story::write(&story.values),
        values: story.values.clone(),
        wrong: None,
    });
    if YuragiTextField::new(texts.stories_values).show(ui, &mut draft.text).changed() {
        draft.wrong = match Story::read(&draft.text) {
            Ok(values) => {
                draft.values.clone_from(&values);
                story.values = values;
                None
            }
            Err(word) => Some(word),
        };
    }
    let colors = YuragiColors::of(ui.ctx());
    let color = if draft.wrong.is_some() { colors.error.text } else { colors.muted };
    let hint = texts.stories_values_hint;
    YuragiText::new(hint, YuragiTypography::CAPTION).color(color).show(ui);
    ui.data_mut(|data| data.insert_temp(id, draft));
}

/// The step that is seen in the drawing.
fn step(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape, story: &Story) {
    let steps = story_steps(story);
    let was = story_place(shape.level, steps).0;
    let mut step = was as f32;
    let field = YuragiNumberField::new(texts.stories_step, ui.available_width());
    let field = field.least(0.0).most(steps as f32).show(ui, &mut step);
    if step.round() as usize != was {
        state.set_story_step(shape.id, step.round() as usize, steps);
    }
    if field.drag_stopped() || field.lost_focus() {
        state.close_step();
    }
}
