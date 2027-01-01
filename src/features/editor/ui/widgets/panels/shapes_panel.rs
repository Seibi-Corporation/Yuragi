use egui::{PointerButton, Response, ScrollArea, Ui};

use super::super::super::super::data::models::{Chip, ChipKind, Cube, CubeKind, ShapeKind};
use super::super::super::state::{CubeBrush, EditorState, LibraryState, NewObject, PanelGroup};
use super::super::drawing::idea_keys;
use super::super::names::chip_names::chip_name;
use super::super::names::cube_names::cube_name;
use super::super::names::editor_names::kind_name;
use super::circuits_panel;
use super::panel_tile::PanelTile;
use super::stories_panel;
use super::techs_panel;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTheme, YuragiTypography,
};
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
            ui.add_space(YuragiSpacing::GAP_8);
            let opens = PanelTile::grid(ui, |ui| {
                if PanelTile::icon(ui, YuragiIcons::SEARCH, texts.finder_title).clicked() {
                    state.open_finder();
                }
                let library = PanelTile::icon(ui, YuragiIcons::LIBRARY, texts.library_title);
                if PanelTile::icon(ui, YuragiIcons::FROM_TEXT, texts.reading_title).clicked() {
                    state.open_text(None);
                }
                library.clicked()
            });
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
                YuragiChoice { value: PanelGroup::Computer, label: texts.circuits_panel },
                YuragiChoice { value: PanelGroup::Stories, label: texts.stories_panel },
                YuragiChoice { value: PanelGroup::Techs, label: texts.techs_panel },
                YuragiChoice { value: PanelGroup::Cubes, label: texts.cubes_panel },
            ];
            let select = YuragiSelect::new(texts.chips_panel, &groups);
            ui.scope(|ui| {
                ui.set_max_width(YuragiSizes::MENU.min(ui.available_width()));
                if let Some(group) = select.show(ui, state.panel) {
                    state.panel = group;
                }
            });
            ui.add_space(YuragiSpacing::GAP_8);
            if state.panel == PanelGroup::Uml {
                uml(ui, texts, state);
                return opens;
            }
            if state.panel == PanelGroup::Cubes {
                cubes(ui, texts, state, library);
                return opens;
            }
            if state.panel == PanelGroup::Techs {
                techs_panel::show(ui, texts, state, library);
                return opens;
            }
            if state.panel == PanelGroup::Computer {
                circuits_panel::show(ui, texts, state);
                return opens;
            }
            if state.panel == PanelGroup::Stories {
                stories_panel::show(ui, texts, state);
                return opens;
            }
            if state.panel != PanelGroup::Shapes {
                chips(ui, texts, state);
                return opens;
            }
            shapes(ui, texts, state, texts.editor_shapes, &ShapeKind::FIGURES);
            PanelTile::grid(ui, |ui| {
                if PanelTile::icon(ui, YuragiIcons::PEN, texts.editor_drawing).clicked() {
                    state.start_pen();
                }
                if PanelTile::icon(ui, YuragiIcons::FORMULA, texts.math_title).clicked() {
                    state.select([]);
                    state.open_math();
                }
                if PanelTile::icon(ui, YuragiIcons::MAP, texts.ideas_title).clicked() {
                    idea_keys::start(ui, texts, state);
                }
                if PanelTile::icon(ui, YuragiIcons::SVG, texts.svg_new).clicked() {
                    state.select([]);
                    state.open_svg(YuragiTheme::current(ui.ctx()), texts.svg_example);
                }
                if PanelTile::icon(ui, YuragiIcons::PICTURE, texts.editor_picture).clicked() {
                    state.arrivals.want();
                }
            });
            ui.add_space(YuragiSpacing::GAP_12);
            shapes(ui, texts, state, texts.editor_parts, &ShapeKind::PARTS);
            ui.add_space(YuragiSpacing::GAP_4);
            opens
        };
        if ui.available_height() < 2.0 * YuragiSizes::SHAPE_TILE {
            // Only one drawing fits: the fade of the edges would cover it.
            ui.spacing_mut().scroll.fade.strength = 0.0;
        }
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
    PanelTile::grid(ui, |ui| {
        for kind in kinds.iter().copied() {
            let response = PanelTile::shape(ui, kind, kind_name(kind, texts));
            answer(ui, &response, state, || NewObject::Shape(kind));
        }
    });
}

