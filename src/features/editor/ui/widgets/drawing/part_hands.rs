//! A part that is taken somewhere else, or held down.

use egui::{EventFilter, Key, Modifiers, Response, Ui, Vec2};

use super::super::super::super::data::models::{Shape, ShapeKind};
use super::super::super::super::data::services::Player;
use super::super::super::state::Camera;
use super::used::Used;
use crate::core::theme::YuragiCanvas;

/// It goes with the pointer, or with the arrows when it has the keyboard.
pub fn drag(ui: &Ui, response: &Response, shape: &Shape, camera: &Camera) -> Option<Used> {
    if response.dragged() {
        let by = response.drag_delta() / camera.zoom();
        return (by != Vec2::ZERO).then_some(Used::Dragged(shape.id, by, false));
    }
    if response.drag_stopped() {
        return Some(Used::Dragged(shape.id, Vec2::ZERO, true));
    }
    if !response.has_focus() || shape.kind == ShapeKind::Slider {
        return None;
    }
    let filter =
        EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
    let keys = [
        (Key::ArrowUp, Vec2::UP),
        (Key::ArrowDown, Vec2::DOWN),
        (Key::ArrowLeft, Vec2::LEFT),
        (Key::ArrowRight, Vec2::RIGHT),
    ];
    let by = keys.into_iter().fold(Vec2::ZERO, |by, (key, way)| {
        let times = ui.input_mut(|input| input.count_and_consume_key(Modifiers::NONE, key));
        by + way * times as f32 * YuragiCanvas::SNAP * 2.0
    });
    (by != Vec2::ZERO).then_some(Used::Dragged(shape.id, by, true))
}

/// A button that is on only while it is held, with the pointer or the keyboard.
pub fn hold(ui: &Ui, response: &Response, shape: &Shape, player: &Player) -> Option<Used> {
    let is_plate = Player::is_held_cube(shape);
    if !is_plate {
        shape.chip.filter(|chip| chip.kind.is_pressed())?;
    }
    let by_keys = response.has_focus()
        && ui.input(|input| input.key_down(Key::Space) || input.key_down(Key::Enter));
    let is_down = response.is_pointer_button_down_on() || by_keys;
    let was = if is_plate {
        player.world().and_then(|world| world.get(shape.id)).is_some_and(|one| one.is_held)
    } else {
        player.circuit().is_some_and(|circuit| circuit.is_pressed(shape.id))
    };
    // The table can press it too, and that stays until something is let go.
    let is_let_go = ui.input(|input| {
        let keys = [Key::Space, Key::Enter].into_iter().any(|key| input.key_released(key));
        input.pointer.any_released() || keys
    });
    if was && !is_let_go {
        return None;
    }
    (is_down != was).then_some(Used::Held(shape.id, is_down))
}
