use egui::{CentralPanel, Context, Frame, Panel, Rect, Stroke, Ui};

use super::super::super::data::services::Mermaid;
use super::super::state::{DeskState, EditorState, Habits, LibraryState};
use super::super::widgets::{
    AnimationEditor, Canvas, CompilerWindow, ContextMenuView, CurveEditor, DropHint, ExportWindow,
    FinderWindow, FromTextWindow, MathWindow, MiniMap, PlayBar, PlayCanvas, ReviewWindow, SeekBar,
    Shortcuts, SvgWindow, TableWindow, TimesPanel, TruthWindow, VideoWindow, start_map,
};
use super::desk_panels::DeskPanels;
use super::studio_panels::StudioPanels;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiBorders, YuragiColors, YuragiSizes, YuragiSpacing};

/// What shows on the right while nothing is selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The canvas keeps all the room.
    Nothing,
    Background,
    /// The parts of a widget.
    Parts,
}

/// The canvas with its panels, for a diagram or for a widget.
pub struct EditorPanels {
    frame: Frame,
}

impl EditorPanels {
    pub fn new(ctx: &Context, state: &mut EditorState, library: &LibraryState) -> Self {
        if !state.stage.habits.is_of(library.gestures(), library.animations()) {
            state.stage.habits = Habits::of(library.gestures(), library.animations());
        }
        let colors = YuragiColors::of(ctx);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.divider))
            .inner_margin(YuragiSpacing::GAP_8);
        Self { frame }
    }

    /// The diagram while it is used.
    pub fn play(&self, ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        self.top(ui, |ui| PlayBar::show(ui, texts, state));
        let window = ui.ctx().content_rect().height();
        if let Some(player) = state.player().filter(|_| state.shows_times)
            && player.circuit().is_some()
        {
            Panel::bottom("editor_times")
                .exact_size(TimesPanel::height(player, window))
                .resizable(false)
                .show_separator_line(false)
                .frame(self.frame)
                .show(ui, |ui| TimesPanel::show(ui, texts, player));
        }
        CentralPanel::no_frame().show(ui, |ui| PlayCanvas::show(ui, texts, state));
        TruthWindow::show(ui.ctx(), texts, state);
    }

    pub fn top<R>(&self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        let bar = Panel::top("editor_toolbar").show_separator_line(false).frame(self.frame);
        bar.show(ui, content).inner
    }

    pub fn bottom<R>(&self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        let bar = Panel::bottom("editor_status").show_separator_line(false).frame(self.frame);
        bar.show(ui, content).inner
    }

    /// The tabs of the pages, over the bar.
    pub fn pages(&self, ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
        // Always the same, or the canvas would jump with them.
        let margin = YuragiSpacing::GAP_4;
        let size = YuragiSizes::CONTROL + 2.0 * (margin + margin);
        let bar = Panel::bottom("editor_pages").exact_size(size).resizable(false);
        bar.show_separator_line(false).frame(self.frame.inner_margin(margin)).show(ui, content);
    }

    /// The bar of a recording, over the one of below.
    pub fn recording(&self, ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
        let size = YuragiSizes::CONTROL + 2.0 * YuragiSpacing::GAP_8;
        let bar = Panel::bottom("editor_recording").exact_size(size).resizable(false);
        let frame = self.frame.inner_margin(YuragiSpacing::GAP_4);
        bar.show_separator_line(false).frame(frame).show(ui, content);
    }

    /// Everything between the bars. Says if the person wants the library.
    pub fn show(
        &self,
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
        desk: &mut DeskState,
        side: Side,
    ) -> bool {
        if state.studio().is_some() {
            return StudioPanels::show(self, ui, texts, state, library, desk);
        }
        let (panels, mut wants_library) = (self, false);
        let over = Vec::new();
        let mut all = DeskPanels { panels, texts, state, library, desk, side, over, wants_library };
        all.docks(ui);
        let background = YuragiColors::of(ui.ctx()).background;
        CentralPanel::default()
            .frame(Frame::new().fill(background))
            .show(ui, |ui| Canvas::show(ui, texts, all.state));
        all.loose(ui.ctx());
        wants_library |= all.wants_library;
        self.floating(ui, texts, state, library);
        wants_library
    }

    /// What goes over the rest.
    pub fn floating(
        &self,
        ui: &Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
    ) {
        if ui.input(|input| !input.raw.hovered_files.is_empty()) {
            DropHint::show(ui, texts, state.camera.view());
        }
        FromTextWindow::show(ui.ctx(), texts, state);
        CompilerWindow::show(ui.ctx(), texts, state);
        SvgWindow::show(ui.ctx(), texts, state);
        MathWindow::show(ui.ctx(), texts, state);
        let place = state.camera.view();
        let seconds =
            (!state.diagram().shapes().is_empty()).then(|| state.diagram().film().seconds);
        VideoWindow::show(ui.ctx(), texts, &mut state.video, seconds, place);
        ContextMenuView::show(ui.ctx(), texts, state);
        FinderWindow::show(ui.ctx(), texts, state, library);
        ExportWindow::show(ui.ctx(), texts, state, place);
        SeekBar::show(ui.ctx(), texts, state, place);
        MiniMap::show(ui, texts, state);
        state.camera.set_free(Rect::EVERYTHING);
        ReviewWindow::show(ui.ctx(), texts, state, place);
        TableWindow::show(ui.ctx(), texts, state, place);
        CurveEditor::show(ui.ctx(), texts, state, library);
        AnimationEditor::show(ui.ctx(), texts, state, library);
    }

    pub const fn frame(&self) -> Frame {
        self.frame
    }

    /// The keys of the canvas and of its panels.
    pub fn keys(ui: &Ui, texts: &YuragiTexts, state: &mut EditorState, library: &mut LibraryState) {
        if YuragiKeys::pressed(ui, YuragiAction::Animations) {
            state.edit_animation(None, texts);
        }
        if YuragiKeys::pressed(ui, YuragiAction::Film) {
            state.toggle_film();
        }
        if YuragiKeys::pressed(ui, YuragiAction::Studio) {
            state.toggle_studio();
        }
        if YuragiKeys::pressed(ui, YuragiAction::Video) {
            state.video.open();
        }
        if YuragiKeys::pressed(ui, YuragiAction::Export) {
            state.open_export();
        }
        if YuragiKeys::pressed(ui, YuragiAction::Find) {
            state.open_finder();
        }
        if YuragiKeys::pressed(ui, YuragiAction::Menu) {
            ContextMenuView::open(state);
        }
        if YuragiKeys::pressed(ui, YuragiAction::Record) {
            state.asks_to_record = true;
        }
        if YuragiKeys::pressed(ui, YuragiAction::FromText) {
            state.open_text(None);
        }
        if YuragiKeys::pressed(ui, YuragiAction::Formula) {
            state.open_math();
        }
        if YuragiKeys::pressed(ui, YuragiAction::MindMap) {
            start_map(ui, texts, state);
        }
        if YuragiKeys::pressed(ui, YuragiAction::Arrange) && state.can_arrange() {
            state.arrange();
        }
        if YuragiKeys::pressed(ui, YuragiAction::AsText) {
            let code = Mermaid::write(state.diagram());
            library.tell_copied(code.is_some());
            if let Some(code) = code {
                ui.ctx().copy_text(code);
            }
        }
        if YuragiKeys::pressed(ui, YuragiAction::Table) {
            // One card at a time: they go in the same place.
            state.live.is_open = !state.live.is_open;
            state.reviewer = None;
        }
        if YuragiKeys::pressed(ui, YuragiAction::Review) {
            state.toggle_review();
            state.live.is_open = false;
        }
        if YuragiKeys::pressed(ui, YuragiAction::Seek) {
            state.start_seeking();
        }
        if YuragiKeys::pressed(ui, YuragiAction::Blocks) {
            state.toggle_blocks();
        }
        Shortcuts::answer(ui, texts, state);
    }
}
