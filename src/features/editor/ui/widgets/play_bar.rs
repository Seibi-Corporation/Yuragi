use egui::Ui;

use super::super::state::EditorState;
use super::editor_toolbar::tip;
use crate::core::constants::YuragiShortcuts;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSpacing};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiText};

/// What shows over the canvas while the diagram is used.
pub struct PlayBar;

impl PlayBar {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        ui.horizontal(|ui| {
            let stop = YuragiButton::new(texts.editor_stop, YuragiButtonVariant::Accent);
            let tip = tip(ui, texts, texts.editor_stop, YuragiAction::Test);
            let stop = stop.icon(YuragiIcons::STOP).show(ui).on_hover_text(tip);
            ui.add_space(YuragiSpacing::GAP_4);
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::body(texts.editor_testing).color(muted).truncated().show(ui);
            let by_keys = YuragiKeys::pressed(ui, YuragiAction::Test)
                || ui.input_mut(|input| input.consume_shortcut(&YuragiShortcuts::CANCEL));
            if stop.clicked() || by_keys {
                state.stop_test();
            }
        });
    }
}
