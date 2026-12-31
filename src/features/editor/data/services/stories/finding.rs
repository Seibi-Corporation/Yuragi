//! A number is looked for in a row.

use super::scene::{Line, Mood, Scene, Token};

/// The number that is looked for, over all the others.
const WANTED: u32 = 100;
const ROW: f32 = 34.0;

fn scene(values: &[u8], wanted: (u8, f32), line: Line, tone: impl Fn(usize) -> Mood) -> Scene {
    let wide = 100.0 / values.len().max(1) as f32;
    let side = (wide * 0.86).min(14.0);
    let cells = values.iter().enumerate().map(|(index, value)| {
        let place = [(index as f32 + 0.5) * wide, ROW];
        Token::new(index as u32, value, place, [side, 14.0]).tone(tone(index))
    });
    let place = [((wanted.1 + 0.5) * wide).clamp(5.0, 95.0), 14.0];
    let target = Token::round(WANTED, wanted.0, place).tone(Mood::Pick);
    Scene { tokens: cells.chain([target]).collect(), links: Vec::new(), line }
}

pub fn linear(values: &[u8], target: u8) -> Vec<Scene> {
    let word = target.to_string();
    let mut scenes = vec![scene(values, (target, 0.0), Line::Start, |_| Mood::Rest)];
    for (index, value) in values.iter().enumerate() {
        let seen = |now: Mood| {
            move |one: usize| match one.cmp(&index) {
                std::cmp::Ordering::Less => Mood::Faint,
                std::cmp::Ordering::Equal => now,
                std::cmp::Ordering::Greater => Mood::Rest,
            }
        };
        let place = (target, index as f32);
        let line = Line::Compare(word.clone(), value.to_string());
        scenes.push(scene(values, place, line, seen(Mood::Look)));
        if *value == target {
            scenes.push(scene(values, place, Line::Found(word), seen(Mood::Done)));
            return scenes;
        }
        scenes.push(scene(values, place, Line::NotThis(value.to_string()), seen(Mood::Faint)));
    }
    let last = values.len().saturating_sub(1) as f32;
    scenes.push(scene(values, (target, last), Line::NotFound(word), |_| Mood::Faint));
    scenes
}

pub fn binary(values: &[u8], target: u8) -> Vec<Scene> {
    // It only works in a row that is in order.
    let mut values = values.to_vec();
    values.sort_unstable();
    let word = target.to_string();
    let middle = |first: usize, end: usize| (first + end - 1) as f32 / 2.0;
    let (mut first, mut end) = (0, values.len());
    let start = (target, middle(first, end));
    let mut scenes = vec![scene(&values, start, Line::Start, |_| Mood::Rest)];
    while first < end {
        let half = (first + end - 1) / 2;
        let (from, to) = (first, end);
        let tones = move |now: Mood| {
            move |one: usize| match one {
                _ if one == half => now,
                _ if (from..to).contains(&one) => Mood::Rest,
                _ => Mood::Faint,
            }
        };
        let value = values[half];
        let place = (target, half as f32);
        let line = Line::Compare(word.clone(), value.to_string());
        scenes.push(scene(&values, place, line, tones(Mood::Look)));
        let line = match target.cmp(&value) {
            std::cmp::Ordering::Equal => {
                scenes.push(scene(&values, place, Line::Found(word), tones(Mood::Done)));
                return scenes;
            }
            std::cmp::Ordering::Greater => {
                first = half + 1;
                Line::GoRight(value.to_string())
            }
            std::cmp::Ordering::Less => {
                end = half;
                Line::GoLeft(value.to_string())
            }
        };
        let is_left = move |one: usize| (first..end).contains(&one);
        let tone = move |one: usize| if is_left(one) { Mood::Rest } else { Mood::Faint };
        let place = if first < end { middle(first, end) } else { half as f32 };
        scenes.push(scene(&values, (target, place), line, tone));
    }
    let last = scenes.last().and_then(|scene| scene.tokens.last()).map(|token| token.place[0]);
    let mut end = scene(&values, start, Line::NotFound(word), |_| Mood::Faint);
    if let (Some(token), Some(place)) = (end.tokens.last_mut(), last) {
        token.place[0] = place;
    }
    scenes.push(end);
    scenes
}
