//! What is drawn around the diagram and is not part of it.

use egui::{Context, LayerId, Order, Painter, Rect, Stroke, StrokeKind, Ui};

use super::super::super::data::models::Pattern;
use super::super::super::data::services::ConnectorRoute;
use super::super::state::{Camera, EditorState, Gesture};
use super::canvas_connectors::paint_route;
use super::shape_painter::ShapePainter;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiRadius, YuragiSwatch, YuragiTheme,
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

/// The shape that comes from the panel, under the pointer.
pub fn new_shape(ctx: &Context, state: &EditorState) {
    let Some(Gesture::New { kind }) = state.gesture() else { return };
    let Some(place) = ctx.pointer_latest_pos() else { return };
    let layer = LayerId::new(Order::Tooltip, egui::Id::unique("yuragi_new_shape"));
    let zoom = state.camera.zoom();
    let frame = Rect::from_center_size(place, kind.size() * zoom);
    let mut colors = YuragiSwatch::default().colors(YuragiTheme::current(ctx));
    colors.outline = YuragiColors::of(ctx).selection;
    let painter = ctx.layer_painter(layer);
    ShapePainter::paint(&painter, *kind, frame, colors, YuragiCanvas::OUTLINE, zoom);
    let stroke = Stroke::new(YuragiBorders::THIN, colors.outline);
    painter.rect_stroke(frame, 0.0, stroke, StrokeKind::Middle);
}
