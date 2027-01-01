use egui::{
    Align2, Area, Frame, Id, Key, Modifiers, Order, Sense, Stroke, Ui, ViewportCommand, vec2,
};

use super::super::super::state::EditorState;
use super::super::motion::film_panel::times;
use super::play_canvas::PlayCanvas;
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
}

impl ShowCanvas {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let view = ui.available_rect_before_wrap();
        // Under the parts of the diagram, that have the click for themselves.
        let back = ui.interact(view, Id::unique("yuragi_show"), Sense::click() - Sense::FOCUSABLE);
        PlayCanvas::show(ui, texts, state);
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
            None => {}
        }
    }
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
