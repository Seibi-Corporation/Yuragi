//! A stack, a queue and a table with keys: things go in and come out.

use super::scene::{Line, Mood, Scene, Token};

const PLACE: u32 = 100;

pub fn stack(values: &[u8]) -> Vec<Scene> {
    let tall = (52.0 / values.len().max(1) as f32).min(11.0);
    let scene = |held: &[usize], moving: Option<(usize, Mood)>, line: Line| {
        let frame = Token::frame(PLACE, "", [50.0, 31.0], [30.0, 56.0]);
        let inside = held.iter().enumerate().map(|(floor, index)| {
            let place = [50.0, 57.0 - (floor as f32 + 0.5) * tall];
            Token::new(*index as u32, values[*index], place, [24.0, tall - 1.5])
        });
        let inside = inside.map(|token| match moving {
            Some((one, tone)) if one as u32 == token.key => token.tone(tone),
            _ => token,
        });
        Scene { tokens: [frame].into_iter().chain(inside).collect(), links: Vec::new(), line }
    };
    // Outside, on its way: from the left, and to the right.
    let with = |mut scene: Scene, index: usize, x: f32| {
        let token = Token::new(index as u32, values[index], [x, 10.0], [24.0, tall - 1.5]);
        scene.tokens.push(token.tone(Mood::Pick));
        scene
    };
    let mut held = Vec::new();
    let mut scenes = vec![scene(&held, None, Line::Start)];
    for (index, value) in values.iter().enumerate() {
        scenes.push(with(scene(&held, None, Line::Take(value.to_string())), index, 16.0));
        held.push(index);
        scenes.push(scene(&held, Some((index, Mood::Move)), Line::Push(value.to_string())));
    }
    while let Some(index) = held.pop() {
        let line = Line::Pop(values[index].to_string());
        scenes.push(with(scene(&held, None, line), index, 84.0));
    }
    scenes.push(scene(&held, None, Line::Empty));
    scenes
}

pub fn queue(values: &[u8]) -> Vec<Scene> {
    let wide = (76.0 / values.len().max(1) as f32).min(15.0);
    let scene = |held: &[usize], out: Option<usize>, moving: Option<usize>, line: Line| {
        let frame = Token::frame(PLACE, "", [50.0, 32.0], [80.0, 20.0]);
        let inside = held.iter().enumerate().map(|(turn, index)| {
            let place = [88.0 - (turn as f32 + 0.5) * wide, 32.0];
            let tone = if moving == Some(*index) { Mood::Move } else { Mood::Rest };
            Token::new(*index as u32, values[*index], place, [wide - 2.0, 14.0]).tone(tone)
        });
        let gone = out.map(|index| {
            let place = [95.0 - wide / 4.0, 8.0];
            Token::new(index as u32, values[index], place, [wide - 2.0, 12.0]).tone(Mood::Done)
        });
        let tokens = [frame].into_iter().chain(inside).chain(gone).collect();
        Scene { tokens, links: Vec::new(), line }
    };
    let mut held = Vec::new();
    let mut scenes = vec![scene(&held, None, None, Line::Start)];
    for (index, value) in values.iter().enumerate() {
        held.push(index);
        scenes.push(scene(&held, None, Some(index), Line::Enters(value.to_string())));
    }
    while !held.is_empty() {
        let index = held.remove(0);
        scenes.push(scene(&held, Some(index), None, Line::Leaves(values[index].to_string())));
    }
    scenes.push(scene(&held, None, None, Line::Empty));
    scenes
}

/// How many places the table has.
const BUCKETS: u8 = 5;

pub fn hash(values: &[u8]) -> Vec<Scene> {
    let row = |bucket: u8| 7.0 + f32::from(bucket) * 11.5;
    let scene = |held: &[Vec<usize>], out: Option<(usize, u8, Mood)>, line: Line| {
        let places = (0..BUCKETS).map(|bucket| {
            let is_wanted = out.is_some_and(|(_, one, _)| one == bucket);
            let tone = if is_wanted { Mood::Look } else { Mood::Rest };
            Token::frame(PLACE + u32::from(bucket), bucket, [36.0, row(bucket)], [9.0, 9.0])
                .tone(tone)
        });
        let kept = held.iter().zip(0..).flat_map(|(kept, bucket)| {
            kept.iter().enumerate().map(move |(turn, index)| {
                let place = [49.0 + turn as f32 * 12.0, row(bucket)];
                Token::new(*index as u32, values[*index], place, [10.0, 8.0])
            })
        });
        let kept = kept.map(|token| match out {
            Some((one, _, tone)) if one as u32 == token.key => token.tone(tone),
            _ => token,
        });
        Scene { tokens: places.chain(kept).collect(), links: Vec::new(), line }
    };
    let mut held = vec![Vec::new(); usize::from(BUCKETS)];
    let mut scenes = vec![scene(&held, None, Line::Start)];
    for (index, value) in values.iter().enumerate() {
        let bucket = value % BUCKETS;
        let words = (value.to_string(), bucket.to_string());
        let line = Line::Bucket(words.0.clone(), words.1.clone());
        let mut coming = scene(&held, Some((index, bucket, Mood::Pick)), line);
        let token = Token::new(index as u32, value, [12.0, row(bucket)], [10.0, 8.0]);
        coming.tokens.push(token.tone(Mood::Pick));
        scenes.push(coming);
        let list = &mut held[usize::from(bucket)];
        let is_taken = !list.is_empty();
        list.push(index);
        let line = if is_taken { Line::Collision(words.0, words.1) } else { Line::PutIn(words.0) };
        let tone = if is_taken { Mood::Move } else { Mood::Done };
        scenes.push(scene(&held, Some((index, bucket, tone)), line));
    }
    scenes.push(scene(&held, None, Line::AllSeen));
    scenes
}
