//! A map of places, and how somebody goes through it.

use super::scene::{Line, Link, Mood, Scene, Token};

const NAMES: [&str; 7] = ["a", "b", "c", "d", "e", "f", "g"];
const PLACES: [[f32; 2]; 7] = [
    [10.0, 24.0],
    [32.0, 8.0],
    [32.0, 38.0],
    [56.0, 8.0],
    [56.0, 38.0],
    [78.0, 23.0],
    [93.0, 38.0],
];
/// The ways between two places, and what each one costs.
const WAYS: [(usize, usize, u8); 9] = [
    (0, 1, 4),
    (0, 2, 2),
    (1, 2, 1),
    (1, 3, 5),
    (2, 4, 9),
    (3, 4, 2),
    (3, 5, 6),
    (4, 5, 3),
    (5, 6, 1),
];
/// The ones that wait are in a row below.
const WAITING: u32 = 100;
const ROW: f32 = 55.0;

fn name(place: usize) -> String {
    NAMES[place].to_uppercase()
}

fn beside(place: usize) -> impl Iterator<Item = (usize, u8)> {
    WAYS.into_iter().filter_map(move |(one, other, cost)| {
        if one == place { Some((other, cost)) } else { (other == place).then_some((one, cost)) }
    })
}

fn scene(
    tones: [Mood; 7],
    has_costs: bool,
    used: &[(usize, usize)],
    row: &[(u32, String)],
    line: Line,
) -> Scene {
    let nodes = (0..7)
        .map(|place| Token::round(place as u32, name(place), PLACES[place]).tone(tones[place]));
    let wide = (96.0 / row.len().max(1) as f32).min(13.0);
    let waiting = row.iter().enumerate().map(|(turn, (key, words))| {
        let place = [3.0 + (turn as f32 + 0.5) * wide, ROW];
        Token::new(WAITING + key, words, place, [wide - 1.5, 8.0]).tone(Mood::Look)
    });
    let links = WAYS.into_iter().map(|(from, to, cost)| {
        let is_used = used.contains(&(from, to)) || used.contains(&(to, from));
        let tone = if is_used { Mood::Done } else { Mood::Rest };
        let cost = if has_costs { cost } else { 0 };
        Link { from: from as u32, to: to as u32, tone, has_head: false, cost }
    });
    Scene { links: links.collect(), tokens: nodes.chain(waiting).collect(), line }
}

/// Near first, or as far as it goes first.
pub fn walk(is_deep: bool) -> Vec<Scene> {
    let mut tones = [Mood::Rest; 7];
    let row = |waiting: &[(usize, Option<usize>)]| -> Vec<_> {
        waiting.iter().map(|(place, _)| (*place as u32, name(*place))).collect()
    };
    let mut waiting = vec![(0, None)];
    let mut used = Vec::new();
    let mut scenes = vec![scene(tones, false, &used, &row(&waiting), Line::Start)];
    while !waiting.is_empty() {
        let (place, from) =
            if is_deep { waiting.remove(waiting.len() - 1) } else { waiting.remove(0) };
        waiting.retain(|(other, _)| *other != place);
        used.extend(from.map(|from| (from, place)));
        tones[place] = Mood::Move;
        let line = Line::Visit(name(place));
        scenes.push(scene(tones, false, &used, &row(&waiting), line));
        tones[place] = Mood::Done;
        let mut next: Vec<_> = beside(place)
            .map(|(other, _)| other)
            .filter(|other| tones[*other] != Mood::Done)
            .filter(|other| is_deep || waiting.iter().all(|(one, _)| one != other))
            .collect();
        next.sort_unstable();
        if is_deep {
            // The last one that comes is the first that goes.
            next.reverse();
            waiting.retain(|(other, _)| !next.contains(other));
        }
        if next.is_empty() {
            continue;
        }
        for other in next {
            tones[other] = Mood::Look;
            waiting.push((other, Some(place)));
        }
        let words: Vec<_> = waiting.iter().map(|(place, _)| name(*place)).collect();
        let words = words.join(", ");
        scenes.push(scene(tones, false, &used, &row(&waiting), Line::Waits(words)));
    }
    scenes.push(scene(tones, false, &used, &[], Line::AllSeen));
    scenes
}

