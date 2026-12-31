//! Packets that travel, a small fast memory, and two that share a number.

use super::scene::{Line, Link, Mood, Scene, Token};

/// The computers and the ones in between.
const PLACES: [[f32; 2]; 5] = [[9.0, 30.0], [36.0, 12.0], [36.0, 46.0], [64.0, 30.0], [91.0, 30.0]];
const NAMES: [&str; 5] = ["A", "1", "2", "3", "B"];
const WAYS: [(u32, u32); 6] = [(0, 1), (0, 2), (1, 3), (2, 3), (1, 2), (3, 4)];
/// The way of each packet. The second one goes around, and comes last.
const TRIPS: [&[usize]; 3] = [&[0, 1, 3, 4], &[0, 0, 2, 1, 3, 4], &[0, 0, 0, 2, 3, 4]];

pub fn network() -> Vec<Scene> {
    let scene = |time: usize, line: Line| {
        let nodes = (0..5).map(|index| {
            let tone = if index == 0 || index == 4 { Mood::Pick } else { Mood::Rest };
            let size = [13.0, 11.0];
            Token::new(index as u32, NAMES[index], PLACES[index], size).tone(tone)
        });
        let packets = TRIPS.iter().enumerate().map(|(packet, trip)| {
            let at = trip.get(time).or(trip.last()).copied().unwrap_or_default();
            let is_there = time + 1 >= trip.len();
            let [x, y] = PLACES[at];
            // Beside each other, so that none covers the rest.
            let place = [x - 6.0 + packet as f32 * 6.0, y + if at == 1 { -8.5 } else { 9.0 }];
            let tone = if is_there { Mood::Done } else { Mood::Move };
            let token = Token::round(10 + packet as u32, packet + 1, place);
            Token { size: [6.0; 2], ..token }.tone(tone)
        });
        let links = WAYS.map(|(from, to)| Link { from, to, ..Link::default() });
        Scene { tokens: nodes.chain(packets).collect(), links: links.to_vec(), line }
    };
    let word = |packet: usize| (packet + 1).to_string();
    let mut scenes = vec![scene(0, Line::Start)];
    let last = TRIPS.iter().map(|trip| trip.len()).max().unwrap_or(1);
    for time in 1..last {
        let moves = |packet: &usize| {
            let trip = TRIPS[*packet];
            trip.get(time).is_some_and(|now| *now != trip[time - 1])
        };
        let arrives = (0..3).find(|packet| TRIPS[*packet].len() == time + 1);
        let moving: Vec<_> = (0..3).filter(moves).map(word).collect();
        let line = match arrives {
            Some(packet) if time + 1 < last => Line::PacketWaits(word(packet)),
            _ => Line::PacketGoes(moving.join(", ")),
        };
        scenes.push(scene(time, line));
    }
    scenes.push(scene(last, Line::PacketsInOrder));
    scenes
}

/// How many fit in the fast memory.
const FAST: usize = 3;

