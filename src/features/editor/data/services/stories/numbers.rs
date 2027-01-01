//! What numbers have inside: their figures, their divisors, and who made them.

use super::scene::{Line, Mood, Scene, Token};

/// First by the last figure, then by the first one. Nobody is compared.
pub fn radix(values: &[u8]) -> Vec<Scene> {
    const PLACES: u32 = 100;
    let count = values.len().max(1) as f32;
    let row = |order: &[usize], mood: Mood, line: Line| {
        let tokens = order.iter().enumerate().map(|(turn, index)| {
            let place = [(turn as f32 + 0.5) * 100.0 / count, 8.0];
            let size = [(90.0 / count).min(9.0), 8.0];
            Token::new(*index as u32, values[*index], place, size).tone(mood)
        });
        Scene { tokens: tokens.collect(), links: Vec::new(), line }
    };
    let mut order: Vec<_> = (0..values.len()).collect();
    let mut scenes = vec![row(&order, Mood::Rest, Line::Start)];
    for figure in [1, 10] {
        let mut kept: [Vec<usize>; 10] = Default::default();
        for index in &order {
            kept[usize::from(values[*index] / figure % 10)].push(*index);
        }
        let most = kept.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let tall = (34.0 / most as f32).min(8.0);
        let places = (0..10).map(|place| {
            let middle = [place as f32 * 10.0 + 5.0, 56.0];
            Token::words(PLACES + place, place, middle)
        });
        let places = places.map(|token| Token { size: [9.0, 6.0], ..token });
        let fallen = kept.iter().enumerate().flat_map(|(column, kept)| {
            kept.iter().enumerate().map(move |(turn, index)| {
                let place = [column as f32 * 10.0 + 5.0, 52.0 - (turn as f32 + 0.5) * tall];
                let size = [9.0, tall - 0.8];
                Token::new(*index as u32, values[*index], place, size).tone(Mood::Move)
            })
        });
        let line = if figure == 1 { Line::Digit } else { Line::Tens };
        let tokens = places.chain(fallen).collect();
        scenes.push(Scene { tokens, links: Vec::new(), line });
        order = kept.into_iter().flatten().collect();
        scenes.push(row(&order, Mood::Look, Line::Gathers));
    }
    scenes.push(row(&order, Mood::Done, Line::Sorted));
    scenes
}

/// The largest one of the sieve, and how many go in each row.
const LARGEST: u32 = 41;
const COLUMNS: u32 = 10;

/// The ones that nobody crosses out are prime.
pub fn sieve() -> Vec<Scene> {
    let scene = |moods: &[Mood], line: Line| {
        let cells = (2..=LARGEST).map(|number| {
            let (column, row) = ((number - 2) % COLUMNS, (number - 2) / COLUMNS);
            let place = [column as f32 * 10.0 + 5.0, 9.0 + row as f32 * 14.0];
            Token::new(number, number, place, [9.0, 11.0]).tone(moods[number as usize])
        });
        Scene { tokens: cells.collect(), links: Vec::new(), line }
    };
    let mut moods = vec![Mood::Rest; LARGEST as usize + 1];
    let mut scenes = vec![scene(&moods, Line::Start)];
    for prime in (2..=LARGEST).take_while(|one| one * one <= LARGEST) {
        if moods[prime as usize] == Mood::Faint {
            continue;
        }
        moods[prime as usize] = Mood::Done;
        scenes.push(scene(&moods, Line::Prime(prime.to_string())));
        let mut now = moods.clone();
        for other in (prime * prime..=LARGEST).step_by(prime as usize) {
            if moods[other as usize] != Mood::Faint {
                now[other as usize] = Mood::Move;
            }
            moods[other as usize] = Mood::Faint;
        }
        scenes.push(scene(&now, Line::Crosses(prime.to_string())));
    }
    for mood in &mut moods {
        *mood = if *mood == Mood::Faint { Mood::Faint } else { Mood::Done };
    }
    scenes.push(scene(&moods, Line::AllSeen));
    scenes
}

/// What is left of a division divides again, until nothing is left.
pub fn euclid(values: &[u8]) -> Vec<Scene> {
    let mut given = values.iter().copied().filter(|value| *value > 0);
    let one = given.next().unwrap_or(1);
    let other = given.next().unwrap_or(one);
    let (mut large, mut small) = (one.max(other), one.min(other));
    let most = f32::from(large);
    let bar = |key: u32, value: u8, row: f32, mood: Mood| {
        let wide = (f32::from(value) / most * 92.0).max(9.0);
        Token::new(key, value, [4.0 + wide / 2.0, row], [wide, 12.0]).tone(mood)
    };
    let scene = |tokens: Vec<Token>, line: Line| Scene { tokens, links: Vec::new(), line };
    let start = vec![bar(0, large, 10.0, Mood::Rest), bar(1, small, 28.0, Mood::Rest)];
    let mut scenes = vec![scene(start, Line::Start)];
    // Each one keeps its number of the start, so it is seen how it goes up.
    let mut key = 0;
    loop {
        let left = large % small;
        let line = Line::Remainder(large.to_string(), small.to_string(), left.to_string());
        let mut tokens =
            vec![bar(key, large, 10.0, Mood::Look), bar(key + 1, small, 28.0, Mood::Pick)];
        if left == 0 {
            scenes.push(scene(tokens, line));
            let last = bar(key + 1, small, 28.0, Mood::Done);
            scenes.push(scene(vec![last], Line::Divisor(small.to_string())));
            return scenes;
        }
        tokens.push(bar(key + 2, left, 46.0, Mood::Move));
        scenes.push(scene(tokens, line));
        (large, small) = (small, left);
        key += 1;
    }
}

/// Each one is the sum of the two before, that are already kept.
pub fn fibonacci(target: u8) -> Vec<Scene> {
    let count = usize::from(target) + 1;
    let wide = 100.0 / count as f32;
    let scene = |known: &[u32], looks: usize, line: Line| {
        let cells = (0..count).map(|index| {
            let place = [(index as f32 + 0.5) * wide, 28.0];
            let words = known.get(index).map(u32::to_string).unwrap_or_default();
            let mood = match index + 1 {
                one if looks > 0 && one == known.len() => Mood::Done,
                one if looks > 0 && one + 2 >= known.len() && one < known.len() => Mood::Look,
                _ => Mood::Rest,
            };
            Token::new(index as u32, words, place, [(wide * 0.88).min(14.0), 14.0]).tone(mood)
        });
        let names = (0..count).map(|index| {
            let place = [(index as f32 + 0.5) * wide, 42.0];
            Token { size: [wide, 6.0], ..Token::words(100 + index as u32, index, place) }
        });
        Scene { tokens: cells.chain(names).collect(), links: Vec::new(), line }
    };
    let mut known = Vec::new();
    let mut scenes = vec![scene(&known, 0, Line::Start)];
    known.extend([0, 1]);
    scenes.push(scene(&known, 0, Line::Known("0, 1".to_owned())));
    while known.len() < count {
        let [one, other] = [known[known.len() - 2], known[known.len() - 1]];
        known.push(one + other);
        let line = Line::Sum(one.to_string(), other.to_string(), (one + other).to_string());
        scenes.push(scene(&known, 2, line));
    }
    scenes.push(scene(&known, 0, Line::AllSeen));
    scenes
}
