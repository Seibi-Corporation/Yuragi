use std::f32::consts::TAU;

use egui::{Pos2, Vec2};

use super::Graph;
use super::tree::Forest;
use crate::core::theme::YuragiCanvas;

/// One beside another around a circle, large enough for all.
pub(super) fn around(graph: &Graph) -> Vec<Pos2> {
    let wide = |size: &Vec2| size.length() + YuragiCanvas::ARRANGE_BESIDE / 2.0;
    let all: f32 = graph.sizes.iter().map(wide).sum();
    let radius = if graph.sizes.len() > 1 { all / TAU } else { 0.0 };
    let mut walked = 0.0;
    let place = |size: &Vec2| {
        let angle = (walked + wide(size) / 2.0) / all * TAU - TAU / f32::from(4_u8);
        walked += wide(size);
        Pos2::ZERO + Vec2::angled(angle) * radius
    };
    graph.sizes.iter().map(place).collect()
}

/// The first one in the middle, and each row in a ring around it. Each branch
/// has as much of the ring as leaves it has.
pub(super) fn radial(graph: &Graph) -> Vec<Pos2> {
    let forest = Forest::of(graph);
    let count = graph.sizes.len();
    let mut leaves = vec![0.0_f32; count];
    for one in forest.order.iter().rev() {
        let below: f32 = forest.children[*one].iter().map(|child| leaves[*child]).sum();
        leaves[*one] = below.max(1.0);
    }
    let all: f32 = forest.roots.iter().map(|root| leaves[*root]).sum::<f32>().max(1.0);
    // With several first ones, they make a ring too.
    let more = usize::from(forest.roots.len() > 1);
    let rows = forest.depth.iter().max().map_or(0, |deepest| deepest + 1 + more);
    let widest = graph.sizes.iter().map(|size| size.length()).fold(0.0, f32::max);
    // Each ring has room for its things, and is apart from the one before.
    let mut crowd = vec![0.0_f32; rows];
    for one in 0..count {
        let need = graph.sizes[one].length() + YuragiCanvas::ARRANGE_BESIDE / 2.0;
        // As if all of the ring had things as narrow as its part.
        let ring = &mut crowd[forest.depth[one] + more];
        *ring = ring.max(need * all / leaves[one] / TAU);
    }
    let mut radius = vec![0.0_f32; rows];
    for row in 1..rows {
        let apart = radius[row - 1] + widest + YuragiCanvas::ARRANGE_BESIDE;
        radius[row] = apart.max(crowd[row]);
    }
    let mut start = vec![0.0_f32; count];
    let mut walked = 0.0;
    for root in &forest.roots {
        start[*root] = walked;
        walked += leaves[*root];
    }
    let mut centers = vec![Pos2::ZERO; count];
    for one in &forest.order {
        let mut walked = start[*one];
        for child in &forest.children[*one] {
            start[*child] = walked;
            walked += leaves[*child];
        }
        let angle = (start[*one] + leaves[*one] / 2.0) / all * TAU - TAU / f32::from(4_u8);
        centers[*one] = Pos2::ZERO + Vec2::angled(angle) * radius[forest.depth[*one] + more];
    }
    centers
}