pub fn cache(values: &[u8]) -> Vec<Scene> {
    // Each page has its place in the slow memory, and a copy in the fast one.
    let mut pages = values.to_vec();
    pages.sort_unstable();
    pages.dedup();
    let wide = 92.0 / pages.len().max(1) as f32;
    let x = |page: u8| {
        let index = pages.iter().position(|one| *one == page).unwrap_or_default();
        4.0 + (index as f32 + 0.5) * wide
    };
    let scene = |held: &[Option<u8>; FAST], asked: Option<(u8, Mood)>, line: Line| {
        let slots = (0..FAST).map(|slot| {
            let place = [36.0 + slot as f32 * 14.0, 28.0];
            Token::frame(200 + slot as u32, "", place, [13.0, 13.0])
        });
        let slow = pages.iter().map(|page| {
            let size = [(wide - 1.5).min(12.0), 9.0];
            Token::new(100 + u32::from(*page), page, [x(*page), 52.0], size)
        });
        let kept = held.iter().enumerate().filter_map(|(slot, page)| {
            let page = (*page)?;
            let place = [36.0 + slot as f32 * 14.0, 28.0];
            let tone = asked.filter(|(one, _)| *one == page).map(|(_, tone)| tone);
            Some(Token::new(page.into(), page, place, [10.0, 10.0]).tone(tone.unwrap_or_default()))
        });
        let question = asked.map(|(page, _)| Token::round(300, page, [50.0, 8.0]).tone(Mood::Pick));
        let tokens = slots.chain(slow).chain(kept).chain(question).collect();
        Scene { tokens, links: Vec::new(), line }
    };
    let mut held: [Option<u8>; FAST] = [None; FAST];
    // The one that was used the longest ago is the first.
    let mut used: Vec<u8> = Vec::new();
    let mut scenes = vec![scene(&held, None, Line::Start)];
    for page in values.iter().copied() {
        let word = page.to_string();
        if used.contains(&page) {
            scenes.push(scene(&held, Some((page, Mood::Done)), Line::Hit(word)));
        } else {
            scenes.push(scene(&held, Some((page, Mood::Look)), Line::Miss(word.clone())));
            let free = held.iter().position(Option::is_none);
            let (slot, line) = match free {
                Some(slot) => (slot, Line::PutIn(word)),
                None => {
                    let old = used.remove(0);
                    let slot = held.iter().position(|one| *one == Some(old)).unwrap_or(0);
                    (slot, Line::PutOut(old.to_string(), word))
                }
            };
            held[slot] = Some(page);
            scenes.push(scene(&held, Some((page, Mood::Move)), line));
        }
        used.retain(|one| *one != page);
        used.push(page);
    }
    scenes.push(scene(&held, None, Line::AllSeen));
    scenes
}

/// Two threads add one to the same number, and a lock lets only one in.
pub fn threads() -> Vec<Scene> {
    const LOCK: u32 = 2;
    const COUNT: u32 = 3;
    let scene = |places: [f32; 2], tones: [Mood; 2], owner: Option<u32>, count: u8, line: Line| {
        let threads = (0..2).map(|index| {
            let y = if index == 0 { 14.0 } else { 46.0 };
            let words = NAMES[1 + index];
            Token::round(index as u32, words, [places[index], y]).tone(tones[index])
        });
        let is_taken = if owner.is_some() { Mood::Move } else { Mood::Done };
        let lock = Token::frame(LOCK, "", [50.0, 30.0], [4.0, 54.0]).tone(is_taken);
        let count = Token::new(COUNT, count, [78.0, 30.0], [18.0, 16.0]).tone(Mood::Pick);
        let links = owner.map(|owner| Link { tone: Mood::Move, ..Link::arrow(owner, COUNT) });
        let tokens = threads.chain([lock, count]).collect();
        Scene { tokens, links: links.into_iter().collect(), line }
    };
    let (out, door, inside) = (12.0, 38.0, 60.0);
    let word = |thread: u32| NAMES[1 + thread as usize].to_owned();
    let mut scenes = vec![scene([out; 2], [Mood::Rest; 2], None, 0, Line::Start)];
    let mut count = 0;
    for turn in 0..2 {
        let (first, other) = if turn == 0 { (0, 1) } else { (1, 0) };
        let set = |mine: f32, theirs: f32| {
            let mut places = [theirs; 2];
            places[first] = mine;
            places
        };
        let tone = |mine: Mood, theirs: Mood| {
            let mut tones = [theirs; 2];
            tones[first] = mine;
            tones
        };
        let owner = Some(first as u32);
        let rests = if turn == 0 { out } else { 12.0 };
        let line = Line::TakesLock(word(first as u32));
        let tones = tone(Mood::Move, Mood::Rest);
        scenes.push(scene(set(inside, rests), tones, owner, count, line));
        let theirs = if turn == 0 { (door, Mood::Look) } else { (12.0, Mood::Done) };
        if turn == 0 {
            let line = Line::WaitsLock(word(other as u32));
            let tones = tone(Mood::Move, theirs.1);
            scenes.push(scene(set(inside, theirs.0), tones, owner, count, line));
        }
        let was = count;
        count += 1;
        let line = Line::WritesCount(was.to_string(), count.to_string());
        let tones = tone(Mood::Move, theirs.1);
        scenes.push(scene(set(inside, theirs.0), tones, owner, count, line));
        let line = Line::FreesLock(word(first as u32));
        let tones = tone(Mood::Done, theirs.1);
        scenes.push(scene(set(out, theirs.0), tones, None, count, line));
    }
    scenes.push(scene([out; 2], [Mood::Done; 2], None, count, Line::AllSeen));
    scenes
}
