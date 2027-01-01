use egui::Ui;

use super::super::super::state::{EditorState, LibraryState};
use super::super::blocks::blocks_panel::BlocksPanel;
use super::super::names::editor_names::{problem_text, short_name};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiChoice, YuragiChoiceGroup, YuragiCodeField, YuragiNotice, YuragiText, YuragiTone,
};

/// What moves and what answers: the timeline as code, or the blocks of what is
/// selected.
pub struct RigPanel;

impl RigPanel {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
        let ways = [
            YuragiChoice { value: false, label: texts.studio_code },
            YuragiChoice { value: true, label: texts.studio_blocks },
        ];
        let group = YuragiChoiceGroup::new(texts.studio_rig_shows, &ways).without_title();
        if group.show(ui, state.blocks().is_open).is_some() {
            state.toggle_blocks();
        }
        ui.add_space(YuragiSpacing::GAP_8);
        if state.blocks().is_open {
            BlocksPanel::show(ui, texts, state, library);
        } else {
            code(ui, texts, state);
        }
    }
}

fn code(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let shapes = state.diagram().shapes().iter();
    let names: Vec<_> = shapes.map(|shape| (shape.id, short_name(shape, texts))).collect();
    state.refresh_code(&names, texts);
    let Some(studio) = state.studio() else { return };
    let mut written = studio.code().to_owned();
    let problem = studio.problems().first().map(|problem| problem_text(problem, texts));
    // What says how it goes stays in view, below.
    let name = YuragiTypography::CAPTION.line + YuragiSpacing::GAP_8;
    let below = YuragiTypography::BODY.line * BELOW + YuragiSpacing::GAP_16;
    let height = (ui.available_height() - below - name).max(YuragiSizes::CONTROL);
    let inset = egui::Frame::new().inner_margin(YuragiSpacing::GAP_4);
    let changed = inset
        .show(ui, |ui| YuragiCodeField::new(texts.motion_film_code, height).show(ui, &mut written));
    if changed.inner {
        state.set_film_code(written, &names);
    }
    ui.add_space(YuragiSpacing::GAP_8);
    if let Some(problem) = problem {
        YuragiNotice::new(&problem, YuragiTone::Error).show(ui);
    } else {
        let muted = YuragiColors::of(ui.ctx()).muted;
        let hint = YuragiText::new(texts.motion_film_code_hint, YuragiTypography::CAPTION);
        hint.color(muted).show(ui);
    }
}

/// The room for what is wrong, in lines.
const BELOW: f32 = YuragiSizes::STUDIO_LINES;