/// The cheapest way from the first place to the last one.
pub fn shortest() -> Vec<Scene> {
    let mut costs: [Option<u8>; 7] = [None; 7];
    costs[0] = Some(0);
    let mut from: [usize; 7] = [0; 7];
    let mut tones = [Mood::Rest; 7];
    let table = |costs: &[Option<u8>; 7]| -> Vec<_> {
        let known = costs.iter().enumerate().filter_map(|(place, cost)| {
            Some((place as u32, format!("{} {}", name(place), (*cost)?)))
        });
        known.collect()
    };
    let mut scenes = vec![scene(tones, true, &[], &table(&costs), Line::Start)];
    let is_open = |tones: &[Mood; 7], place: usize| tones[place] != Mood::Done;
    loop {
        let open = (0..7).filter(|place| is_open(&tones, *place));
        let known = open.filter_map(|place| Some((costs[place]?, place)));
        let Some((cost, place)) = known.min() else { break };
        tones[place] = Mood::Move;
        let line = Line::Visit(name(place));
        scenes.push(scene(tones, true, &[], &table(&costs), line));
        tones[place] = Mood::Done;
        for (other, more) in beside(place).filter(|(other, _)| is_open(&tones, *other)) {
            let new = cost + more;
            if costs[other].is_none_or(|was| new < was) {
                costs[other] = Some(new);
                from[other] = place;
                let mut now = tones;
                now[other] = Mood::Look;
                let line = Line::Better(name(other), new.to_string());
                scenes.push(scene(now, true, &[(place, other)], &table(&costs), line));
            }
        }
    }
    let (mut place, mut used, mut names) = (6, Vec::new(), vec![name(6)]);
    while place != 0 {
        used.push((from[place], place));
        place = from[place];
        names.insert(0, name(place));
    }
    let on_it = |place: usize| names.contains(&name(place));
    let tones = std::array::from_fn(|place| if on_it(place) { Mood::Done } else { Mood::Faint });
    let line = Line::Path(names.join(" → "));
    scenes.push(scene(tones, true, &used, &table(&costs), line));
    scenes
}

/// The cheapest ways that join every place, without going around.
pub fn spanning() -> Vec<Scene> {
    let mut ways = WAYS;
    ways.sort_by_key(|(_, _, cost)| *cost);
    // Each place begins alone, in its own group.
    let mut groups: [usize; 7] = std::array::from_fn(|place| place);
    let mut tones = [Mood::Rest; 7];
    let mut used = Vec::new();
    let mut total = 0;
    let mut scenes = vec![scene(tones, true, &used, &[], Line::Start)];
    for (from, to, cost) in ways {
        let names = (name(from), name(to));
        let row = |total: u8| vec![(0, total.to_string())];
        if groups[from] == groups[to] {
            let mut now = tones;
            (now[from], now[to]) = (Mood::Look, Mood::Look);
            let line = Line::SkipsWay(names.0, names.1);
            scenes.push(scene(now, true, &used, &row(total), line));
            continue;
        }
        let (old, new) = (groups[to], groups[from]);
        for group in groups.iter_mut().filter(|group| **group == old) {
            *group = new;
        }
        total += cost;
        used.push((from, to));
        (tones[from], tones[to]) = (Mood::Done, Mood::Done);
        let line = Line::JoinsWay(names.0, names.1);
        scenes.push(scene(tones, true, &used, &row(total), line));
    }
    scenes.push(scene(tones, true, &used, &[(0, total.to_string())], Line::AllSeen));
    scenes
}
