use egui::{
    Align2, Area, EventFilter, Id, Key, Modifiers, Order, Pos2, Rect, Role, Sense, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo,
};

use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTheme,
};
use crate::core::widgets::YuragiFocusRing;

/// All of a diagram, very small, with the part that is in view. To press it goes
/// there.
pub struct MiniMap;

impl MiniMap {
    pub fn show(ui: &Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let view = state.camera.view();
        let size = Vec2::from(YuragiSizes::MINI_MAP);
        let gap = YuragiSpacing::GAP_16;
        // In a small canvas it would only be in the way.
        let has_room = view.size().x > size.x * 2.0 && view.size().y > size.y * 2.0;
        let Some(bounds) = state.diagram().bounds().filter(|_| state.shows_map && has_room) else {
            return;
        };
        let corner = view.right_bottom() - Vec2::splat(gap);
        let area = Area::new(Id::unique("yuragi_mini_map")).order(Order::Middle);
        let area = area.pivot(Align2::RIGHT_BOTTOM).fixed_pos(corner).constrain_to(view);
        area.show(ui.ctx(), |ui| content(ui, texts, state, bounds, size));
    }
}

fn content(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, bounds: Rect, size: Vec2) {
    let colors = YuragiColors::of(ui.ctx());
    let (place, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::labeled(Role::Slider, true, texts.editor_map));
    let seen = state.camera.seen();
    // Also what is in view, when it is out of the drawing.
    let all = bounds.union(seen.intersect(bounds.expand2(seen.size())));
    let inside = place.shrink(YuragiSpacing::GAP_8);
    let scale = (inside.size() / all.size().max(Vec2::splat(1.0))).min_elem();
    let to_map = |one: Rect| {
        let center = inside.center() + (one.center() - all.center()) * scale;
        Rect::from_center_size(center, one.size() * scale)
    };
    let background = state.diagram().background;
    let theme = background.theme(YuragiTheme::current(ui.ctx()));
    let back = background.dress.color(background.color, YuragiTheme::current(ui.ctx()));
    let painter = ui.painter().with_clip_rect(place);
    let edge = Stroke::new(YuragiBorders::THIN, colors.border);
    painter.rect(place, YuragiRadius::CONTROL, back, edge, StrokeKind::Inside);
    for shape in state.diagram().shapes().iter().filter(|shape| !shape.is_away()) {
        let look = shape.swatch.colors(theme);
        let small = to_map(shape.frame);
        let small = Rect::from_center_size(small.center(), small.size().max(Vec2::splat(1.0)));
        let line = Stroke::new(YuragiBorders::THIN, look.outline);
        painter.rect(small, 1.0, look.fill, line, StrokeKind::Inside);
    }
    let here = to_map(seen).intersect(place.shrink(1.0));
    let mark = Stroke::new(YuragiBorders::THICK, YuragiColors::for_theme(theme).selection);
    painter.rect_stroke(here, 0.0, mark, StrokeKind::Inside);
    let go = |state: &mut EditorState, center: Pos2| {
        let goal = Rect::from_center_size(center, seen.size());
        state.camera.film(goal);
    };
    if let Some(at) = response.interact_pointer_pos() {
        go(state, all.center() + (at - inside.center()) / scale);
    }
    if response.has_focus() {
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
            by + way * times as f32
        });
        if by != Vec2::ZERO {
            go(state, seen.center() + by * YuragiCanvas::MAP_STEP / state.camera.zoom());
        }
    }
    YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
}
