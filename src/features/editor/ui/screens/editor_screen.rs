use egui::{CentralPanel, Frame, Panel, Stroke, Ui};

use super::super::state::EditorState;
use super::super::widgets::{Canvas, EditorToolbar, Inspector, ShapesPanel, Shortcuts};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiBorders, YuragiColors, YuragiSizes, YuragiSpacing};

/// What the person asked for. The app decides where it leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    Leave,
}

pub struct EditorScreen;

impl EditorScreen {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) -> Option<EditorAction> {
        let colors = YuragiColors::of(ui.ctx());
        let panel = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.divider))
            .inner_margin(YuragiSpacing::GAP_8);
        let leaves = Panel::top("editor_toolbar")
            .show_separator_line(false)
            .frame(panel)
            .show(ui, |ui| EditorToolbar::show(ui, texts, state))
            .inner;
        Panel::left("editor_shapes")
            .exact_size(YuragiSizes::SHAPES_PANEL)
            .resizable(false)
            .show_separator_line(false)
            .frame(panel)
            .show(ui, |ui| ShapesPanel::show(ui, texts, state));
        // Only with something selected: the canvas keeps its corner, so
        // nothing on it moves when the panel comes and goes.
        if !state.selection().is_empty() {
            Panel::right("editor_inspector")
                .exact_size(YuragiSizes::INSPECTOR)
                .resizable(false)
                .show_separator_line(false)
                .frame(panel.inner_margin(YuragiSpacing::GAP_12))
                .show(ui, |ui| Inspector::show(ui, texts, state));
        }
        CentralPanel::default()
            .frame(Frame::new().fill(colors.background))
            .show(ui, |ui| Canvas::show(ui, texts, state));
        Shortcuts::answer(ui, state);
        leaves.then_some(EditorAction::Leave)
    }
}
