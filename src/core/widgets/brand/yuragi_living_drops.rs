use egui::{Pos2, Rect, Ui};

use crate::core::motion::LiquidNeck;
use crate::core::theme::{YuragiDrops, YuragiMotion, YuragiTheme};

/// Drops of the colors of the brand that float, meet and part. They are only
/// decoration: nothing is said with them, and they stay still when the person
/// asked for less movement.
pub struct YuragiLivingDrops;

impl YuragiLivingDrops {
    pub fn paint(ui: &Ui, area: Rect) {
        let is_still = YuragiMotion::is_reduced(ui.ctx());
        let (time, pointer) = ui.input(|input| (input.time, input.pointer.hover_pos()));
        let turn = if is_still { 0.0 } else { YuragiDrops::turn(time) };
        let side = area.size().min_elem();
        for drop in YuragiDrops::of(YuragiTheme::current(ui.ctx())) {
            let pointer = pointer.filter(|_| !is_still);
            let circles = drop
                .circles(area, turn)
                .map(|(center, radius)| (push(center, pointer, side), radius));
            let [large, small] = circles;
            if let Some(neck) = LiquidNeck::between(large, small, YuragiDrops::JOIN) {
                neck.paint(ui.painter(), drop.color, 1.0);
            }
            for (center, radius) in circles {
                ui.painter().circle_filled(center, radius, drop.color);
            }
        }
        // Behind another window or out of view they rest, and so does the computer.
        let is_seen = ui.is_rect_visible(area) && ui.input(|input| input.focused);
        if !is_still && is_seen {
            ui.ctx().request_repaint();
        }
    }
}

/// The pointer moves the drops aside, more the closer it is.
fn push(center: Pos2, pointer: Option<Pos2>, side: f32) -> Pos2 {
    let Some(pointer) = pointer else { return center };
    let away = center - pointer;
    let near = 1.0 - (away.length() / (YuragiDrops::PUSH_REACH * side)).min(1.0);
    center + away.normalized() * near * near * YuragiDrops::PUSH * side
}
