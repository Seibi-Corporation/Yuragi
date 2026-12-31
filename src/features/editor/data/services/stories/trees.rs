//! A heap that always has the smallest above, and a tree in order.

use super::scene::{Line, Link, Mood, Scene, Token};

/// Where a node goes: how deep, and which one of its row.
fn place(depth: u32, column: u32) -> [f32; 2] {
    let wide = 100.0 / 2_f32.powi(depth as i32);
    [(column as f32 + 0.5) * wide, 6.0 + depth as f32 * 12.0]
}

/// The ones of a heap go row by row.
fn heap_place(index: usize) -> [f32; 2] {
    let depth = (index + 1).ilog2();
    place(depth, (index + 1 - 2_usize.pow(depth)) as u32)
}

pub fn heap(values: &[u8]) -> Vec<Scene> {
    let word = |bar: usize| values[bar].to_string();
    let scene = |held: &[usize], tones: &[(usize, Mood)], out: &[usize], line: Line| {
        let nodes = held.iter().enumerate().map(|(index, bar)| {
            let tone = tones.iter().find(|(one, _)| *one == index).map(|(_, tone)| *tone);
            Token::round(*bar as u32, values[*bar], heap_place(index))
                .tone(tone.unwrap_or_default())
        });
        let gone = out.iter().enumerate().map(|(turn, bar)| {
            let place = [6.0 + turn as f32 * 8.0, 55.0];
            Token::new(*bar as u32, values[*bar], place, [7.0, 7.0]).tone(Mood::Done)
        });
        let links = (1..held.len()).map(|index| {
            let (from, to) = (held[(index - 1) / 2] as u32, held[index] as u32);
            Link { from, to, ..Link::default() }
        });
        Scene { links: links.collect(), tokens: nodes.chain(gone).collect(), line }
    };
    let (mut held, mut out) = (Vec::new(), Vec::new());
    let mut scenes = vec![scene(&held, &[], &out, Line::Start)];
    for bar in 0..values.len() {
        held.push(bar);
        let mut index = held.len() - 1;
        scenes.push(scene(&held, &[(index, Mood::Pick)], &out, Line::Enters(word(bar))));
        while index > 0 && values[held[index]] < values[held[(index - 1) / 2]] {
            let above = (index - 1) / 2;
            let line = Line::Swap(word(held[index]), word(held[above]));
            held.swap(index, above);
            scenes.push(scene(&held, &[(above, Mood::Pick), (index, Mood::Move)], &out, line));
            index = above;
        }
    }
    while !held.is_empty() {
        let bar = held.swap_remove(0);
        out.push(bar);
        scenes.push(scene(&held, &[(0, Mood::Pick)], &out, Line::Least(word(bar))));
        let mut index = 0;
        loop {
            let below = [index * 2 + 1, index * 2 + 2];
            let below = below.into_iter().filter(|one| *one < held.len());
            let Some(least) = below.min_by_key(|one| values[held[*one]]) else { break };
            if values[held[least]] >= values[held[index]] {
                break;
            }
            let line = Line::Swap(word(held[index]), word(held[least]));
            held.swap(index, least);
            scenes.push(scene(&held, &[(least, Mood::Pick), (index, Mood::Move)], &out, line));
            index = least;
        }
    }
    scenes.push(scene(&held, &[], &out, Line::Sorted));
    scenes
}

/// A node of the tree: the ones below it, by their place in the list.
struct Node {
    value: u8,
    below: [Option<usize>; 2],
    depth: u32,
    column: u32,
}

/// Below this, a row has no room.
const DEEPEST: u32 = 4;

pub fn tree(values: &[u8], target: u8) -> Vec<Scene> {
    let mut nodes: Vec<Node> = Vec::new();
    let mut scenes = vec![tree_scene(&nodes, &[], None, Line::Start)];
    for value in values {
        let (mut depth, mut column, mut at) = (0, 0, None);
        let mut now = (!nodes.is_empty()).then_some(0);
        while let Some(index) = now {
            let node = &nodes[index];
            let is_right = value > &node.value;
            let line = if is_right { Line::GoRight } else { Line::GoLeft };
            let coming = Some((*value, place(node.depth, node.column)));
            let line = line(node.value.to_string());
            scenes.push(tree_scene(&nodes, &[(index, Mood::Look)], coming, line));
            depth = node.depth + 1;
            column = node.column * 2 + u32::from(is_right);
            at = Some((index, usize::from(is_right)));
            now = node.below[usize::from(is_right)];
        }
        // The same number again, or one too deep, stays out.
        if depth > DEEPEST || nodes.iter().any(|node| node.value == *value) {
            continue;
        }
        let new = nodes.len();
        nodes.push(Node { value: *value, below: [None; 2], depth, column });
        if let Some((above, side)) = at {
            nodes[above].below[side] = Some(new);
        }
        let line = Line::PutIn(value.to_string());
        scenes.push(tree_scene(&nodes, &[(new, Mood::Done)], None, line));
    }
    let word = target.to_string();
    let mut now = (!nodes.is_empty()).then_some(0);
    while let Some(index) = now {
        let value = nodes[index].value;
        if value == target {
            scenes.push(tree_scene(&nodes, &[(index, Mood::Done)], None, Line::Found(word)));
            return scenes;
        }
        let is_right = target > value;
        let line = if is_right { Line::GoRight } else { Line::GoLeft };
        let coming = Some((target, place(nodes[index].depth, nodes[index].column)));
        let line = line(value.to_string());
        scenes.push(tree_scene(&nodes, &[(index, Mood::Look)], coming, line));
        now = nodes[index].below[usize::from(is_right)];
    }
    scenes.push(tree_scene(&nodes, &[], None, Line::NotFound(word)));
    scenes
}

/// The one that goes down is beside the node that it looks at.
fn tree_scene(
    nodes: &[Node],
    tones: &[(usize, Mood)],
    coming: Option<(u8, [f32; 2])>,
    line: Line,
) -> Scene {
    let tokens = nodes.iter().enumerate().map(|(index, node)| {
        let tone = tones.iter().find(|(one, _)| *one == index).map(|(_, tone)| *tone);
        let side = if node.depth > 3 { 6.0 } else { 9.0 };
        let token = Token::round(index as u32, node.value, place(node.depth, node.column));
        Token { size: [side; 2], ..token }.tone(tone.unwrap_or_default())
    });
    let coming = coming.map(|(value, [x, y])| {
        // The lowest rows have no room beside: there it waits above.
        let is_low = y > 40.0;
        let x = if x > 80.0 { x - 11.0 } else { x + 11.0 };
        let place = if is_low { [8.0, 6.0] } else { [x, y] };
        Token::new(100, value, place, [8.0, 7.0]).tone(Mood::Pick)
    });
    let links = nodes.iter().enumerate().flat_map(|(from, node)| {
        let below = node.below.into_iter().flatten();
        below.map(move |to| Link { from: from as u32, to: to as u32, ..Link::default() })
    });
    Scene { links: links.collect(), tokens: tokens.chain(coming).collect(), line }
}
