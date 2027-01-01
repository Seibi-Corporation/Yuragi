//! The keys of the devices while a diagram is used, one by one.

use egui::{Event, EventFilter, Key, Rect, Response, Role, Sense, Ui, WidgetInfo};

use super::super::super::super::data::models::{Chip, ChipKind, DevicePlaces, Shape};
use super::super::super::super::data::services::{BACK, NEW_LINE, Player};
use super::super::names::chip_names::letters;
use super::super::names::editor_names::shape_name;
use super::super::painters::chip_painter::ChipPainter;
use super::canvas::object_id;
use super::used::Used;
use crate::core::l10n::YuragiTexts;

/// What the person did, and the key with the keyboard.
pub fn show(
    ui: &Ui,
    texts: &YuragiTexts,
    player: &Player,
    shape: &Shape,
    frame: Rect,
    zoom: f32,
) -> (Option<Used>, Option<Response>) {
    let Some(chip) = shape.chip else { return (None, None) };
    let screen = DevicePlaces::screen(&chip, ChipPainter::body(shape, frame, zoom));
    match chip.kind {
        ChipKind::Keyboard => keyboard(ui, texts, shape, screen),
        ChipKind::Dip | ChipKind::Keypad => keys(ui, texts, player, shape, (chip, screen)),
        _ => (None, None),
    }
}

fn keys(
    ui: &Ui,
    texts: &YuragiTexts,
    player: &Player,
    shape: &Shape,
    (chip, screen): (Chip, Rect),
) -> (Option<Used>, Option<Response>) {
    let was = player.circuit().map_or(0, |circuit| circuit.keys(shape.id));
    let is_dip = chip.kind == ChipKind::Dip;
    let count = usize::from(if is_dip { chip.bits } else { Chip::KEYS });
    let name = shape_name(shape, texts);
    let mut now = if is_dip { was } else { 0 };
    let mut focused = None;
    let mut reached = None;
    for index in 0..count {
        let bit = 1_u64 << if is_dip { count - 1 - index } else { index };
        let id = object_id(shape.id).with("key").with(index);
        let response = ui.interact(DevicePlaces::place(&chip, screen, index), id, Sense::click());
        response.widget_info(|| {
            if is_dip {
                let words = texts.chips_switch_of(&(count - 1 - index).to_string(), &name);
                WidgetInfo::selected(Role::Switch, true, was & bit != 0, words)
            } else {
                let words = texts.chips_key(&letters(index as u64, 4), &name);
                WidgetInfo::labeled(Role::Button, true, words)
            }
        });
        if is_dip {
            now ^= if response.clicked() { bit } else { 0 };
        } else if response.is_pointer_button_down_on() || is_held(ui, &response) {
            now |= bit;
        }
        if response.gained_focus() {
            reached = Some(Used::Reached(shape.frame));
        }
        if response.has_focus() {
            focused = Some(response);
        }
    }
    ((now != was).then_some(Used::Keys(shape.id, now)).or(reached), focused)
}

fn is_held(ui: &Ui, response: &Response) -> bool {
    response.has_focus()
        && ui.input(|input| input.key_down(Key::Space) || input.key_down(Key::Enter))
}

/// Takes everything that is typed while it has the keyboard, except Tab.
fn keyboard(
    ui: &Ui,
    texts: &YuragiTexts,
    shape: &Shape,
    screen: Rect,
) -> (Option<Used>, Option<Response>) {
    let response = ui.interact(screen, object_id(shape.id).with("typing"), Sense::click());
    let words = texts.chips_type_in(&shape_name(shape, texts));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &words));
    if response.clicked() {
        response.request_focus();
    }
    let reached = response.gained_focus().then_some(Used::Reached(shape.frame));
    if !response.has_focus() {
        return (reached, None);
    }
    let filter =
        EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
    let mut typed = Vec::new();
    ui.input(|input| {
        for event in &input.events {
            match event {
                Event::Text(text) => {
                    typed.extend(text.chars().map(|letter| u8::try_from(letter).unwrap_or(b'?')));
                }
                Event::Key { key: Key::Enter, pressed: true, .. } => typed.push(NEW_LINE as u8),
                Event::Key { key: Key::Backspace, pressed: true, .. } => typed.push(BACK as u8),
                _ => {}
            }
        }
    });
    let used = (!typed.is_empty()).then_some(Used::Typed(shape.id, typed));
    (used.or(reached), Some(response))
}
