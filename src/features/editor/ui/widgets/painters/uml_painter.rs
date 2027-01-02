use egui::{Painter, Pos2, Rect, Shape as Drawing, Stroke, StrokeKind, pos2, vec2};

use super::super::super::super::data::models::ShapeKind;
use super::super::super::super::data::services::Pools;
use crate::core::theme::{YuragiCanvas, YuragiRadius, YuragiSwatchColors};

/// The figures of UML. The lines between the parts of a class go with its
/// words.
pub fn figure(
    painter: &Painter,
    kind: ShapeKind,
    frame: Rect,
    colors: YuragiSwatchColors,
    stroke: Stroke,
    zoom: f32,
) {
    let line = |points: Vec<Pos2>| {
        painter.line(points, stroke);
    };
    let at = |x: f32, y: f32| frame.min + vec2(x, y) * frame.size();
    match kind {
        ShapeKind::Code => {
            let round = YuragiRadius::CONTROL * zoom;
            painter.rect(frame, round, colors.fill, stroke, StrokeKind::Middle);
        }
        ShapeKind::Class | ShapeKind::Table => {
            painter.rect(frame, 0.0, colors.fill, stroke, StrokeKind::Middle);
        }
        ShapeKind::Actor => {
            let radius = frame.width().min(frame.height() / 2.0) * YuragiCanvas::ACTOR_PARTS[2];
            let center = pos2(frame.center().x, frame.top() + radius);
            painter.circle(center, radius, colors.fill, stroke);
            line(vec![center + vec2(0.0, radius), at(0.5, HIPS)]);
            line(vec![at(0.0, ARMS), at(1.0, ARMS)]);
            line(vec![at(0.0, 1.0), at(0.5, HIPS), at(1.0, 1.0)]);
        }
        ShapeKind::Package => {
            let [wide, high] = YuragiCanvas::PACKAGE_TAB;
            let high = (high * zoom).min(frame.height() / 2.0);
            let tab = Rect::from_min_size(frame.min, vec2(frame.width() * wide, high));
            painter.rect(tab, 0.0, colors.fill, stroke, StrokeKind::Middle);
            // What is inside, with its connectors, is seen through it.
            let body = frame.with_min_y(tab.bottom());
            painter.rect_stroke(body, 0.0, stroke, StrokeKind::Middle);
        }
        ShapeKind::Note => {
            let fold = (YuragiCanvas::NOTE_FOLD * zoom).min(frame.size().min_elem() / 2.0);
            let (top, side) =
                (pos2(frame.right() - fold, frame.top()), pos2(frame.right(), frame.top() + fold));
            let inside = pos2(top.x, side.y);
            let edge = vec![frame.left_top(), top, side, frame.right_bottom(), frame.left_bottom()];
            painter.add(Drawing::convex_polygon(edge, colors.fill, stroke));
            line(vec![top, inside, side]);
        }
        ShapeKind::Start => {
            painter.circle_filled(frame.center(), frame.size().min_elem() / 2.0, colors.outline);
        }
        ShapeKind::Finish => {
            let radius = frame.size().min_elem() / 2.0;
            painter.circle(frame.center(), radius, colors.fill, stroke);
            painter.circle_filled(frame.center(), radius * INSIDE, colors.outline);
        }
        ShapeKind::Lifeline => {
            let ends = [frame.center_top(), frame.center_bottom()];
            let [dash, gap] = YuragiCanvas::DASH.map(|size| size * zoom);
            painter.extend(Drawing::dashed_line(&ends, stroke, dash, gap));
        }
        ShapeKind::Lane | ShapeKind::LaneDown => {
            // As in the diagram, whatever the zoom is.
            let real = Rect::from_min_size(frame.min, frame.size() / zoom);
            let name = Pools::name_of(kind, real);
            let name = Rect::from_min_size(frame.min, name.size() * zoom);
            let body = colors.fill.gamma_multiply(YuragiCanvas::LANE_BODY);
            painter.rect(frame, 0.0, body, stroke, StrokeKind::Middle);
            painter.rect(name, 0.0, colors.fill, stroke, StrokeKind::Middle);
        }
        ShapeKind::Hexagon => {
            let lean = (frame.width() * YuragiCanvas::HEXAGON_LEAN).min(frame.height() / 2.0);
            let lean = vec2(lean, 0.0);
            let edge = vec![
                frame.left_top() + lean,
                frame.right_top() - lean,
                frame.right_center(),
                frame.right_bottom() - lean,
                frame.left_bottom() + lean,
                frame.left_center(),
            ];
            painter.add(Drawing::convex_polygon(edge, colors.fill, stroke));
        }
        _ => {}
    }
}

/// Where the arms and the hips of a person are, from the top.
const ARMS: f32 = YuragiCanvas::ACTOR_PARTS[0];
const HIPS: f32 = YuragiCanvas::ACTOR_PARTS[1];
/// The point inside of the end.
const INSIDE: f32 = YuragiCanvas::STATE_INSIDE;
