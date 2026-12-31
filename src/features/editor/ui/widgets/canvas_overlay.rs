//! What is drawn around the diagram and is not part of it.

use egui::{Context, LayerId, Order, Painter, Rect, Stroke, StrokeKind, Ui};

use super::super::super::data::models::{Diagram, Pattern};
use super::super::super::data::services::ConnectorRoute;
use super::super::state::{Camera, EditorState, Gesture, NewObject};
use super::canvas_connectors::paint_route;
use super::canvas_text::paint_text;
use super::liquid_shape::LiquidShape;
use super::shape_painter::ShapePainter;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSwatch,
    YuragiTheme,
};

/// The dots or lines of the background. They thin out when the canvas is far.
pub fn pattern(painter: &Painter, camera: &Camera, pattern: Pattern, color: egui::Color32) {
    if pattern == Pattern::Plain {
        return;
    }
    let mut step = YuragiCanvas::GRID;
    while step * camera.zoom() < YuragiCanvas::GRID_MIN {
        step *= 2.0;
    }
    let view = camera.view();
    let first = (camera.to_diagram(view.min) / step).ceil() * step;
    let last = camera.to_diagram(view.max);
    if pattern == Pattern::Lines {
        let stroke = Stroke::new(YuragiBorders::THIN, color);
        let mut line = first;
        while line.x <= last.x {
            painter.vline(camera.to_screen(line).x, view.y_range(), stroke);
            line.x += step;
        }
        while line.y <= last.y {
            painter.hline(view.x_range(), camera.to_screen(line).y, stroke);
            line.y += step;
        }
        return;
    }
    let mut y = first.y;
    while y <= last.y {
        let mut x = first.x;
        while x <= last.x {
            let place = camera.to_screen(egui::pos2(x, y));
            painter.circle_filled(place, YuragiCanvas::GRID_DOT, color);
            x += step;
        }
        y += step;
    }
}

/// The lines that show what the moving shape is aligned with.
pub fn guides(ui: &Ui, state: &EditorState) {
    let stroke = Stroke::new(YuragiBorders::THIN, YuragiColors::of(ui.ctx()).selection);
    for guide in state.guides() {
        let ends = [state.camera.to_screen(guide.from), state.camera.to_screen(guide.to)];
        ui.painter().line_segment(ends, stroke);
    }
}

/// The box that selects, or the connector that looks for its end.
pub fn gesture(ui: &Ui, state: &EditorState) {
    let color = YuragiColors::of(ui.ctx()).selection;
    let camera = &state.camera;
    match state.gesture() {
        Some(Gesture::Marquee { start, pointer, .. }) => {
            let area = camera.rect_to_screen(Rect::from_two_pos(*start, *pointer));
            let stroke = Stroke::new(YuragiBorders::THIN, color);
            ui.painter().rect_stroke(area, 0.0, stroke, StrokeKind::Middle);
        }
        Some(Gesture::Connect { from, pointer }) => {
            let Some(shape) = state.diagram().shape(*from) else { return };
            let target = super::canvas::shape_at(state, *pointer)
                .filter(|target| target != from)
                .and_then(|target| state.diagram().shape(target));
            let end = target.map_or_else(|| Rect::from_pos(*pointer), |target| target.frame);
            paint_route(ui.painter(), camera, &ConnectorRoute::between(shape.frame, end), color);
            if target.is_some() {
                let frame = camera.rect_to_screen(end).expand(YuragiBorders::THICK);
                let stroke = Stroke::new(YuragiBorders::THICK, color);
                ui.painter().rect_stroke(frame, YuragiRadius::CONTROL, stroke, StrokeKind::Outside);
            }
        }
        _ => {}
    }
}

/// What comes from the panel, under the pointer.
pub fn new_object(ctx: &Context, state: &EditorState) {
    let Some(Gesture::New(object)) = state.gesture() else { return };
    let Some(place) = ctx.pointer_latest_pos() else { return };
    let content = match object {
        NewObject::Widget(content) => content.clone(),
        NewObject::Shape(kind) => {
            let mut content = Diagram::default();
            let frame = Rect::from_min_size(egui::Pos2::ZERO, kind.size());
            content.add(*kind, frame, YuragiSwatch::default());
            content
        }
    };
    let Some(bounds) = content.bounds() else { return };
    let frame = Rect::from_center_size(place, bounds.size() * state.camera.zoom());
    let layer = LayerId::new(Order::Tooltip, egui::Id::unique("yuragi_new_object"));
    let painter = ctx.layer_painter(layer);
    picture(&painter, &content, frame, YuragiTheme::current(ctx));
    let stroke = Stroke::new(YuragiBorders::THIN, YuragiColors::of(ctx).selection);
    painter.rect_stroke(frame, 0.0, stroke, StrokeKind::Middle);
}

/// A diagram as large as it fits in a place, without its words.
pub fn picture(painter: &Painter, content: &Diagram, place: Rect, theme: YuragiTheme) {
    let Some(bounds) = content.bounds() else { return };
    let camera = Camera::picture(place, bounds);
    for one in content.connectors() {
        if let (Some(from), Some(to)) = (content.shape(one.from), content.shape(one.to)) {
            let route = ConnectorRoute::between(from.frame, to.frame);
            paint_route(painter, &camera, &route, YuragiColors::for_theme(theme).text);
        }
    }
    let zoom = camera.zoom();
    let outline = YuragiCanvas::OUTLINE * zoom.max(0.5);
    for shape in content.shapes() {
        let frame = camera.rect_to_screen(shape.frame);
        ShapePainter::paint(
            painter,
            shape.kind,
            frame,
            shape.swatch.colors(theme),
            outline,
            zoom,
            shape.level,
        );
    }
}

/// The shapes that are pulled as liquid: what is left, what has followed the
/// pointer, and the neck between both.
pub fn stretched(ui: &Ui, state: &EditorState) {
    let is_reduced = YuragiMotion::is_reduced(ui.ctx());
    for (id, from, to, done) in state.stretches() {
        let Some(shape) = state.diagram().shape(id) else { continue };
        let done = if is_reduced { 1.0 } else { done };
        let from = state.camera.rect_to_screen(from).scale_from_center(1.0 - done);
        let to = state.camera.rect_to_screen(to).scale_from_center(egui::lerp(0.5..=1.0, done));
        let zoom = state.camera.zoom();
        LiquidShape { shape, zoom }.paint(ui.painter(), from, to);
        paint_text(ui.painter(), shape, to, zoom);
    }
}
