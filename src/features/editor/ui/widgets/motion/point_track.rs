use egui::{
    CursorIcon, EventFilter, Key, Modifiers, Pos2, Rect, Role, Sense, Shape as Drawing, Stroke, Ui,
    Vec2, WidgetInfo, pos2, vec2,
};

use super::super::super::super::data::models::Step;
use super::super::super::state::AnimationEditing;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes,
};
use crate::core::widgets::YuragiFocusRing;

/// The line of time of an animation, with a point for each of its steps.
pub struct PointTrack;

/// What a person did with a point.
enum Used {
    Moved(usize, f32),
    Chosen(usize),
    Removed(usize),
}

impl PointTrack {
    /// `now` is the moment that the preview shows.
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, editing: &mut AnimationEditing, now: f32) {
        let colors = YuragiColors::of(ui.ctx());
        let size = vec2(ui.available_width(), YuragiSizes::CONTROL);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        let line = area.shrink2(vec2(YuragiCanvas::HANDLE_HIT / 2.0, 0.0));
        let place = |at: f32| pos2(egui::lerp(line.x_range(), at), line.center().y);
        let thick = Stroke::new(YuragiBorders::THICK, colors.divider);
        ui.painter().line_segment([place(0.0), place(1.0)], thick);
        let played = Stroke::new(YuragiBorders::THICK, colors.selection);
        ui.painter().line_segment([place(0.0), place(now)], played);

        let mut used = None;
        for (index, step) in editing.animation.steps.iter().enumerate() {
            let center = place(step.at);
            let hit = Rect::from_center_size(center, Vec2::splat(YuragiCanvas::HANDLE_HIT));
            let id = ui.scope_id().with(("point", index));
            let response = ui.interact(hit, id, Sense::click_and_drag());
            let moment = (step.at * YuragiCanvas::LEVEL_FULL).round().to_string();
            let is_chosen = index == editing.chosen();
            response.widget_info(|| {
                WidgetInfo::selected(Role::Button, true, is_chosen, texts.motion_point(&moment))
            });
            if response.hovered() || response.dragged() {
                ui.set_cursor_icon(CursorIcon::ResizeHorizontal);
            }
            if response.clicked() || response.drag_started() || response.gained_focus() {
                used = Some(Used::Chosen(index));
            }
            if let Some(pointer) = response.interact_pointer_pos().filter(|_| response.dragged()) {
                let at = (pointer.x - line.left()) / line.width();
                used = Some(Used::Moved(index, to_step(at)));
            }
            if response.has_focus() {
                used = keys(ui, id, index, step.at).or(used);
            }
            diamond(ui, center, is_chosen || response.hovered());
            YuragiFocusRing::show_over_drawing(
                ui,
                &response,
                YuragiRadius::CONTROL,
                colors.surface,
            );
        }
        match used {
            Some(Used::Chosen(index)) => editing.choose(index),
            Some(Used::Moved(index, at)) => {
                editing.choose(index);
                if let Some(step) = editing.step() {
                    editing.set_step(Step { at, ..step }, texts);
                }
            }
            Some(Used::Removed(index)) => {
                editing.choose(index);
                editing.remove_step(texts);
            }
            None => {}
        }
    }
}

/// The arrows move the point, and Delete takes it out.
fn keys(ui: &Ui, id: egui::Id, index: usize, at: f32) -> Option<Used> {
    let filter = EventFilter { horizontal_arrows: true, ..Default::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
    let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    if pressed(Key::ArrowRight) {
        return Some(Used::Moved(index, to_step(at + YuragiMotion::POINT_STEP)));
    }
    if pressed(Key::ArrowLeft) {
        return Some(Used::Moved(index, to_step(at - YuragiMotion::POINT_STEP)));
    }
    (pressed(Key::Delete) || pressed(Key::Backspace)).then_some(Used::Removed(index))
}

/// Whole parts of a hundred.
fn to_step(at: f32) -> f32 {
    (at * YuragiCanvas::LEVEL_FULL).round() / YuragiCanvas::LEVEL_FULL
}

fn diamond(ui: &Ui, center: Pos2, is_full: bool) {
    let colors = YuragiColors::of(ui.ctx());
    let reach = YuragiCanvas::DOT + YuragiBorders::THIN;
    let points = [Vec2::UP, Vec2::RIGHT, Vec2::DOWN, Vec2::LEFT].map(|way| center + way * reach);
    let fill = if is_full { colors.selection } else { colors.surface };
    let stroke = Stroke::new(YuragiBorders::THICK, colors.selection);
    ui.painter().add(Drawing::convex_polygon(points.to_vec(), fill, stroke));
}
