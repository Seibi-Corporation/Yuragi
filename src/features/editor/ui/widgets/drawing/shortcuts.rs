use egui::{Context, Event, Key, Modifiers, Ui, Vec2};

use super::super::super::super::data::models::{Diagram, Side};
use super::super::super::super::data::services::{
    Drawio, FilmText, MotionText, PictureSource, SvgReader, TextKind,
};
use super::super::super::state::{Camera, EditorState, Held, NewObject, StudioTab};
use super::super::names::editor_names::short_name;
use super::super::panels::editor_command::EditorCommand;
use super::canvas::object_id;
use super::canvas_text::field_id;
use super::idea_keys;
use crate::core::constants::YuragiShortcuts;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::YuragiCanvas;

/// The keys of the canvas. They rest while a person writes in a field.
pub struct Shortcuts;

impl Shortcuts {
    pub fn answer(ui: &Ui, texts: &YuragiTexts, state: &mut EditorState) {
        if ui.ctx().text_edit_focused() || state.draft().is_some() {
            return;
        }
        held(ui, state);
        let zoom = [EditorCommand::ZoomIn, EditorCommand::ZoomOut, EditorCommand::Fit];
        let commands = EditorCommand::EDIT.into_iter().chain(zoom);
        // The one that waits is apart, in `held`.
        for command in commands.filter(|command| *command != EditorCommand::Duplicate) {
            if YuragiKeys::pressed(ui, command.action()) {
                command.run(state);
            }
        }
        for (action, by) in [(YuragiAction::NextPage, 1), (YuragiAction::PageBefore, -1)] {
            if YuragiKeys::pressed(ui, action) {
                state.turn_page(by);
            }
        }
        if YuragiKeys::pressed(ui, YuragiAction::Layers) {
            state.shows_layers = !state.shows_layers;
        }
        if YuragiKeys::pressed(ui, YuragiAction::Map) {
            state.shows_map = !state.shows_map;
        }
        if YuragiKeys::pressed(ui, YuragiAction::CopyLook) {
            state.copy_look();
        }
        if YuragiKeys::pressed(ui, YuragiAction::PasteLook) {
            state.paste_look();
        }
        if YuragiKeys::pressed(ui, YuragiAction::Lock) {
            state.turn_lock();
        }
        if YuragiKeys::pressed(ui, YuragiAction::ZoomReset) {
            state.camera.glide(Camera::reset_zoom);
        }
        if ui.input_mut(|input| input.consume_shortcut(&YuragiShortcuts::CANCEL)) {
            if state.cube_brush().is_some() {
                state.leave_brush();
            } else if state.gesture().is_some() {
                state.cancel_gesture();
            } else if state.points().is_some() {
                state.stop_points();
            } else {
                state.select([]);
            }
        }
        if YuragiKeys::pressed(ui, YuragiAction::Points) {
            match (state.points(), state.single_shape().map(|shape| shape.id)) {
                (Some(_), _) => state.stop_points(),
                (None, Some(id)) => state.edit_points(id),
                (None, None) => state.start_pen(),
            }
        }
        if YuragiKeys::pressed(ui, YuragiAction::Ungroup) {
            state.ungroup_selection();
        }
        if YuragiKeys::pressed(ui, YuragiAction::Group) {
            state.group_selection();
        }
        clipboard(ui, texts, state);
        // Arrows and letters are for the canvas only when it is in use, not
        // while the keyboard is on a button or a field.
        let focused = ui.memory(egui::Memory::focused);
        let on_canvas = focused.is_none_or(|focused| {
            state.diagram().shapes().iter().any(|shape| object_id(shape.id) == focused)
        });
        if on_canvas {
            if !idea_keys::arrows(ui, state) {
                arrows(ui, state);
            }
            if !turn(ui, state) {
                write(ui, state);
            }
        }
    }
}

/// The blocks with energy turn with a letter.
fn turn(ui: &Ui, state: &mut EditorState) -> bool {
    let is_pressed = ui.input(|input| input.key_pressed(Key::R) && input.modifiers.is_none());
    is_pressed && state.turn_cubes()
}

/// The keys that wait: with a drag or a click they do something else.
fn held(ui: &Ui, state: &mut EditorState) {
    for (action, held) in
        [(YuragiAction::SelectAll, Held::SelectAll), (YuragiAction::Duplicate, Held::Duplicate)]
    {
        // From a menu there is no key to hold: it is done at once.
        if YuragiKeys::was_asked(ui.ctx(), action) {
            state.hold(held);
            state.let_go();
            continue;
        }
        let keys = YuragiKeys::now(ui.ctx(), action);
        // A key that is held repeats itself, and that is not another press.
        let is_new = ui.input(|input| {
            input.events.iter().any(|event| {
                matches!(event, Event::Key { key, pressed: true, repeat: false, .. }
                    if *key == keys.logical_key)
            })
        });
        if YuragiKeys::pressed(ui, action) && is_new {
            state.hold(held);
        }
        let is_down = ui.input(|input| input.key_down(keys.logical_key));
        if state.held() == Some(held) && !is_down {
            state.let_go();
        }
    }
}

