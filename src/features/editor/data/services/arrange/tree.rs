use egui::Pos2;

use super::{Graph, Toward};
use crate::core::theme::YuragiCanvas;

/// Each thing hangs from the first that reaches it.
pub(super) struct Forest {
    pub children: Vec<Vec<usize>>,
    pub roots: Vec<usize>,
    /// From the roots to the leaves.
    pub order: Vec<usize>,
    pub depth: Vec<usize>,
}

impl Forest {
    pub fn of(graph: &Graph) -> Self {
        let count = graph.sizes.len();
        let mut out = vec![Vec::new(); count];
        let mut has_parent = vec![false; count];
        for (from, to) in &graph.links {
            out[*from].push(*to);
            has_parent[*to] = true;
        }
        let mut forest = Self {
            children: vec![Vec::new(); count],
            roots: Vec::new(),
            order: Vec::new(),
            depth: vec![0; count],
        };
        let mut seen = vec![false; count];
        // In a circle nobody is the first: any of them is.
        for root in (0..count).filter(|one| !has_parent[*one]).chain(0..count) {
            if std::mem::replace(&mut seen[root], true) {
                continue;
            }
            forest.roots.push(root);
            let mut next = forest.order.len();
            forest.order.push(root);
            while let Some(one) = forest.order.get(next).copied() {
                next += 1;
                for to in &out[one] {
                    if !std::mem::replace(&mut seen[*to], true) {
                        forest.children[one].push(*to);
                        forest.depth[*to] = forest.depth[one] + 1;
                        forest.order.push(*to);
                    }
                }
            }
        }
        forest
    }
}

pub(super) fn centers(graph: &Graph, toward: Toward) -> Vec<Pos2> {
    let forest = Forest::of(graph);
    let count = graph.sizes.len();
    let is_sideways = toward.is_sideways();
    let across = |one: usize| if is_sideways { graph.sizes[one].y } else { graph.sizes[one].x };
    let along = |one: usize| if is_sideways { graph.sizes[one].x } else { graph.sizes[one].y };
    let gap = YuragiCanvas::ARRANGE_BESIDE / 2.0;
    // How much room each one needs with all that hangs from it.
    let mut room = vec![0.0_f32; count];
    for one in forest.order.iter().rev() {
        let children = &forest.children[*one];
        let below: f32 = children.iter().map(|child| room[*child]).sum();
        room[*one] = below.max(across(*one) + gap);
    }
    let rows = forest.depth.iter().max().map_or(0, |deepest| deepest + 1);
    let mut tall = vec![0.0_f32; rows];
    for one in 0..count {
        tall[forest.depth[one]] = tall[forest.depth[one]].max(along(one));
    }
    let mut tops = vec![0.0_f32; rows];
    for row in 1..rows {
        tops[row] = tops[row - 1] + tall[row - 1] + graph.along;
    }
    let mut start = vec![0.0_f32; count];
    let mut left = 0.0;
    for root in &forest.roots {
        start[*root] = left;
        left += room[*root] + gap;
    }
    let mut x = vec![0.0_f32; count];
    for one in &forest.order {
        let children = &forest.children[*one];
        let below: f32 = children.iter().map(|child| room[*child]).sum();
        let mut left = start[*one] + (room[*one] - below) / 2.0;
        for child in children {
            start[*child] = left;
            left += room[*child];
        }
        x[*one] = start[*one] + room[*one] / 2.0;
    }
    // A parent goes in the middle of its children, and not of their room.
    for one in forest.order.iter().rev() {
        let children = &forest.children[*one];
        if let (Some(first), Some(last)) = (children.first(), children.last()) {
            x[*one] = f32::midpoint(x[*first], x[*last]);
        }
    }
    let place = |one: usize| {
        let row = forest.depth[one];
        // They start together, as the lines of a list.
        let y =
            if is_sideways { tops[row] + along(one) / 2.0 } else { tops[row] + tall[row] / 2.0 };
        toward.turn(Pos2::new(x[one], y))
    };
    (0..count).map(place).collect()
}
