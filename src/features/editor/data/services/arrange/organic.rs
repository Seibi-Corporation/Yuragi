use egui::{Pos2, Rect, Vec2};

use super::{Graph, circle};
use crate::core::theme::YuragiCanvas;

/// How many times they push and pull. A large diagram gets fewer.
const STEPS: usize = 300;
const MOST_WORK: usize = 6_000_000;
/// How many times the ones that touch are taken apart.
const APART: usize = 120;

pub(super) fn centers(graph: &Graph) -> Vec<Pos2> {
    let count = graph.sizes.len();
    let mut places = circle::around(graph);
    if count < 2 {
        return places;
    }
    let wide = graph.sizes.iter().map(|size| size.length()).sum::<f32>() / count as f32;
    let rest = wide + YuragiCanvas::ARRANGE_BESIDE;
    let steps = (MOST_WORK / (count * count)).clamp(1, STEPS);
    for step in 0..steps {
        let mut pushes = vec![Vec2::ZERO; count];
        for one in 0..count {
            for other in one + 1..count {
                let away = places[one] - places[other];
                let far = away.length().max(1.0);
                let push = away / far * (rest * rest / far);
                pushes[one] += push;
                pushes[other] -= push;
            }
        }
        for (from, to) in &graph.links {
            let away = places[*from] - places[*to];
            let pull = away * (away.length() / rest);
            pushes[*from] -= pull;
            pushes[*to] += pull;
        }
        // Everything stays around the middle, also what nobody joins.
        let middle = places.iter().fold(Vec2::ZERO, |all, one| all + one.to_vec2()) / count as f32;
        // It gets calmer, until it is still.
        let most = rest * (1.0 - step as f32 / steps as f32);
        for (place, push) in places.iter_mut().zip(pushes) {
            let push = push - (place.to_vec2() - middle) * GRAVITY;
            *place += push.normalized() * push.length().min(most);
        }
    }
    apart(graph, &mut places);
    places
}

/// How much each one goes to the middle.
const GRAVITY: f32 = YuragiCanvas::ARRANGE_GRAVITY;

/// Takes apart the ones that touch, by the shortest way.
fn apart(graph: &Graph, places: &mut [Pos2]) {
    let gap = YuragiCanvas::ARRANGE_BESIDE / 2.0;
    for _ in 0..APART {
        let mut is_done = true;
        for one in 0..places.len() {
            for other in one + 1..places.len() {
                let frame = |index: usize| {
                    Rect::from_center_size(places[index], graph.sizes[index]).expand(gap / 2.0)
                };
                let both = frame(one).intersect(frame(other));
                if !both.is_positive() {
                    continue;
                }
                is_done = false;
                let away = places[one] - places[other];
                let sign = |way: f32| if way < 0.0 { -1.0 } else { 1.0 };
                let step = if both.width() < both.height() {
                    Vec2::new(both.width() * sign(away.x), 0.0)
                } else {
                    Vec2::new(0.0, both.height() * sign(away.y))
                };
                places[one] += step / 2.0;
                places[other] -= step / 2.0;
            }
        }
        if is_done {
            return;
        }
    }
}
