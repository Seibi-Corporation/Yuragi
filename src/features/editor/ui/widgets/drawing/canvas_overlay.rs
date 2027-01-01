//! What is drawn around the diagram and is not part of it.

use egui::{Color32, Context, LayerId, Order, Painter, Pos2, Rect, Stroke, StrokeKind, Ui};

use super::super::super::super::data::models::{
    Cube, Diagram, Pattern, Shape, ShapeKind, Side, Story,
};
use super::super::super::super::data::services::{ConnectorRoute, Lanes};
use super::super::super::state::{Camera, EditorState, Gesture, NewObject};
use super::super::painters::chip_painter::ChipPainter;
use super::super::painters::connector_painter::{ConnectorPainter, line_color, paint_route};
use super::super::painters::cube_painter::CubePainter;
use super::super::painters::drawing_painter::DrawingPainter;
use super::super::painters::moving_shape::{look, uncovered};
use super::super::painters::photo_painter::PhotoPainter;
use super::super::painters::pin_painter::PinPainter;
use super::super::painters::shape_painter::ShapePainter;
use super::super::painters::story_painter::StoryPainter;
use super::super::painters::tech_painter::TechPainter;
use super::super::painters::texture_painter::TexturePainter;
use super::canvas_text::paint_text;
use super::cube_canvas::sample;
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

