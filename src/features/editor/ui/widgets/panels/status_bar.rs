use egui::{Align, Layout, Ui};

use super::super::super::state::{Camera, DeskState, DocumentState, EditorState};
use super::super::names::help::{ToolButton, tip};
use super::super::windows::video_strip::VideoStrip;
use super::desk_menu::DeskMenu;
use super::editor_command::EditorCommand;
use super::editor_toolbar::command_button;
use super::pages_menu::PagesMenu;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiText, YuragiTooltip};

/// The name of the diagram, whether it is saved, and the zoom.
pub struct StatusBar;

impl StatusBar {
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        desk: &mut DeskState,
        document: &DocumentState,
    ) {
        let is_saved = document.is_saved(state);
        let saved = if is_saved { texts.editor_saved } else { texts.editor_unsaved };
        let name = document.name().unwrap_or_else(|| texts.editor_untitled.to_owned());
        bar(ui, texts, state, desk, Some(saved), &name);
    }

    /// The same for something that is not a file.
    pub fn show_title(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        desk: &mut DeskState,
        title: &str,
    ) {
        bar(ui, texts, state, desk, None, title);
    }
}

fn bar(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    desk: &mut DeskState,
    note: Option<&str>,
    name: &str,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_4;
        ui.add_space(YuragiSpacing::GAP_8);
        let muted = YuragiColors::of(ui.ctx()).muted;
        // From the right first, so a long name is cut before it pushes.
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            command_button(ui, texts, state, EditorCommand::Fit);
            // Apart, or its fill would touch the ring of the one beside it.
            ui.add_space(YuragiSpacing::GAP_4);
            let map = ToolButton::new(YuragiIcons::MINI_MAP, texts.editor_map, YuragiAction::Map);
            if map.selected(state.shows_map).show(ui, texts).clicked() {
                state.shows_map = !state.shows_map;
            }
            ui.add_space(YuragiSpacing::GAP_4);
            command_button(ui, texts, state, EditorCommand::ZoomIn);
            zoom(ui, texts, state);
            command_button(ui, texts, state, EditorCommand::ZoomOut);
            let label = texts.motion_title;
            let button = ToolButton::new(YuragiIcons::ANIMATION, label, YuragiAction::Animations);
            if button.show(ui, texts).clicked() {
                state.edit_animation(None, texts);
            }
            ui.add_space(YuragiSpacing::GAP_4);
            let label = texts.motion_film;
            let film = ToolButton::new(YuragiIcons::FILM, label, YuragiAction::Film);
            if film.selected(state.reel.is_open).show(ui, texts).clicked() {
                state.toggle_film();
            }
            ui.add_space(YuragiSpacing::GAP_4);
            DeskMenu::show(ui, texts, state, desk);
            // A widget has only one.
            if note.is_some() {
                PagesMenu::show(ui, texts, state);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_12;
                if state.video.work.is_some() {
                    VideoStrip::show(ui, texts, &mut state.video);
                    return;
                }
                if let Some(note) = note {
                    YuragiText::new(note, YuragiTypography::CAPTION).color(muted).show(ui);
                }
                YuragiText::new(name, YuragiTypography::LABEL).truncated().show(ui);
            });
        });
    });
}

fn zoom(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let percent = (state.camera.zoom() * f32::from(PERCENT)).round().to_string();
    let label = texts.editor_percent(&percent);
    let button = YuragiButton::new(&label, YuragiButtonVariant::Text).compact();
    let tip = tip(ui, texts, texts.editor_zoom_reset, YuragiAction::ZoomReset);
    if YuragiTooltip::show(button.show(ui), &tip).clicked() {
        state.camera.glide(Camera::reset_zoom);
    }
}

const PERCENT: u8 = 100;