/// The figures of UML, with their names and words to start from.
pub fn uml_figures(texts: &YuragiTexts) -> [(ShapeKind, &'static str, &'static str); 14] {
    [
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
        (ShapeKind::Lane, texts.lanes_one, texts.lanes_one),
        (ShapeKind::LaneDown, texts.lanes_down, texts.lanes_down),
    ]
}

fn uml(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    YuragiText::new(texts.uml_panel, YuragiTypography::LABEL).show(ui);
    PanelTile::grid(ui, |ui| {
        for (kind, name, words) in uml_figures(texts) {
            let response = PanelTile::shape(ui, kind, name);
            answer(ui, &response, state, || NewObject::Filled(kind, words));
        }
    });
    ui.add_space(YuragiSpacing::GAP_4);
}

/// The blocks with energy. A click takes the brush, and the keyboard puts one
/// beside the others.
fn cubes(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &mut LibraryState) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.cubes_brush, YuragiTypography::CAPTION).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_8);
    if PanelTile::icon(ui, YuragiIcons::ERASER, texts.cubes_erase).clicked() {
        state.take_brush(CubeBrush::Erase);
    }
    let groups: [(&str, &[CubeKind]); 4] = [
        (texts.cubes_sources, &CubeKind::SOURCES),
        (texts.cubes_lines, &CubeKind::LINES),
        (texts.cubes_machines, &CubeKind::MACHINES),
        (texts.cubes_plain, &CubeKind::PLAIN),
    ];
    for (title, kinds) in groups {
        YuragiText::new(title, YuragiTypography::LABEL).show(ui);
        PanelTile::grid(ui, |ui| {
            for kind in kinds {
                let taken = match state.cube_brush() {
                    Some(CubeBrush::Put(cube)) if cube.kind == *kind => Some(cube),
                    _ => None,
                };
                let cube = taken.unwrap_or_else(|| Cube::new(*kind));
                let response = PanelTile::cube(ui, cube, cube_name(*kind, texts), taken.is_some());
                if response.clicked_by(PointerButton::Primary) {
                    state.take_brush(CubeBrush::Put(cube));
                } else {
                    answer(ui, &response, state, || NewObject::Cube(cube));
                }
            }
        });
        ui.add_space(YuragiSpacing::GAP_12);
    }
    YuragiText::new(texts.cubes_textures, YuragiTypography::LABEL).show(ui);
    if PanelTile::icon(ui, YuragiIcons::PICTURE, texts.cubes_textures_choose).clicked() {
        library.textures.want();
    }
    if library.textures.pack().is_some()
        && PanelTile::icon(ui, YuragiIcons::UNDO, texts.cubes_textures_back).clicked()
    {
        library.textures.forget();
    }
    YuragiText::new(texts.cubes_textures_hint, YuragiTypography::CAPTION).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_4);
}

fn chips(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let groups: &[(&str, &[ChipKind])] = match state.panel {
        PanelGroup::Shapes
        | PanelGroup::Uml
        | PanelGroup::Cubes
        | PanelGroup::Computer
        | PanelGroup::Stories
        | PanelGroup::Techs => &[],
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
        PanelTile::grid(ui, |ui| {
            for kind in *kinds {
                let chip = Chip::new(*kind);
                let response = PanelTile::chip(ui, chip, chip_name(*kind, texts));
                answer(ui, &response, state, || NewObject::Chip(chip));
            }
        });
        ui.add_space(YuragiSpacing::GAP_12);
    }
}

fn widgets(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &mut LibraryState) {
    YuragiText::new(texts.editor_my_widgets, YuragiTypography::LABEL).show(ui);
    let mut removed = None;
    PanelTile::grid(ui, |ui| {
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
    });
    if let Some(index) = removed {
        library.remove(index);
    }
}

/// A click adds it in the middle of the view, and a drag where it falls.
pub fn answer(
    ui: &Ui,
    response: &Response,
    state: &mut EditorState,
    object: impl Fn() -> NewObject,
) {
    if response.clicked() {
        state.add_in_view(&object());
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
