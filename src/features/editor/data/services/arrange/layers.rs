//! The layers of a graph that goes to one side: who is in each one, and in
//! what order.

use super::Graph;

/// A graph in layers. After the things there are the knees: the places where
/// a long link goes through a layer.
pub(super) struct Layers {
    pub rows: Vec<Vec<usize>>,
    /// Between neighbour layers, from the first to the last.
    pub links: Vec<(usize, usize)>,
    pub count: usize,
}

const SWEEPS: usize = 12;
/// With more knees than these, the long links do without them.
const MOST_KNEES: usize = 4000;

impl Layers {
    pub fn of(graph: &Graph) -> Self {
        let count = graph.sizes.len();
        let links = without_cycles(count, &graph.links);
        let mut layer = layers(count, &links);
        let mut rows: Vec<Vec<usize>> = Vec::new();
        for (thing, row) in layer.iter().enumerate() {
            if rows.len() <= *row {
                rows.resize(row + 1, Vec::new());
            }
            rows[*row].push(thing);
        }
        let mut short = Vec::new();
        let mut last = count;
        for (from, to) in links {
            let mut before = from;
            for row in rows.iter_mut().take(layer[to]).skip(layer[from] + 1) {
                if last >= count + MOST_KNEES {
                    break;
                }
                row.push(last);
                short.push((before, last));
                before = last;
                last += 1;
            }
            short.push((before, to));
        }
        layer.clear();
        let mut layers = Self { rows, links: short, count: last };
        layers.untangle();
        layers
    }

    /// Each one near the middle of its neighbours, over and over, and the
    /// order with the fewest crossings stays.
    fn untangle(&mut self) {
        let (mut above, mut below) = (vec![Vec::new(); self.count], vec![Vec::new(); self.count]);
        for (from, to) in &self.links {
            below[*from].push(*to);
            above[*to].push(*from);
        }
        let mut place = vec![0.0_f32; self.count];
        let put = |rows: &[Vec<usize>], place: &mut Vec<f32>| {
            for row in rows {
                for (index, one) in row.iter().enumerate() {
                    place[*one] = index as f32;
                }
            }
        };
        put(&self.rows, &mut place);
        let mut best = (self.crossings(&place), self.rows.clone());
        for sweep in 0..SWEEPS {
            let is_down = sweep % 2 == 0;
            let near = if is_down { &above } else { &below };
            let order: Vec<usize> = if is_down {
                (0..self.rows.len()).collect()
            } else {
                (0..self.rows.len()).rev().collect()
            };
            for row in order {
                let middle = |one: &usize| {
                    let near = &near[*one];
                    if near.is_empty() {
                        return place[*one];
                    }
                    near.iter().map(|other| place[*other]).sum::<f32>() / near.len() as f32
                };
                let mut keyed: Vec<_> =
                    self.rows[row].iter().map(|one| (middle(one), *one)).collect();
                keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
                self.rows[row] = keyed.into_iter().map(|(_, one)| one).collect();
                for (index, one) in self.rows[row].iter().enumerate() {
                    place[*one] = index as f32;
                }
            }
            let crossings = self.crossings(&place);
            if crossings < best.0 {
                best = (crossings, self.rows.clone());
            }
            if crossings == 0 {
                break;
            }
        }
        self.rows = best.1;
    }

    /// How many links cross another one.
    fn crossings(&self, place: &[f32]) -> usize {
        let mut layer = vec![0; self.count];
        for (index, row) in self.rows.iter().enumerate() {
            for one in row {
                layer[*one] = index;
            }
        }
        let mut by_layer = vec![Vec::new(); self.rows.len()];
        for (from, to) in &self.links {
            by_layer[layer[*from]].push((place[*from], place[*to]));
        }
        let crossed = |links: &Vec<(f32, f32)>| {
            let mut links = links.clone();
            links.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            // Too many to compare: about how tangled it is does the work.
            let step = links.len() / MOST_COMPARED + 1;
            let links: Vec<_> = links.into_iter().step_by(step).collect();
            let pairs = links.iter().enumerate();
            pairs
                .map(|(index, a)| links[index + 1..].iter().filter(|b| b.1 < a.1).count())
                .sum::<usize>()
        };
        by_layer.iter().map(crossed).sum::<usize>()
    }
}

const MOST_COMPARED: usize = 400;

/// The same links, with the ones that go back turned around.
fn without_cycles(count: usize, links: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut out = vec![Vec::new(); count];
    for (index, (from, _)) in links.iter().enumerate() {
        out[*from].push(index);
    }
    let mut has_parent = vec![false; count];
    for (_, to) in links {
        has_parent[*to] = true;
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Seen {
        No,
        Open,
        Done,
    }
    let mut seen = vec![Seen::No; count];
    let mut turned = vec![false; links.len()];
    // First the ones that nobody goes to: from there everything goes ahead.
    let roots = (0..count).filter(|one| !has_parent[*one]).chain(0..count);
    for root in roots {
        if seen[root] != Seen::No {
            continue;
        }
        seen[root] = Seen::Open;
        // Without calling itself, or a long chain would be too much.
        let mut path = vec![(root, 0)];
        while let Some((one, next)) = path.last_mut() {
            let Some(link) = out[*one].get(*next) else {
                seen[*one] = Seen::Done;
                path.pop();
                continue;
            };
            *next += 1;
            let to = links[*link].1;
            match seen[to] {
                Seen::No => {
                    seen[to] = Seen::Open;
                    path.push((to, 0));
                }
                Seen::Open => turned[*link] = true,
                Seen::Done => {}
            }
        }
    }
    let links = links.iter().zip(turned);
    links.map(|((from, to), turned)| if turned { (*to, *from) } else { (*from, *to) }).collect()
}

/// The layer of each one: right after the last of the ones that go to it.
fn layers(count: usize, links: &[(usize, usize)]) -> Vec<usize> {
    let mut waits = vec![0; count];
    let mut out = vec![Vec::new(); count];
    for (from, to) in links {
        waits[*to] += 1;
        out[*from].push(*to);
    }
    let mut layer = vec![0; count];
    let mut ready: Vec<usize> = (0..count).filter(|one| waits[*one] == 0).collect();
    while let Some(one) = ready.pop() {
        for to in &out[one] {
            layer[*to] = layer[*to].max(layer[one] + 1);
            waits[*to] -= 1;
            if waits[*to] == 0 {
                ready.push(*to);
            }
        }
    }
    layer
}
