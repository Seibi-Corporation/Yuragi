//! A list where each one only knows the next.

use super::scene::{Line, Link, Mood, Scene, Token};

const HEAD: u32 = 100;
const NEW: u32 = 101;
const ROW: f32 = 34.0;

/// The nodes in their order, with the ones that stand out.
fn scene(nodes: &[(u32, u8)], tones: &[(u32, Mood)], line: Line) -> Scene {
    let wide = 88.0 / (nodes.len().max(1) as f32);
    let side = (wide * 0.62).min(12.0);
    let tone_of =
        |key: u32| tones.iter().find(|(one, _)| *one == key).map_or(Mood::Rest, |(_, tone)| *tone);
    let head = Token::round(HEAD, "", [5.0, ROW]);
    let head = Token { size: [5.0; 2], tone: Mood::Pick, ..head };
    let tokens = nodes.iter().enumerate().map(|(index, (key, value))| {
        let place = [12.0 + (index as f32 + 0.5) * wide, ROW];
        Token::new(*key, value, place, [side, 13.0]).tone(tone_of(*key))
    });
    let keys: Vec<_> = [HEAD].into_iter().chain(nodes.iter().map(|(key, _)| *key)).collect();
    let links = keys
        .windows(2)
        .map(|pair| Link { tone: tone_of(pair[1]), ..Link::arrow(pair[0], pair[1]) });
    Scene { links: links.collect(), tokens: [head].into_iter().chain(tokens).collect(), line }
}

/// The new one goes in order, and the last one goes out.
pub fn list(values: &[u8], target: u8) -> Vec<Scene> {
    let mut nodes: Vec<_> = (0..).zip(values.iter().copied()).collect();
    let word = target.to_string();
    let mut scenes = vec![scene(&nodes, &[], Line::Start)];
    let end = nodes.iter().position(|(_, value)| *value >= target).unwrap_or(nodes.len());
    for (key, value) in nodes.iter().take(end) {
        scenes.push(scene(&nodes, &[(*key, Mood::Look)], Line::Follow(value.to_string())));
    }
    let mut waits = scene(&nodes, &[], Line::NewNode(word.clone()));
    let x = 12.0 + end as f32 * 88.0 / nodes.len().max(1) as f32;
    let new = Token::new(NEW, target, [x.min(92.0), 11.0], [12.0, 13.0]);
    waits.tokens.push(new.tone(Mood::Pick));
    if let Some((next, _)) = nodes.get(end) {
        waits.links.push(Link { tone: Mood::Move, ..Link::arrow(NEW, *next) });
    }
    scenes.push(waits);
    nodes.insert(end, (NEW, target));
    scenes.push(scene(&nodes, &[(NEW, Mood::Done)], Line::PutIn(word)));
    let (key, value) = nodes.remove(0);
    let mut leaves = scene(&nodes, &[], Line::Leaves(value.to_string()));
    leaves.tokens.push(Token::new(key, value, [18.0, 54.0], [12.0, 10.0]).tone(Mood::Faint));
    scenes.push(leaves);
    scenes.push(scene(&nodes, &[], Line::AllSeen));
    scenes
}
