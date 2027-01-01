use egui::{Align2, CentralPanel, Frame, Panel, Rect, Ui, UiBuilder, vec2};

use super::super::state::{DeskState, EditorState, LibraryState, StudioTab};
use super::super::widgets::{
    BeatFields, Canvas, FilmPanel, Inspector, PartsPanel, RigPanel, ShapesPanel, SoundFields,
    StageControls,
};
use super::editor_panels::EditorPanels;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing};
use crate::core::widgets::{YuragiChoice, YuragiChoiceGroup, YuragiIconButton};

/// The editors on the left, in tabs. On the right the canvas, as wide as a
/// screen, with its controls and what is selected below.
pub struct StudioPanels;

impl StudioPanels {
    /// Says if the person wants the library.
    pub fn show(
        panels: &EditorPanels,
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
        desk: &mut DeskState,
    ) -> bool {
        let wide = ui.available_width() * (1.0 - YuragiSizes::STUDIO_CANVAS);
        let wants_library = Panel::left("studio_editors")
            .exact_size(wide)
            .resizable(false)
            .show_separator_line(false)
            .frame(panels.frame())
            .show(ui, |ui| editors(ui, texts, state, library))
            .inner;
        let surface = YuragiColors::of(ui.ctx()).surface;
        CentralPanel::default()
            .frame(Frame::new().fill(surface))
            .show(ui, |ui| stage(panels, ui, texts, state, library, desk));
        wants_library
    }
}

fn editors(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    library: &mut LibraryState,
) -> bool {
    let Some(tab) = state.studio().map(|studio| studio.tab) else { return false };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        let tabs = StudioTab::ALL.map(|value| YuragiChoice {
            value,
            label: match value {
                StudioTab::Rig => texts.studio_rig,
                StudioTab::Model => texts.studio_model,
                StudioTab::Assets => texts.studio_assets,
            },
        });
        let close = YuragiIconButton::new(YuragiIcons::CLOSE, texts.studio_close);
        if close.show(ui).clicked() {
            state.toggle_studio();
        }
        let group = YuragiChoiceGroup::new(texts.studio_tabs, &tabs).without_title();
        if let Some(tab) = group.show(ui, tab) {
            state.open_tab(tab);
        }
    });
    ui.add_space(YuragiSpacing::GAP_8);
    match tab {
        StudioTab::Rig => RigPanel::show(ui, texts, state, library),
        StudioTab::Assets => FilmPanel::show(ui, texts, state, library),
        StudioTab::Model => return model(ui, texts, state, library),
    }
    false
}

/// What can be drawn, and beside it what is drawn.
fn model(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    library: &mut LibraryState,
) -> bool {
    let room = ui.available_rect_before_wrap();
    let tools = room.with_max_x(room.left() + YuragiSizes::SHAPES_PANEL);
    let drawn = room.with_min_x(tools.right() + YuragiSpacing::GAP_8);
    let mut inner = ui.new_child(UiBuilder::new().id_salt("tools").max_rect(tools));
    let opens = ShapesPanel::show(&mut inner, texts, state, library);
    let mut inner = ui.new_child(UiBuilder::new().id_salt("drawn").max_rect(drawn));
    PartsPanel::show(&mut inner, texts, state);
    opens
}

fn stage(
    panels: &EditorPanels,
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    library: &mut LibraryState,
    desk: &mut DeskState,
) {
    let room = ui.available_rect_before_wrap();
    // In a short window, what is below still has room for a field.
    let most =
        (room.height() * YuragiSizes::STUDIO_MOST).min(room.height() - YuragiSizes::STUDIO_BELOW);
    let high = (room.width() / YuragiSizes::STUDIO_WIDE).min(most);
    // There it is as wide as it can, and not as a screen: every bit counts.
    let is_short = high < room.width() / YuragiSizes::STUDIO_WIDE * YuragiSizes::STUDIO_CANVAS;
    let wide = if is_short { room.width() } else { high * YuragiSizes::STUDIO_WIDE };
    let size = vec2(wide, high);
    let top = Rect::from_min_size(room.min, vec2(room.width(), high));
    let view = Align2::CENTER_TOP.align_size_within_rect(size, top);
    let mut canvas = ui.new_child(UiBuilder::new().id_salt("studio_canvas").max_rect(view));
    Canvas::show(&mut canvas, texts, state);
    let below = Rect::from_min_max(egui::pos2(room.left(), view.bottom()), room.max);
    let below = below.shrink(YuragiSpacing::GAP_8);
    let mut below = ui.new_child(UiBuilder::new().id_salt("studio_below").max_rect(below));
    StageControls::show(&mut below, texts, state);
    below.add_space(YuragiSpacing::GAP_8);
    panels.floating(&below, texts, state, library);
    if !state.selection().is_empty() {
        Inspector::show(&mut below, texts, state, library, desk);
    } else if state.shows_beat() {
        BeatFields::show(&mut below, texts, state);
    } else if state.shows_sound() {
        SoundFields::show(&mut below, texts, state);
    }
}
