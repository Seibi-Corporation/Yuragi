use egui::{Frame, ScrollArea, Ui};

use super::super::super::super::data::models::ShapeKind;
use super::super::super::state::{DeskState, EditorState, LibraryState};
use super::super::motion::film_fields::FilmFields;
use super::super::names::editor_names::figure_name;
use super::super::names::help;
use super::super::panels::editor_command::EditorCommand;
use super::super::panels::editor_toolbar::command_button;
use super::align_fields::AlignFields;
use super::chip_fields::ChipFields;
use super::connector_fields::ConnectorFields;
use super::cube_fields::CubeFields;
use super::figure_fields::FigureFields;
use super::idea_fields::IdeaFields;
use super::inspector_parts::InspectorParts;
use super::place_fields::PlaceFields;
use super::plan_fields::PlanFields;
use super::state_fields::StateFields;
use super::story_fields::StoryFields;
use super::tech_fields::TechFields;
use super::widget_fields::WidgetFields;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiIconButton, YuragiText};
use crate::core::widgets::{YuragiScroll, YuragiScrollEdge};

/// What can be changed in the selection.
pub struct Inspector;

impl Inspector {
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
        desk: &mut DeskState,
    ) {
        // Room for the focus ring, which the edge of the scroll would cut.
        let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
        let content = |ui: &mut Ui| {
            let single = state.single_shape().cloned();
            let count = state.selection().ids().len();
            let title = match &single {
                Some(shape) => figure_name(shape, texts).to_owned(),
                None if count == 1 => texts.editor_connector.to_owned(),
                None => texts.editor_selected(&count.to_string()),
            };
            YuragiText::new(&title, YuragiTypography::TITLE_3).show(ui);
            ui.add_space(YuragiSpacing::GAP_8);
            if state.selected_shapes().next().is_some() && lock(ui, texts, state) {
                return;
            }
            // What is changed is of a state, so it is said before anything else.
            let has_states = state.diagram().states(&state.selected_widget()).len() > 1;
            if has_states {
                StateFields::show(ui, texts, state);
                ui.add_space(YuragiSpacing::GAP_16);
            }
            FilmFields::show(ui, texts, state, library);
            if let Some(one) = state.single_connector().cloned() {
                ConnectorFields::show(ui, texts, state, &one);
                AlignFields::look(ui, texts, state);
            }
            if state.selected_shapes().next().is_none() {
                return;
            }
            if let Some(shape) = &single {
                if shape.is_idea {
                    IdeaFields::show(ui, texts, state, shape.id);
                }
                if shape.kind.is_lane() {
                    IdeaFields::lane(ui, texts, state, shape.id);
                }
                PlaceFields::level(ui, texts, state, shape);
                FigureFields::points(ui, texts, state, shape);
                ChipFields::show(ui, texts, state, shape);
                CubeFields::show(ui, texts, state, shape);
                StoryFields::show(ui, texts, state, shape);
                PlanFields::show(ui, texts, state, shape);
                TechFields::show(ui, texts, state, library, shape);
            }
            WidgetFields::asked(ui, texts, state);
            let single = single.as_ref();
            InspectorParts { texts, state, library, desk, single }.show(ui);
            if let Some(shape) = single {
                ui.add_space(YuragiSpacing::GAP_8);
                let muted = YuragiColors::of(ui.ctx()).muted;
                let code = (shape.kind == ShapeKind::Code).then_some(texts.code_hint);
                let sections = shape.kind.has_sections().then_some(texts.uml_sections_hint);
                let sections = sections.or(code);
                let hints = [texts.editor_write_hint, texts.editor_connect_hint];
                for hint in sections.into_iter().chain(hints) {
                    YuragiText::new(hint, YuragiTypography::CAPTION).color(muted).show(ui);
                }
            }
            ui.add_space(YuragiSpacing::GAP_8);
        };
        let scroll = ScrollArea::vertical().auto_shrink(false);
        YuragiScroll::show_to(YuragiScrollEdge::Bottom, scroll, ui.available_height(), ui, |ui| {
            inset.show(ui, content)
        });
    }
}

/// Locks the selection or lets it go. Says if there is nothing else to change.
fn lock(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) -> bool {
    let is_locked = state.has_locked();
    if is_locked {
        let button = YuragiButton::new(texts.layers_let_go_it, YuragiButtonVariant::Secondary);
        if button.icon(YuragiIcons::LOCK).show(ui).clicked() {
            state.turn_lock();
        }
    } else {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_4;
            let label = texts.layers_lock_it;
            let tip = help::tip(ui, texts, label, YuragiAction::Lock);
            let lock = YuragiIconButton::new(YuragiIcons::LOCK_OPEN, label).tip(&tip);
            if lock.show(ui).clicked() {
                state.turn_lock();
            }
            for command in EditorCommand::ORDER {
                command_button(ui, texts, state, command);
            }
        });
    }
    let is_all = state.selected_shapes().all(|shape| shape.is_locked);
    if is_all {
        let muted = YuragiColors::of(ui.ctx()).muted;
        let hint = YuragiText::new(texts.layers_locked_hint, YuragiTypography::CAPTION);
        hint.color(muted).show(ui);
    }
    ui.add_space(YuragiSpacing::GAP_8);
    is_all
}
