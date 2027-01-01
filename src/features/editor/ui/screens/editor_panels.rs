use egui::{CentralPanel, Context, Frame, Panel, Stroke, Ui};

use super::super::state::{EditorState, Habits, LibraryState};
use super::super::widgets::{
    AnimationEditor, BackgroundPanel, BlocksPanel, Canvas, CompilerWindow, CurveEditor, DropHint,
    FilmPanel, FromTextWindow, Inspector, PartsPanel, PlayBar, PlayCanvas, ShapesPanel, Shortcuts,
    SoundFields, SvgWindow, TimesPanel, TruthWindow, VideoWindow,
};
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

    /// Everything between the bars. Says if the person wants the library.
    pub fn show(
        &self,
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
        side: Side,
    ) -> bool {
        if state.studio().is_some() {
            return StudioPanels::show(self, ui, texts, state, library);
        }
        if state.reel.is_open {
            let window = ui.ctx().content_rect().height();
            Panel::bottom("editor_film")
                .exact_size(FilmPanel::height(state, window))
                .resizable(false)
                .show_separator_line(false)
                .frame(self.frame)
                .show(ui, |ui| FilmPanel::show(ui, texts, state, library));
        }
        let wants_library = Panel::left("editor_shapes")
            .exact_size(YuragiSizes::SHAPES_PANEL)
            .resizable(false)
            .show_separator_line(false)
            .frame(self.frame)
            .show(ui, |ui| ShapesPanel::show(ui, texts, state, library))
            .inner;
        self.side(ui, texts, state, library, side);
        let background = YuragiColors::of(ui.ctx()).background;
        CentralPanel::default()
            .frame(Frame::new().fill(background))
            .show(ui, |ui| Canvas::show(ui, texts, state));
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
        let place = state.camera.view();
        let seconds =
            (!state.diagram().shapes().is_empty()).then(|| state.diagram().film().seconds);
        VideoWindow::show(ui.ctx(), texts, &mut state.video, seconds, place);
        CurveEditor::show(ui.ctx(), texts, state, library);
        AnimationEditor::show(ui.ctx(), texts, state, library);
    }

    pub const fn frame(&self) -> Frame {
        self.frame
    }

    /// Only when it has something to say: the canvas keeps its corner, so
    /// nothing on it moves when the panel comes and goes.
    fn side(
        &self,
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
        side: Side,
    ) {
        if state.blocks().is_open {
            let most = ui.ctx().content_rect().width() * YuragiSizes::BLOCKS_MOST;
            Panel::right("editor_blocks")
                .exact_size(YuragiSizes::BLOCKS.min(most))
                .resizable(false)
                .show_separator_line(false)
                .frame(self.frame)
                .show(ui, |ui| BlocksPanel::show(ui, texts, state, library));
            return;
        }
        let shows_selection = !state.selection().is_empty();
        let shows_sound = state.shows_sound();
        if !shows_selection && !shows_sound && side == Side::Nothing {
            return;
        }
        Panel::right("editor_inspector")
            .exact_size(YuragiSizes::INSPECTOR)
            .resizable(false)
            .show_separator_line(false)
            .frame(self.frame.inner_margin(YuragiSpacing::GAP_12))
            .show(ui, |ui| match side {
                _ if shows_selection => Inspector::show(ui, texts, state, library),
                _ if shows_sound => SoundFields::show(ui, texts, state),
                Side::Parts => PartsPanel::show(ui, texts, state),
                Side::Background | Side::Nothing => BackgroundPanel::show(ui, texts, state),
            });
    }

    /// The keys of the canvas and of its panels.
    pub fn keys(ui: &Ui, texts: &YuragiTexts, state: &mut EditorState) {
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
        if YuragiKeys::pressed(ui, YuragiAction::FromText) {
            state.open_text(None);
        }
        if YuragiKeys::pressed(ui, YuragiAction::Arrange) && state.can_arrange() {
            state.arrange();
        }
        if YuragiKeys::pressed(ui, YuragiAction::Blocks) {
            state.toggle_blocks();
        }
        Shortcuts::answer(ui, texts, state);
    }
}
