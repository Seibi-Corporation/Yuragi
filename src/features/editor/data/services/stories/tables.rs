//! The rows of a database: how one is found, and how two tables are joined.

use super::scene::{Line, Link, Mood, Scene, Token};

/// The ones of the index come after the ones of the table.
const INDEX: u32 = 100;

/// First every row is read, and then the same with an index.
pub fn index(values: &[u8], target: u8) -> Vec<Scene> {
    let wide = 100.0 / values.len().max(1) as f32;
    let size = [(wide * 0.86).min(13.0), 11.0];
    let mut sorted: Vec<_> = (0..values.len()).collect();
    sorted.sort_by_key(|row| values[*row]);
    let x = |turn: usize| (turn as f32 + 0.5) * wide;
    let scene = |rows: &dyn Fn(usize) -> Mood, keys: Option<&dyn Fn(usize) -> Mood>, line| {
        let table = values.iter().enumerate();
        let table = table.map(|(row, value)| {
            Token::new(row as u32, value, [x(row), 46.0], size).tone(rows(row))
        });
        let index = sorted.iter().enumerate().filter_map(|(turn, row)| {
            let key = INDEX + *row as u32;
            let token = Token::new(key, values[*row], [x(turn), 12.0], size);
            Some(Token { figure: super::Figure::Pill, ..token }.tone(keys?(turn)))
        });
        Scene { tokens: table.chain(index).collect(), links: Vec::new(), line }
    };
    let rest = |_: usize| Mood::Rest;
    let mut scenes = vec![scene(&rest, None, Line::Start)];
    let found = values.iter().position(|value| *value == target);
    let read = found.map_or(values.len(), |row| row + 1);
    for (row, value) in values.iter().enumerate().take(read) {
        let is_it = found == Some(row);
        let mood = |one: usize| match one.cmp(&row) {
            std::cmp::Ordering::Less => Mood::Faint,
            std::cmp::Ordering::Equal if is_it => Mood::Done,
            std::cmp::Ordering::Equal => Mood::Look,
            std::cmp::Ordering::Greater => Mood::Rest,
        };
        scenes.push(scene(&mood, None, Line::Row(value.to_string())));
    }
    let word = read.to_string();
    let end = |one: usize| if found == Some(one) { Mood::Done } else { Mood::Faint };
    scenes.push(scene(&end, None, Line::Scanned(word)));
    let (mut first, mut last) = (0, sorted.len());
    scenes.push(scene(&rest, Some(&rest), Line::Gathers));
    while first < last {
        let half = (first + last - 1) / 2;
        let value = values[sorted[half]];
        let (from, to) = (first, last);
        let is_it = value == target;
        let keys = move |one: usize| match one {
            _ if one == half && is_it => Mood::Done,
            _ if one == half => Mood::Look,
            _ if (from..to).contains(&one) => Mood::Rest,
            _ => Mood::Faint,
        };
        let row = sorted[half];
        let rows = move |one: usize| if is_it && one == row { Mood::Done } else { Mood::Rest };
        let mut now = scene(&rows, Some(&keys), Line::Jump(value.to_string()));
        if is_it {
            let row = row as u32;
            now.links.push(Link { tone: Mood::Done, ..Link::arrow(INDEX + row, row) });
            now.line = Line::Found(target.to_string());
            scenes.push(now);
            return scenes;
        }
        scenes.push(now);
        if value < target { first = half + 1 } else { last = half }
    }
    let faint = |_: usize| Mood::Faint;
    scenes.push(scene(&rest, Some(&faint), Line::NotFound(target.to_string())));
    scenes
}

/// Who, and what each one asked for.
const PEOPLE: [(u8, &str); 3] = [(1, "Ana"), (2, "Ben"), (3, "Caro")];
const ORDERS: [(u8, &str); 4] = [(1, "tea"), (3, "bread"), (1, "honey"), (4, "salt")];

/// Each order looks for its person. The ones that find it make a new row.
pub fn join() -> Vec<Scene> {
    let row = |index: usize| 8.0 + index as f32 * 14.0;
    let scene = |now: Option<(usize, Option<usize>)>, joined: usize, line: Line| {
        let mood = |is_it: bool, has_pair: bool| match (is_it, has_pair) {
            (true, true) => Mood::Done,
            (true, false) => Mood::Move,
            _ => Mood::Rest,
        };
        let people = PEOPLE.iter().enumerate().map(|(index, (id, name))| {
            let is_it = now.is_some_and(|(_, person)| person == Some(index));
            let words = format!("{id} {name}");
            Token::new(index as u32, words, [14.0, row(index)], [24.0, 11.0])
                .tone(mood(is_it, true))
        });
        let orders = ORDERS.iter().enumerate().map(|(index, (id, what))| {
            let is_it = now.is_some_and(|(order, _)| order == index);
            let has_pair = now.is_some_and(|(_, person)| person.is_some());
            let words = format!("{id} {what}");
            let place = [48.0, row(index)];
            Token::new(10 + index as u32, words, place, [24.0, 11.0]).tone(mood(is_it, has_pair))
        });
        let pairs = ORDERS.iter().filter_map(|(id, what)| {
            let (_, name) = PEOPLE.iter().find(|(person, _)| person == id)?;
            Some(format!("{name} {what}"))
        });
        let pairs = pairs.take(joined).enumerate().map(|(index, words)| {
            Token::new(20 + index as u32, words, [84.0, row(index)], [28.0, 11.0]).tone(Mood::Pick)
        });
        let link = now.and_then(|(order, person)| {
            Some(Link {
                from: person? as u32,
                to: 10 + order as u32,
                tone: Mood::Done,
                ..Link::default()
            })
        });
        let tokens = people.chain(orders).chain(pairs).collect();
        Scene { tokens, links: link.into_iter().collect(), line }
    };
    let mut joined = 0;
    let mut scenes = vec![scene(None, 0, Line::Start)];
    for (order, (id, what)) in ORDERS.iter().enumerate() {
        let person = PEOPLE.iter().position(|(person, _)| person == id);
        let what = (*what).to_owned();
        let line = match person {
            Some(person) => {
                joined += 1;
                Line::Pair(what, PEOPLE[person].1.to_owned())
            }
            None => Line::NoPair(what),
        };
        scenes.push(scene(Some((order, person)), joined, line));
    }
    scenes.push(scene(None, joined, Line::AllSeen));
    scenes
}
