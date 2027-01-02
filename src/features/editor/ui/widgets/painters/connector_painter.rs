use egui::{
    Align2, Color32, Painter, Pos2, Shape as Drawing, Stroke, Vec2, epaint::CircleShape, vec2,
};

use super::super::super::super::data::models::{Connector, LineStyle, Tip};
use super::super::super::super::data::services::{ConnectorRoute, LinePath};
use super::super::super::state::Camera;
use super::hand_painter::HandPainter;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiHand, YuragiSpacing, YuragiTheme, YuragiTypography,
};

/// Draws connectors: their line, what their ends have, and their words.
pub struct ConnectorPainter<'a> {
    pub painter: &'a Painter,
    pub camera: &'a Camera,
    pub color: Color32,
}

/// Its own color, or the one of the lines of a theme.
pub fn line_color(one: &Connector, theme: YuragiTheme) -> Color32 {
    let own = one.look.color.map(|swatch| swatch.colors(theme).outline);
    own.unwrap_or_else(|| YuragiColors::for_theme(theme).text)
}

/// The line with an arrow at the end.
pub fn paint_route(painter: &Painter, camera: &Camera, route: &[Pos2], color: Color32) {
    let tips = [Tip::None, Tip::Arrow];
    ConnectorPainter { painter, camera, color }.line(route, tips, LineStyle::Solid, 1.0);
}

/// A line of a circuit, that many times thicker.
pub fn paint_line(
    painter: &Painter,
    camera: &Camera,
    route: &[Pos2],
    color: Color32,
    thick: f32,
    has_arrow: bool,
) {
    let tips = [Tip::None, if has_arrow { Tip::Arrow } else { Tip::None }];
    ConnectorPainter { painter, camera, color }.line(route, tips, LineStyle::Solid, thick);
}

