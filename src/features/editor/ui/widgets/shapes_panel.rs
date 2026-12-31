use egui::{Response, ScrollArea, Ui};

use super::super::super::data::models::{Chip, ChipKind, ShapeKind};
use super::super::state::{EditorState, LibraryState, NewObject, PanelGroup};
use super::chip_names::chip_name;
use super::editor_names::kind_name;
use super::panel_tile::PanelTile;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiChoice, YuragiSelect, YuragiText};

/// What can be added, with a click or dragged to a place: the widgets of the
/// person first, and then the shapes.
pub struct ShapesPanel;

impl ShapesPanel {
    /// Says if the person wants to see the library.
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
    ) -> bool {
        let content = |ui: &mut Ui| {
            // Room for the focus ring, which the edge would cut.
            ui.add_space(YuragiSpacing::GAP_4);
            let opens = PanelTile::icon(ui, YuragiIcons::LIBRARY, texts.library_title).clicked();
            if PanelTile::icon(ui, YuragiIcons::FROM_TEXT, texts.reading_title).clicked() {
                state.open_text(None);
            }
            ui.add_space(YuragiSpacing::GAP_12);
            if !library.widgets().is_empty() {
                widgets(ui, texts, state, library);
                ui.add_space(YuragiSpacing::GAP_12);
            }
            let groups = [
                YuragiChoice { value: PanelGroup::Shapes, label: texts.chips_panel_shapes },
                YuragiChoice { value: PanelGroup::Uml, label: texts.uml_panel },
                YuragiChoice { value: PanelGroup::Logic, label: texts.chips_panel_logic },
                YuragiChoice { value: PanelGroup::Sums, label: texts.chips_panel_sums },
                YuragiChoice { value: PanelGroup::Memory, label: texts.chips_panel_memory },
                YuragiChoice { value: PanelGroup::Devices, label: texts.chips_panel_devices },
            ];
            let select = YuragiSelect::new(texts.chips_panel, &groups);
            if let Some(group) = select.show(ui, state.panel) {
                state.panel = group;
            }
            ui.add_space(YuragiSpacing::GAP_8);
            if state.panel == PanelGroup::Uml {
                uml(ui, texts, state);
                return opens;
            }
            if state.panel != PanelGroup::Shapes {
                chips(ui, texts, state);
                return opens;
            }
            shapes(ui, texts, state, texts.editor_shapes, &ShapeKind::FIGURES);
            if PanelTile::icon(ui, YuragiIcons::PEN, texts.editor_drawing).clicked() {
                state.start_pen();
            }
            if PanelTile::icon(ui, YuragiIcons::PICTURE, texts.editor_picture).clicked() {
                state.arrivals.want();
            }
            ui.add_space(YuragiSpacing::GAP_12);
            shapes(ui, texts, state, texts.editor_parts, &ShapeKind::PARTS);
            ui.add_space(YuragiSpacing::GAP_4);
            opens
        };
        ScrollArea::vertical().auto_shrink(false).show(ui, content).inner
    }
}

fn shapes(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    title: &str,
    kinds: &[ShapeKind],
) {
    YuragiText::new(title, YuragiTypography::LABEL).show(ui);
    for kind in kinds.iter().copied() {
        let response = PanelTile::shape(ui, kind, kind_name(kind, texts));
        answer(ui, &response, state, || NewObject::Shape(kind));
    }
}

/// The figures of UML, with words to start from.
fn uml(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    YuragiText::new(texts.uml_panel, YuragiTypography::LABEL).show(ui);
    let figures = [
        (ShapeKind::Class, texts.uml_class, texts.uml_class_words),
        (ShapeKind::Class, texts.uml_interface, texts.uml_interface_words),
        (ShapeKind::Table, texts.uml_table, texts.uml_table_words),
        (ShapeKind::Package, texts.uml_package, texts.uml_package),
        (ShapeKind::Note, texts.uml_note, texts.uml_note),
        (ShapeKind::Actor, texts.uml_actor, texts.uml_actor),
        (ShapeKind::Ellipse, texts.uml_use_case, texts.uml_use_case),
        (ShapeKind::Lifeline, texts.uml_lifeline, ""),
        (ShapeKind::Start, texts.uml_start, ""),
        (ShapeKind::Rounded, texts.uml_state, texts.uml_state),
        (ShapeKind::Finish, texts.uml_finish, ""),
        (ShapeKind::Hexagon, texts.uml_hexagon, ""),
    ];
    for (kind, name, words) in figures {
        let response = PanelTile::shape(ui, kind, name);
        answer(ui, &response, state, || NewObject::Filled(kind, words));
    }
    ui.add_space(YuragiSpacing::GAP_4);
}

fn chips(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let groups: &[(&str, &[ChipKind])] = match state.panel {
        PanelGroup::Shapes | PanelGroup::Uml => &[],
        PanelGroup::Logic => &[
            (texts.chips_gates, &ChipKind::GATES),
            (texts.chips_sources, &ChipKind::SOURCES),
            (texts.chips_lines, &ChipKind::LINES),
        ],
        PanelGroup::Sums => &[
            (texts.chips_choosers, &ChipKind::CHOOSERS),
            (texts.chips_arithmetic, &ChipKind::ARITHMETIC),
        ],
        PanelGroup::Memory => {
            &[(texts.chips_flips, &ChipKind::FLIPS), (texts.chips_words, &ChipKind::MEMORY)]
        }
        PanelGroup::Devices => &[
            (texts.chips_screens, &ChipKind::DEVICES),
            (texts.chips_computer, &ChipKind::COMPUTER),
            (texts.chips_electric, &ChipKind::ELECTRIC),
        ],
    };
    for (title, kinds) in groups {
        YuragiText::new(title, YuragiTypography::LABEL).show(ui);
        for kind in *kinds {
            let chip = Chip::new(*kind);
            let response = PanelTile::chip(ui, chip, chip_name(*kind, texts));
            answer(ui, &response, state, || NewObject::Chip(chip));
        }
        ui.add_space(YuragiSpacing::GAP_12);
    }
}

fn widgets(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &mut LibraryState) {
    YuragiText::new(texts.editor_my_widgets, YuragiTypography::LABEL).show(ui);
    let mut removed = None;
    for (index, widget) in library.widgets().iter().enumerate() {
        let remove = texts.editor_widget_remove(&widget.name);
        // The number, because two widgets can have the same name.
        let tile = |ui: &mut Ui| PanelTile::widget(ui, widget, &remove);
        let (response, is_removed) = ui.push_id(index, tile).inner;
        answer(ui, &response, state, || NewObject::Widget(widget.content.clone()));
        if is_removed {
            removed = Some(index);
        }
    }
    if let Some(index) = removed {
        library.remove(index);
    }
}

/// A click adds it in the middle of the view, and a drag where it falls.
fn answer(ui: &Ui, response: &Response, state: &mut EditorState, object: impl Fn() -> NewObject) {
    if response.clicked() {
        state.add_new(&object(), state.camera.center());
    }
    if response.drag_started() {
        state.start_new(object());
    }
    if response.drag_stopped() {
        let place = ui.ctx().pointer_latest_pos();
        match place.filter(|place| state.camera.view().contains(*place)) {
            Some(place) => state.finish_gesture(state.camera.to_diagram(place), None),
            None => state.cancel_gesture(),
        }
    }
}
