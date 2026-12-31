use egui::{
    Color32, Painter, Pos2, Rect, Response, Role, Sense, Shape as Drawing, Stroke, Ui, Vec2,
};
use egui::{WidgetInfo, epaint::QuadraticBezierShape};

use super::super::super::data::models::Connector;
use super::super::super::data::services::{ConnectorRoute, Lanes};
use super::super::state::{Camera, EditorState};
use super::canvas::object_id;
use super::editor_names::connector_name;
use super::fork_painter::ForkPainter;
use super::in_view::InView;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiCanvas, YuragiColors};

/// Draws the connectors and selects the one that is pressed. Returns the one
/// with the keyboard.
pub fn show(ui: &Ui, texts: &YuragiTexts, state: &mut EditorState) -> Option<Response> {
    let mut focused = None;
    let colors = YuragiColors::of(ui.ctx());
    let diagram = state.diagram();
    let place = |one: &Connector| {
        let ends = (diagram.shape(one.from)?, diagram.shape(one.to)?);
        Some(ends.0.frame.union(ends.1.frame))
    };
    let in_view = InView::of(ui, &state.camera);
    let connectors = in_view.pick(diagram.connectors(), |one| one.id, place);
    let mut forks = ForkPainter::default();
    let lanes = Lanes::of(state.diagram(), |shape| state.stage.seen(shape));
    for one in connectors {
        let ends = (state.diagram().shape(one.from), state.diagram().shape(one.to));
        let (Some(from), Some(to)) = ends else { continue };
        let route = lanes.route(&one, (from, state.stage.seen(from)), (to, state.stage.seen(to)));
        let Some(middle) = ConnectorRoute::middle(&route) else { continue };

        // Each stretch answers to the pointer; the middle, also to the keyboard.
        let id = object_id(one.id);
        let sense = Sense::click() - Sense::FOCUSABLE;
        let mut pressed = false;
        let mut hovered = false;
        // From far away the lines are too thin to press; the middle still works.
        let is_near = state.camera.zoom() >= YuragiCanvas::FAR;
        for (index, pair) in route.windows(2).enumerate().filter(|_| is_near) {
            let stretch = Rect::from_two_pos(pair[0], pair[1]);
            let area = state.camera.rect_to_screen(stretch).expand(YuragiCanvas::EDGE_HIT / 2.0);
            let response = ui.interact(area, id.with(index), sense);
            pressed |= response.clicked();
            hovered |= response.hovered();
        }
        let size = Vec2::splat(YuragiCanvas::HANDLE_HIT);
        let handle = Rect::from_center_size(state.camera.to_screen(middle), size);
        let response = ui.interact(handle, id, Sense::click());
        response.widget_info(|| {
            let is_selected = state.selection().contains(one.id);
            let name = connector_name(&one, state.diagram(), texts);
            WidgetInfo::selected(Role::Button, true, is_selected, name)
        });
        if response.gained_focus() {
            state.camera.glide(|camera| camera.reveal(Rect::from_pos(middle)));
        }
        if pressed || response.clicked() {
            if ui.input(|input| input.modifiers.shift) {
                state.toggle_selected(one.id);
            } else {
                state.select([one.id]);
            }
        }
        let is_marked = hovered || response.hovered() || state.selection().contains(one.id);
        let color = if is_marked { colors.selection } else { colors.text };
        let has_arrow = one.to_pin.is_none();
        // A line is seen as much as its two ends.
        let presence = state.stage.presence(one.from).min(state.stage.presence(one.to));
        let color = color.gamma_multiply(presence);
        paint_line(ui.painter(), &state.camera, &route, color, 1.0, has_arrow);
        forks.add(&one, &route, color);
        if response.has_focus() {
            focused = Some(response);
        }
    }
    forks.paint(ui.painter(), &state.camera);
    focused
}

/// The line with round corners and an arrow at the end.
pub fn paint_route(painter: &Painter, camera: &Camera, route: &[Pos2], color: Color32) {
    paint_line(painter, camera, route, color, 1.0, true);
}

/// The same, that many times thicker. The lines of a circuit have no arrow.
pub fn paint_line(
    painter: &Painter,
    camera: &Camera,
    route: &[Pos2],
    color: Color32,
    thick: f32,
    has_arrow: bool,
) {
    let stroke = Stroke::new(YuragiCanvas::CONNECTOR * camera.zoom().max(0.5) * thick, color);
    let points: Vec<Pos2> = route.iter().map(|point| camera.to_screen(*point)).collect();
    let [.., before, end] = points.as_slice() else { return };
    let arrow = YuragiCanvas::ARROW * camera.zoom();
    let way = (*end - *before).normalized();
    let base = *end - way * arrow;

    if camera.zoom() < YuragiCanvas::FAR {
        // The round corners would not be seen.
        painter.line(points, stroke);
        return;
    }

    let mut start = points[0];
    for turn in points.windows(3) {
        let radius = (YuragiCanvas::CONNECTOR_CORNER * camera.zoom())
            .min(turn[0].distance(turn[1]) / 2.0)
            .min(turn[1].distance(turn[2]) / 2.0);
        let enter = turn[1] - (turn[1] - turn[0]).normalized() * radius;
        let leave = turn[1] + (turn[2] - turn[1]).normalized() * radius;
        painter.line_segment([start, enter], stroke);
        painter.add(QuadraticBezierShape::from_points_stroke(
            [enter, turn[1], leave],
            false,
            Color32::TRANSPARENT,
            stroke,
        ));
        start = leave;
    }
    if !has_arrow {
        painter.line_segment([start, *end], stroke);
        return;
    }
    painter.line_segment([start, base], stroke);
    let wing = way.rot90() * arrow / 2.0;
    painter.add(Drawing::convex_polygon(vec![*end, base + wing, base - wing], color, Stroke::NONE));
}