/// The part that the camera sees in the selected beat.
pub fn beat(ui: &Ui, state: &EditorState) {
    let Some(frame) = state.beat_frame() else { return };
    let place = state.camera.rect_to_screen(frame);
    let stroke = Stroke::new(YuragiBorders::THICK, YuragiColors::of(ui.ctx()).selection);
    let corners = [place.left_top(), place.right_top(), place.right_bottom(), place.left_bottom()];
    let around: Vec<_> = corners.into_iter().chain([place.left_top()]).collect();
    let [dash, gap] = YuragiCanvas::DASH;
    ui.painter().extend(egui::Shape::dashed_line(&around, stroke, dash, gap));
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
            let Some(shape) = state.diagram().shape(from.shape) else { return };
            let start = shape.pin(from.pin).map(|pin| (pin.place(shape.frame), pin.side));
            let goal = state.pin_at(*pointer).filter(|end| end.shape != from.shape);
            let goal = goal.and_then(|end| {
                let shape = state.diagram().shape(end.shape)?;
                shape.pin(end.pin).map(|pin| (pin.place(shape.frame), pin.side))
            });
            if start.is_some() || goal.is_some() {
                pin_gesture(ui, camera, shape.frame, start, goal, *pointer);
                return;
            }
            let target = super::canvas::shape_at(state, *pointer)
                .filter(|target| *target != from.shape)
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

type Place = (Pos2, Side);

/// The connector that comes from a pin, or arrives at one.
fn pin_gesture(
    ui: &Ui,
    camera: &Camera,
    frame: Rect,
    start: Option<Place>,
    goal: Option<Place>,
    pointer: Pos2,
) {
    let color = YuragiColors::of(ui.ctx()).selection;
    let route = if let Some(end) = goal {
        let nearest = Side::ALL.map(|side| (side.middle(frame), side)).into_iter();
        let nearest =
            nearest.min_by(|one, two| one.0.distance(end.0).total_cmp(&two.0.distance(end.0)));
        let Some(start) = start.or(nearest) else { return };
        ConnectorRoute::joined(start, end)
    } else {
        let Some((start, _)) = start else { return };
        vec![start, pointer]
    };
    paint_route(ui.painter(), camera, &route, color);
    if let Some((place, _)) = goal {
        let stroke = Stroke::new(YuragiBorders::THICK, color);
        let radius = YuragiCanvas::DOT + YuragiBorders::THICK;
        ui.painter().circle_stroke(camera.to_screen(place), radius, stroke);
    }
}

/// What comes from the panel, under the pointer.
pub fn new_object(ctx: &Context, state: &EditorState) {
    let Some(Gesture::New(object)) = state.gesture() else { return };
    let Some(place) = ctx.pointer_latest_pos() else { return };
    let content = object_content(object);
    let Some(bounds) = content.bounds() else { return };
    let frame = Rect::from_center_size(place, bounds.size() * state.camera.zoom());
    let layer = LayerId::new(Order::Tooltip, egui::Id::unique("yuragi_new_object"));
    let painter = ctx.layer_painter(layer);
    picture(&painter, &content, frame, YuragiTheme::current(ctx));
    let stroke = Stroke::new(YuragiBorders::THIN, YuragiColors::of(ctx).selection);
    painter.rect_stroke(frame, 0.0, stroke, StrokeKind::Middle);
}

/// What an object will be, alone.
pub fn object_content(object: &NewObject) -> Diagram {
    match object {
        NewObject::Widget(content) | NewObject::Pieces(content) => content.clone(),
        NewObject::Chip(chip) => {
            let mut content = Diagram::default();
            let frame = Rect::from_min_size(egui::Pos2::ZERO, chip.size());
            let id = content.add(ShapeKind::Chip, frame, YuragiSwatch::default());
            content.set_chip(id, *chip);
            content
        }
        NewObject::Cube(cube) => {
            let mut content = Diagram::default();
            let frame = Rect::from_min_size(egui::Pos2::ZERO, Cube::size());
            let id = content.add(ShapeKind::Cube, frame, YuragiSwatch::default());
            if let Some(shape) = content.shape_mut(id) {
                *shape = Shape { id, ..sample(*cube, frame) };
            }
            content
        }
        NewObject::Story(kind) => {
            let mut content = Diagram::default();
            let frame = Rect::from_min_size(egui::Pos2::ZERO, ShapeKind::Story.size());
            let id = content.add(ShapeKind::Story, frame, YuragiSwatch::default());
            if let Some(shape) = content.shape_mut(id) {
                shape.story = Some(Story::new(*kind));
            }
            content
        }
        NewObject::Tech(tech) => {
            let mut content = Diagram::default();
            let frame = Rect::from_min_size(egui::Pos2::ZERO, ShapeKind::Tech.size());
            let id = content.add(ShapeKind::Tech, frame, YuragiSwatch::default());
            if let Some(shape) = content.shape_mut(id) {
                shape.tech = Some(tech.clone());
            }
            content
        }
        NewObject::Shape(kind) | NewObject::Filled(kind, _) => {
            let mut content = Diagram::default();
            let frame = Rect::from_min_size(egui::Pos2::ZERO, kind.size());
            content.add(*kind, frame, YuragiSwatch::default());
            content
        }
    }
}

/// A diagram as large as it fits in a place.
pub fn picture_with_words(painter: &Painter, content: &Diagram, place: Rect, theme: YuragiTheme) {
    picture(painter, content, place, theme);
    let Some(bounds) = content.bounds() else { return };
    let camera = Camera::picture(place, bounds);
    for shape in content.shapes().iter().filter(|shape| !shape.is_away()) {
        paint_text(painter, shape, camera.rect_to_screen(shape.frame), camera.zoom());
    }
}

/// The same, without its words.
pub fn picture(painter: &Painter, content: &Diagram, place: Rect, theme: YuragiTheme) {
    CubePainter::look(painter.ctx(), content);
    let Some(bounds) = content.bounds() else { return };
    let camera = Camera::picture(place, bounds);
    let zoom = camera.zoom();
    let outline = YuragiCanvas::OUTLINE * zoom.max(0.5);
    let seen = || content.shapes().iter().filter(|shape| !shape.is_away());
    // The lanes are behind everything, also behind the lines.
    for shape in seen().filter(|shape| shape.kind.is_lane()) {
        let (frame, colors) = (camera.rect_to_screen(shape.frame), shape.swatch.colors(theme));
        ShapePainter::paint(painter, shape.kind, frame, colors, outline, zoom, shape.level);
    }
    let lanes = Lanes::of(content, |shape| shape.frame);
    for one in content.connectors() {
        let end = |id| content.shape(id).filter(|shape| !shape.is_away());
        if let (Some(from), Some(to)) = (end(one.from), end(one.to)) {
            let route = lanes.route(one, (from, from.frame), (to, to.frame));
            let color = line_color(one, theme);
            ConnectorPainter { painter, camera: &camera, color }.show(one, &route);
        }
    }
    for shape in seen().filter(|shape| !shape.kind.is_lane()) {
        let frame = camera.rect_to_screen(shape.frame);
        PhotoPainter::paint(painter, shape, frame, zoom);
        DrawingPainter::paint(painter, shape, frame, zoom);
        TexturePainter::paint(painter, shape, frame, zoom);
        let colors = uncovered(shape, look(shape, shape.swatch.colors(theme)));
        ShapePainter::paint(painter, shape.kind, frame, colors, outline, zoom, shape.level);
        ChipPainter::paint(painter, shape, frame, zoom);
        PinPainter::paint(painter, shape, frame, zoom);
        StoryPainter::paint(painter, shape, frame);
        TechPainter::paint(painter, shape, frame);
    }
}

/// Another theme comes little by little, as a light that grows.
pub fn change_dress(ui: &Ui, view: Rect, color: Color32) {
    let id = egui::Id::unique("yuragi_canvas_dress");
    let now = ui.input(|input| input.time);
    let known = ui.ctx().data(|data| data.get_temp::<(Color32, f64)>(id));
    let (last, when) = known.unwrap_or((color, f64::NEG_INFINITY));
    let when = if last == color { when } else { now };
    ui.ctx().data_mut(|data| data.insert_temp(id, (color, when)));
    let left = 1.0 - ((now - when) as f32 / YuragiMotion::LONG);
    if left > 0.0 && !YuragiMotion::is_reduced(ui.ctx()) {
        ui.painter().rect_filled(view, 0.0, color.gamma_multiply(left));
        ui.ctx().request_repaint();
    }
}