/// Keeps what is selected, and tells the computer.
pub fn take_copy(ctx: &Context, state: &mut EditorState, is_cut: bool) {
    // The computer only tells of a paste when it has some text.
    let texts: Vec<_> = state.selected_shapes().map(|shape| shape.text.as_str()).collect();
    state.copied_text = texts.join("\n") + "\n";
    ctx.copy_text(state.copied_text.clone());
    if is_cut { state.cut_selection() } else { state.copy_selection() }
}

fn clipboard(ui: &Ui, texts: &YuragiTexts, state: &mut EditorState) {
    for event in ui.input(|input| input.events.clone()) {
        match event {
            Event::Copy | Event::Cut if !state.selection().is_empty() => {
                take_copy(ui.ctx(), state, event == Event::Cut);
            }
            Event::Paste(text) if SvgReader::is_svg(&text) => {
                state.arrivals.bring(ui.ctx(), PictureSource::Svg(text), None);
            }
            Event::Paste(text) => paste(texts, state, &text),
            Event::PasteImage(pixels) => {
                state.arrivals.bring(ui.ctx(), PictureSource::Pixels(pixels), None);
            }
            _ => {}
        }
    }
}

/// What was copied in draw.io.
fn drawio(text: &str) -> Option<Diagram> {
    Drawio::read(text.as_bytes()).ok()
}

/// What comes can be what was copied here, code, or only words.
fn paste(texts: &YuragiTexts, state: &mut EditorState, text: &str) {
    // Some systems change how the lines end.
    let same = |one: &str| one.lines().map(str::trim_end).collect::<Vec<_>>().join("\n");
    if text.trim().is_empty() || same(text) == same(&state.copied_text) {
        state.paste();
        return;
    }
    if let Some(copied) = drawio(text) {
        state.add_in_view(&NewObject::Pieces(copied));
        return;
    }
    if state.bring_math(text) {
        return;
    }
    if FilmText::is_film(text) {
        state.open_tab(StudioTab::Rig);
        let shapes = state.diagram().shapes().iter();
        let names: Vec<_> = shapes.map(|shape| (shape.id, short_name(shape, texts))).collect();
        state.set_film_code(text.to_owned(), &names);
    } else if let Ok(animation) = MotionText::read(text) {
        state.edit_animation(None, texts);
        if let Some(editing) = state.animation_editing_mut() {
            editing.load(animation, texts);
        }
    } else if TextKind::of(text).is_some() {
        state.open_text(Some(text.to_owned()));
    } else {
        state.add_words(text);
    }
}

/// Arrows move the selection: a step, or a pixel with Shift. With Ctrl they
/// add a connected shape on that side.
fn arrows(ui: &Ui, state: &mut EditorState) {
    for (key, side) in [
        (Key::ArrowUp, Side::Top),
        (Key::ArrowRight, Side::Right),
        (Key::ArrowDown, Side::Bottom),
        (Key::ArrowLeft, Side::Left),
    ] {
        if ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, key)) {
            if let Some(id) = state.selection().single()
                && let Some(new) = state.add_neighbor(id, side)
            {
                ui.memory_mut(|memory| memory.request_focus(object_id(new)));
            }
            continue;
        }
        let by_pixel = ui.input_mut(|input| input.count_and_consume_key(Modifiers::SHIFT, key));
        let by_step = ui.input_mut(|input| input.count_and_consume_key(Modifiers::NONE, key));
        let mut by = Vec2::ZERO;
        for _ in 0..by_pixel {
            by += side.direction();
        }
        for _ in 0..by_step {
            by += side.direction() * YuragiCanvas::SNAP;
        }
        if by != Vec2::ZERO {
            state.nudge(by);
        }
    }
}

/// Opens the text of the selected shape, with what was typed already in it.
fn write(ui: &Ui, state: &mut EditorState) {
    let Some(id) = state.single_shape().map(|shape| shape.id) else { return };
    if YuragiKeys::pressed(ui, YuragiAction::Write) {
        state.start_text(id, None);
        return;
    }
    let typed: String = ui.input(|input| {
        let texts = input.events.iter().filter_map(|event| match event {
            Event::Text(text) => Some(text.as_str()),
            _ => None,
        });
        texts.collect()
    });
    if !typed.trim().is_empty() {
        state.start_text(id, Some(typed));
        ui.memory_mut(|memory| memory.request_focus(field_id()));
    }
}
