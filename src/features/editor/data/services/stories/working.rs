//! A function that calls itself, and a pointer to another place.

use super::super::super::models::Story;
use super::scene::{Line, Link, Mood, Scene, Token};

/// The factorial of a number, call by call.
pub fn calls(target: u8) -> Vec<Scene> {
    let most = target.clamp(1, Story::MOST_CALLS);
    let tall = 58.0 / f32::from(most);
    let words = |number: u8, answer: Option<u32>| match answer {
        Some(answer) => format!("f({number}) = {answer}"),
        None if number == 1 => "f(1) = 1".to_owned(),
        None => format!("f({number}) = {number} × f({})", number - 1),
    };
    // Each call goes a little to the right, inside the one before.
    let token = |number: u8, answer: Option<u32>, tone: Mood| {
        let depth = f32::from(most - number);
        let place = [40.0 + depth * 4.0, 1.0 + (depth + 0.5) * tall];
        Token::new(number.into(), words(number, answer), place, [56.0, (tall - 1.5).min(12.0)])
            .tone(tone)
    };
    let mut scenes = vec![Scene::default()];
    let mut open = Vec::new();
    for number in (1..=most).rev() {
        open.push(number);
        let is_last = |one: &u8| *one == number;
        let tokens = open
            .iter()
            .map(|one| token(*one, None, if is_last(one) { Mood::Move } else { Mood::Rest }));
        let line = Line::Call(format!("f({number})"));
        scenes.push(Scene { tokens: tokens.collect(), links: Vec::new(), line });
    }
    let mut answer = 1;
    for number in 1..=most {
        answer *= u32::from(number);
        let waiting = (number + 1..=most).rev().map(|one| token(one, None, Mood::Rest));
        let back = token(number, Some(answer), Mood::Done);
        let line = Line::Returns(format!("f({number})"), answer.to_string());
        let tokens = waiting.chain([back]).collect();
        scenes.push(Scene { tokens, links: Vec::new(), line });
    }
    scenes
}

/// Cells of the memory with their numbers, and one that keeps where another is.
pub fn pointers() -> Vec<Scene> {
    const NAMES: [&str; 4] = ["a", "b", "c", "p"];
    let scene = |cells: [u8; 3], to: Option<usize>, tones: [Mood; 4], line: Line| {
        // The one that points is above, so its arrow crosses nothing.
        let place = |index: usize| match index {
            3 => [50.0, 10.0],
            _ => [22.0 + index as f32 * 28.0, 41.0],
        };
        let beside = |index: usize, by: [f32; 2]| {
            let [x, y] = place(index);
            [x + by[0], y + by[1]]
        };
        let boxes = (0..4).map(|index| {
            let words = match (index, to) {
                (3, Some(to)) => format!("@{}", 40 + to * 4),
                (3, None) => "@".to_owned(),
                _ => cells[index].to_string(),
            };
            Token::new(index as u32, words, place(index), [19.0, 14.0]).tone(tones[index])
        });
        let names = (0..4).map(|index| {
            Token::words(10 + index as u32, NAMES[index], beside(index, [-14.0, 0.0]))
        });
        let places = (0..4).map(|index| {
            Token::words(
                20 + index as u32,
                format!("@{}", 40 + index * 4),
                beside(index, if index == 3 { [16.0, 0.0] } else { [0.0, 11.0] }),
            )
        });
        let link = to.map(|to| Link { tone: Mood::Pick, ..Link::arrow(3, to as u32) });
        let tokens = boxes.chain(names).chain(places).collect();
        Scene { tokens, links: link.into_iter().collect(), line }
    };
    let rest = [Mood::Rest; 4];
    let with = |index: usize, tone: Mood| {
        let mut tones = [Mood::Rest, Mood::Rest, Mood::Rest, Mood::Pick];
        tones[index] = tone;
        tones
    };
    vec![
        scene([5, 8, 0], None, rest, Line::Start),
        scene([5, 8, 0], Some(0), with(0, Mood::Look), Line::PointsTo("a".to_owned())),
        scene([9, 8, 0], Some(0), with(0, Mood::Move), Line::WritesThere("9".to_owned())),
        scene([9, 8, 0], Some(1), with(1, Mood::Look), Line::PointsTo("b".to_owned())),
        scene([9, 7, 0], Some(1), with(1, Mood::Move), Line::WritesThere("7".to_owned())),
        scene([9, 7, 7], Some(1), with(2, Mood::Done), Line::CopyOf("c".to_owned())),
        scene([9, 7, 7], Some(1), rest, Line::AllSeen),
    ]
}