impl ConnectorPainter<'_> {
    pub fn show(&self, one: &Connector, route: &[Pos2]) {
        self.seeded(one.id.0, route, one.tips(), one.look.line, 1.0);
        self.words(one, route);
    }

    /// The same while it draws itself, from 0 to 1.
    pub fn show_drawn(&self, one: &Connector, route: &[Pos2], done: f32) {
        if done >= 1.0 {
            self.show(one, route);
            return;
        }
        let long: f32 = route.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        let backwards: Vec<_> = route.iter().rev().copied().collect();
        let mut path = LinePath::cut(&backwards, long * (1.0 - done));
        path.reverse();
        self.seeded(one.id.0, &path, one.tips(), one.look.line, 1.0);
    }

    fn line(&self, route: &[Pos2], tips: [Tip; 2], style: LineStyle, thick: f32) {
        self.seeded(0, route, tips, style, thick);
    }

    /// `seed` is its own number, so that two of them do not tremble together.
    fn seeded(&self, seed: u32, route: &[Pos2], tips: [Tip; 2], style: LineStyle, thick: f32) {
        let hand = HandPainter { seed, zoom: self.camera.zoom() };
        hand.over(self.painter, || self.straight(route, tips, style, thick));
    }

    fn straight(&self, route: &[Pos2], tips: [Tip; 2], style: LineStyle, thick: f32) {
        let zoom = self.camera.zoom();
        let thick = if style == LineStyle::Thick { YuragiCanvas::LINE_THICK } else { thick };
        let stroke = Stroke::new(YuragiCanvas::CONNECTOR * zoom.max(0.5) * thick, self.color);
        let points: Vec<Pos2> = route.iter().map(|point| self.camera.to_screen(*point)).collect();
        if points.len() < 2 {
            return;
        }
        if zoom < YuragiCanvas::FAR {
            // The round corners and the ends would not be seen.
            self.painter.line(points, stroke);
            return;
        }
        let ends = [(points[0], points[1]), (points[points.len() - 1], points[points.len() - 2])];
        let mut path = LinePath::rounded(&points, YuragiCanvas::CONNECTOR_CORNER * zoom);
        for (tip, _) in tips.iter().zip(&ends) {
            // The line ends where the drawing of its end starts.
            path = LinePath::cut(&path, room(*tip) * YuragiCanvas::ARROW * zoom);
            path.reverse();
        }
        let dashes = match style {
            LineStyle::Solid | LineStyle::Thick => None,
            LineStyle::Dashed => Some(YuragiCanvas::DASH),
            LineStyle::Dotted => Some(YuragiCanvas::DOTS),
        };
        if let Some([dash, gap]) = dashes {
            self.painter.extend(Drawing::dashed_line(&path, stroke, dash * zoom, gap * zoom));
        } else {
            self.painter.line(path, stroke);
        }
        for (tip, (end, before)) in tips.into_iter().zip(ends) {
            self.tip(tip, end, (end - before).normalized(), stroke);
        }
    }

    /// What an end has. `way` goes to the shape.
    fn tip(&self, tip: Tip, end: Pos2, way: Vec2, stroke: Stroke) {
        let size = YuragiCanvas::ARROW * self.camera.zoom();
        let wing = way.rot90() * size / 2.0;
        let back = |sizes: f32| end - way * size * sizes;
        let background = YuragiColors::of(self.painter.ctx()).background;
        let shape = |points: Vec<Pos2>, fill: Color32| {
            let line = if fill == self.color { Stroke::NONE } else { stroke };
            self.painter.add(Drawing::convex_polygon(points, fill, line));
        };
        let line = |from: Pos2, to: Pos2| {
            self.painter.line_segment([from, to], stroke);
        };
        let bar = |sizes: f32| line(back(sizes) + wing, back(sizes) - wing);
        let ring = |sizes: f32| {
            let radius = size / f32::from(3_u8);
            self.painter.add(CircleShape { center: back(sizes), radius, fill: background, stroke });
        };
        let foot = || {
            for side in [wing, -wing, Vec2::ZERO] {
                line(back(1.0), end + side);
            }
        };
        let empty = YuragiCanvas::TIP_EMPTY;
        match tip {
            Tip::None => {}
            Tip::Arrow => shape(vec![end, back(1.0) + wing, back(1.0) - wing], self.color),
            Tip::Open => {
                line(end, back(1.0) + wing);
                line(end, back(1.0) - wing);
            }
            Tip::Triangle => {
                let wing = wing * empty;
                shape(vec![end, back(empty) + wing, back(empty) - wing], background);
            }
            Tip::Diamond | Tip::FilledDiamond => {
                let fill = if tip == Tip::Diamond { background } else { self.color };
                shape(vec![end, back(1.0) + wing, back(2.0), back(1.0) - wing], fill);
            }
            Tip::Circle => ring(1.0 / f32::from(3_u8)),
            Tip::Cross => {
                let center = back(1.0);
                for lean in [way * size / 2.0, -way * size / 2.0] {
                    line(center + wing + lean, center - wing - lean);
                }
            }
            Tip::One => {
                bar(1.0);
                bar(empty);
            }
            Tip::Many => foot(),
            Tip::OneOrMany => {
                foot();
                bar(empty);
            }
            Tip::ZeroOrOne => {
                bar(1.0 / 2.0);
                ring(empty);
            }
            Tip::ZeroOrMany => {
                foot();
                ring(empty);
            }
        }
    }

    fn words(&self, one: &Connector, route: &[Pos2]) {
        let zoom = self.camera.zoom();
        let mut font = YuragiHand::font(self.painter.ctx(), YuragiTypography::CAPTION.font());
        font.size *= zoom;
        let look = &one.look;
        let has_words = [&look.words, &look.start_words, &look.end_words];
        if font.size < YuragiCanvas::TEXT_VISIBLE || has_words.iter().all(|one| one.is_empty()) {
            return;
        }
        let background = YuragiColors::of(self.painter.ctx()).background;
        let write = |place: Pos2, anchor: Align2, words: &str| {
            let galley = self.painter.layout_no_wrap(words.to_owned(), font.clone(), self.color);
            let place = anchor.anchor_size(place, galley.size());
            let edge = YuragiSpacing::GAP_4 * zoom;
            self.painter.rect_filled(place.expand2(vec2(edge, 0.0)), edge, background);
            self.painter.galley(place.min, galley, self.color);
        };
        if let Some(middle) = ConnectorRoute::middle(route).filter(|_| !look.words.is_empty()) {
            // The turn of who talks to itself is small: its words go beside it.
            let is_own = one.from == one.to && one.from_pin.is_some();
            let (away, anchor) = if is_own {
                (YuragiCanvas::STUB / 2.0, Align2::LEFT_CENTER)
            } else {
                (0.0, Align2::CENTER_CENTER)
            };
            write(self.camera.to_screen(middle + vec2(away, 0.0)), anchor, &look.words);
        }
        let [Some(first), Some(last)] = [route.first(), route.last()] else { return };
        let (Some(second), Some(before)) = (route.get(1), route.iter().rev().nth(1)) else {
            return;
        };
        for (end, next, words) in
            [(first, second, &look.start_words), (last, before, &look.end_words)]
        {
            if words.is_empty() {
                continue;
            }
            let way = (*next - *end).normalized();
            let place = *end + way * YuragiCanvas::STUB + LinePath::beside(way) * WORDS_AWAY;
            write(self.camera.to_screen(place), Align2::CENTER_CENTER, words);
        }
    }
}

/// How far the words of an end are from the line.
const WORDS_AWAY: f32 = YuragiCanvas::TEXT_MARGIN;

/// How much of the line an end takes, in arrows.
fn room(tip: Tip) -> f32 {
    match tip {
        Tip::Arrow => 1.0,
        Tip::Triangle => YuragiCanvas::TIP_EMPTY,
        Tip::Diamond | Tip::FilledDiamond => 2.0,
        Tip::Circle => 1.0 / 2.0,
        _ => 0.0,
    }
}
