use egui::{
    Align2, Area, Frame, Id, Key, Modifiers, Order, Role, Sense, Stroke, Ui, ViewportCommand,
    WidgetInfo, vec2,
};

use super::super::super::state::{EditorState, ShowTool};
use super::super::motion::film_panel::times;
use super::super::windows::notes_window::NotesWindow;
use super::play_canvas::PlayCanvas;
use super::show_tools::ShowTools;
use crate::core::constants::YuragiShortcuts;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcons, YuragiMotion, YuragiRadius, YuragiSizes,
    YuragiSpacing,
};
use crate::core::widgets::{YuragiFade, YuragiIconButton};

/// The canvas alone, while the diagram is presented. A click, the space bar or
/// the arrows go on, and its parts answer as always.
pub struct ShowCanvas;

/// What the person asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Next,
    Back,
    Pause,
    Leave,
    Take(ShowTool),
    Erase,
    Notes,
}

impl ShowCanvas {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let view = ui.available_rect_before_wrap();
        // Under the parts of the diagram, that have the click for themselves.
        let back = ui.interact(view, Id::unique("yuragi_show"), Sense::click() - Sense::FOCUSABLE);
        PlayCanvas::show(ui, texts, state);
        ShowTools::answer(ui, state);
        NotesWindow::show(ui.ctx(), texts, state);
        say(ui, state);
        let step = keys(ui).or_else(|| bar(ui, texts, state));
        let step = step.or_else(|| back.clicked().then_some(Step::Next));
        match step {
            Some(Step::Next) if state.show().is_some_and(|show| !show.is_live) => {
                state.pause_show();
            }
            Some(Step::Next) => state.go_next(),
            Some(Step::Back) => state.go_back(),
            Some(Step::Pause) => state.pause_show(),
            Some(Step::Leave) => leave(ui, state),
            Some(Step::Take(tool)) => state.ink.take(tool),
            Some(Step::Erase) => state.ink.erase(false),
            Some(Step::Notes) => state.ink.has_notes = !state.ink.has_notes,
            None => {}
        }
    }
}

/// The words of the moment, for who hears the screen.
fn say(ui: &Ui, state: &EditorState) {
    let beat = state.diagram().film().beat_at(state.reel.time);
    let Some(words) = beat.map(|beat| beat.words.trim()).filter(|words| !words.is_empty()) else {
        return;
    };
    let place = state.camera.view();
    let place = place.with_min_y(place.bottom() - place.height() * 0.5 * 0.5);
    let response = ui.interact(place, Id::unique("yuragi_subtitles"), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, words));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_live(egui::accesskit::Live::Polite);
    });
}

/// The window goes back to be as it was.
fn leave(ui: &Ui, state: &mut EditorState) {
    if state.stop_show().is_some_and(|show| show.gives_back_window) {
        ui.ctx().send_viewport_cmd(ViewportCommand::Fullscreen(false));
    }
}

fn keys(ui: &Ui) -> Option<Step> {
    if ui.input_mut(|input| input.consume_shortcut(&YuragiShortcuts::CANCEL)) {
        return Some(Step::Leave);
    }
    // A part that has the keyboard keeps them.
    if ui.memory(egui::Memory::focused).is_some() {
        return None;
    }
    let pressed = |keys: &[Key]| {
        ui.input_mut(|input| keys.iter().any(|key| input.consume_key(Modifiers::NONE, *key)))
    };
    if pressed(&[Key::Space, Key::Enter, Key::ArrowRight, Key::ArrowDown, Key::PageDown]) {
        return Some(Step::Next);
    }
    for (key, step) in [
        (Key::L, Step::Take(ShowTool::Light)),
        (Key::P, Step::Take(ShowTool::Pencil)),
        (Key::Z, Step::Erase),
        (Key::N, Step::Notes),
    ] {
        if pressed(&[key]) {
            return Some(step);
        }
    }
    pressed(&[Key::ArrowLeft, Key::ArrowUp, Key::PageUp]).then_some(Step::Back)
}

/// It shows when the pointer moves or the keyboard reaches it, and goes away.
fn bar(ui: &Ui, texts: &YuragiTexts, state: &EditorState) -> Option<Step> {
    let id = Id::unique("yuragi_show_bar");
    let ctx = ui.ctx();
    let (now, moves) = ctx.input(|input| (input.time, input.pointer.is_moving()));
    let last = ctx.data_mut(|data| {
        let last = data.get_temp_mut_or(id, now);
        // The time of another presentation can be from long before.
        if moves {
            *last = now;
        }
        *last
    });
    let is_used = ctx.data(|data| data.get_temp::<bool>(id)).unwrap_or_default();
    let left = YuragiMotion::SHOW_BAR - (now - last);
    if left > 0.0 {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
    }
    let seen = YuragiFade::open(ctx, id.with("seen"), left > 0.0 || is_used);
    let colors = YuragiColors::of(ctx);
    let mut step = None;
    let area = Area::new(id).order(Order::Foreground);
    let area = area.anchor(Align2::CENTER_BOTTOM, vec2(0.0, -YuragiSizes::SHOW_BAR));
    let area = area.show(ctx, |ui| {
        ui.set_opacity(seen);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.border))
            .corner_radius(YuragiRadius::CONTROL)
            .inner_margin(YuragiSpacing::GAP_8);
        let buttons = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
            let is_playing = state.reel.is_playing;
            let (icon, words) = if is_playing {
                (YuragiIcons::PAUSE, texts.motion_film_pause)
            } else {
                (YuragiIcons::PLAY, texts.motion_film_play)
            };
            let buttons = [
                (YuragiIcons::BACK, texts.studio_back, Step::Back),
                (icon, words, Step::Pause),
                (YuragiIcons::ARROW, texts.studio_next, Step::Next),
            ];
            let mut is_focused = false;
            for (icon, words, what) in buttons {
                let button = YuragiIconButton::new(icon, words).show(ui);
                is_focused |= button.has_focus();
                if button.clicked() {
                    step = Some(what);
                }
            }
            times(ui, texts, state);
            let tool = state.ink.tool;
            let tools = [
                (YuragiIcons::LIGHT, texts.beats_light, ShowTool::Light),
                (YuragiIcons::PEN, texts.beats_pencil, ShowTool::Pencil),
            ];
            for (icon, words, what) in tools {
                let button = YuragiIconButton::new(icon, words).selected(tool == what).show(ui);
                is_focused |= button.has_focus();
                if button.clicked() {
                    step = Some(Step::Take(what));
                }
            }
            let has_lines = !state.ink.lines().is_empty();
            let erase = YuragiIconButton::new(YuragiIcons::ERASER, texts.beats_erase);
            let erase = erase.enabled(has_lines).show(ui);
            is_focused |= erase.has_focus();
            if erase.clicked() {
                step = Some(Step::Erase);
            }
            let notes = YuragiIconButton::new(YuragiIcons::NOTES, texts.beats_notes);
            let notes = notes.selected(state.ink.has_notes).show(ui);
            is_focused |= notes.has_focus();
            if notes.clicked() {
                step = Some(Step::Notes);
            }
            let leave = YuragiIconButton::new(YuragiIcons::CLOSE, texts.studio_leave).show(ui);
            is_focused |= leave.has_focus();
            if leave.clicked() {
                step = Some(Step::Leave);
            }
            is_focused
        };
        frame.show(ui, |ui| ui.horizontal(buttons).inner).inner
    });
    let is_used = area.inner || area.response.contains_pointer();
    ctx.data_mut(|data| data.insert_temp(id, is_used));
    step
}
