use std::collections::HashMap;

use egui::{Color32, Painter, Pos2};

use super::super::super::super::data::models::{Connector, ObjectId};
use super::super::super::super::data::services::{ConnectorRoute, Fork};
use super::super::super::state::Camera;
use super::signal_painter::tag;
use crate::core::theme::YuragiCanvas;

/// The dots where a line of a circuit goes to two places. Without one, two
/// lines that cross would look the same as two that are joined.
#[derive(Default)]
pub struct ForkPainter {
    routes: HashMap<(ObjectId, Option<u32>), Vec<Vec<Pos2>>>,
    dots: Vec<(Pos2, Color32)>,
    tags: Vec<(Pos2, String, Color32)>,
}

/// Enough to find where a line leaves the others.
const MOST_COMPARED: usize = 32;

impl ForkPainter {
    pub fn add(&mut self, one: &Connector, route: &[Pos2], color: Color32) {
        if one.from_pin.is_none() && one.to_pin.is_none() {
            return;
        }
        let back: Vec<_> = route.iter().rev().copied().collect();
        for (end, route) in
            [((one.from, one.from_pin), route.to_vec()), ((one.to, one.to_pin), back)]
        {
            let others = self.routes.entry(end).or_default();
            let near = others.iter().rev().take(MOST_COMPARED);
            // The farthest one is where it leaves the last of the others.
            let forks = near.filter_map(|other| Fork::of(other, &route));
            let far = |point: &Pos2| point.distance(route[0]);
            let last = forks.max_by(|a, b| far(a).total_cmp(&far(b)));
            self.dots.extend(last.map(|place| (place, color)));
            others.push(route);
        }
    }

    /// The number of a line, once for all its ways.
    pub fn tell(&mut self, one: &Connector, route: &[Pos2], words: String, color: Color32) {
        let is_first = !self.routes.contains_key(&(one.from, one.from_pin));
        if let Some(middle) = ConnectorRoute::middle(route).filter(|_| is_first) {
            self.tags.push((middle, words, color));
        }
    }

    pub fn paint(self, painter: &Painter, camera: &Camera) {
        if camera.zoom() < YuragiCanvas::FAR {
            return;
        }
        for (place, color) in self.dots {
            painter.circle_filled(
                camera.to_screen(place),
                YuragiCanvas::FORK * camera.zoom(),
                color,
            );
        }
        for (place, words, color) in self.tags {
            tag(painter, camera, place, &words, color);
        }
    }
}
