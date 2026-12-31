use egui::Pos2;

use super::layers::Layers;
use super::{Graph, Toward};
use crate::core::theme::YuragiCanvas;

/// How many times each one is taken near its neighbours.
const PASSES: usize = 24;

pub(super) fn centers(graph: &Graph, toward: Toward) -> Vec<Pos2> {
    let count = graph.sizes.len();
    let layers = Layers::of(graph);
    // As if it always went down: across, and along.
    let across = |one: usize| match graph.sizes.get(one) {
        Some(size) if toward.is_sideways() => size.y,
        Some(size) => size.x,
        None => 0.0,
    };
    let along = |one: usize| match graph.sizes.get(one) {
        Some(size) if toward.is_sideways() => size.x,
        Some(size) => size.y,
        None => 0.0,
    };
    let apart = |a: usize, b: usize| (across(a) + across(b)) / 2.0 + YuragiCanvas::ARRANGE_BESIDE;
    let mut x = vec![0.0_f32; layers.count];
    for row in &layers.rows {
        let mut last: Option<usize> = None;
        for one in row {
            x[*one] = last.map_or(0.0, |last| x[last] + apart(last, *one));
            last = Some(*one);
        }
        let middle = last.map_or(0.0, |last| x[last] / 2.0);
        for one in row {
            x[*one] -= middle;
        }
    }
    let mut near = vec![Vec::new(); layers.count];
    for (from, to) in &layers.links {
        near[*from].push(*to);
        near[*to].push(*from);
    }
    for pass in 0..PASSES {
        let rows: Box<dyn Iterator<Item = &Vec<usize>>> = if pass % 2 == 0 {
            Box::new(layers.rows.iter())
        } else {
            Box::new(layers.rows.iter().rev())
        };
        for row in rows {
            let wish = |one: usize| {
                let near = &near[one];
                if near.is_empty() {
                    return x[one];
                }
                near.iter().map(|other| x[*other]).sum::<f32>() / near.len() as f32
            };
            let wishes: Vec<f32> = row.iter().map(|one| wish(*one)).collect();
            for (one, place) in row.iter().zip(spread(row, &wishes, apart)) {
                x[*one] = place;
            }
        }
    }
    let mut centers = vec![Pos2::ZERO; count];
    let mut top = 0.0;
    for row in &layers.rows {
        let tall = row.iter().map(|one| along(*one)).fold(0.0, f32::max);
        for one in row.iter().filter(|one| **one < count) {
            centers[*one] = toward.turn(Pos2::new(x[*one], top + tall / 2.0));
        }
        top += tall + graph.along;
    }
    centers
}

/// As near as they can be to what each one wishes, in their order and without
/// touching: the ones that would touch go together to the middle of what they
/// wish.
fn spread(row: &[usize], wishes: &[f32], apart: impl Fn(usize, usize) -> f32) -> Vec<f32> {
    // Each block: where it starts, how much its things wish, and how many.
    struct Block {
        sum: f32,
        count: f32,
        first: usize,
    }
    let mut offsets = vec![0.0_f32; row.len()];
    for index in 1..row.len() {
        offsets[index] = offsets[index - 1] + apart(row[index - 1], row[index]);
    }
    let mut blocks: Vec<Block> = Vec::new();
    for (index, wish) in wishes.iter().enumerate() {
        blocks.push(Block { sum: wish - offsets[index], count: 1.0, first: index });
        while let [.., before, last] = blocks.as_mut_slice() {
            if before.sum / before.count <= last.sum / last.count {
                break;
            }
            before.sum += last.sum;
            before.count += last.count;
            blocks.pop();
        }
    }
    let mut places = vec![0.0; row.len()];
    for (index, block) in blocks.iter().enumerate() {
        let end = blocks.get(index + 1).map_or(row.len(), |next| next.first);
        for place in block.first..end {
            places[place] = block.sum / block.count + offsets[place];
        }
    }
    places
}
