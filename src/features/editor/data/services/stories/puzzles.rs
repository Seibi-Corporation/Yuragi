//! Games that are solved step by step.

use super::scene::{Line, Mood, Scene, Token};

const PEG: u32 = 100;

/// Every disk to the last peg, and never a large one over a small one.
pub fn hanoi(disks: u8) -> Vec<Scene> {
    let scene = |pegs: &[Vec<u8>; 3], moved: Option<u8>, line: Line| {
        let x = |peg: usize| 18.0 + peg as f32 * 32.0;
        let sticks =
            (0..3).map(|peg| Token::frame(PEG + peg as u32, "", [x(peg), 32.0], [2.0, 52.0]));
        let held = pegs.iter().enumerate().flat_map(|(peg, held)| {
            held.iter().enumerate().map(move |(floor, disk)| {
                let place = [x(peg), 58.0 - (floor as f32 + 0.5) * 10.0];
                let size = [8.0 + f32::from(*disk) * 5.5, 9.0];
                let mood = if moved == Some(*disk) { Mood::Move } else { Mood::Pick };
                Token::new(u32::from(*disk), disk, place, size).tone(mood)
            })
        });
        Scene { tokens: sticks.chain(held).collect(), links: Vec::new(), line }
    };
    let mut pegs = [(1..=disks).rev().collect::<Vec<_>>(), Vec::new(), Vec::new()];
    let mut scenes = vec![scene(&pegs, None, Line::Start)];
    let mut moves = Vec::new();
    plan(disks, [0, 1, 2], &mut moves);
    for (from, to) in moves {
        let Some(disk) = pegs[from].pop() else { continue };
        pegs[to].push(disk);
        scenes.push(scene(&pegs, Some(disk), Line::Disk(disk.to_string())));
    }
    scenes.push(scene(&pegs, None, Line::Solved));
    scenes
}

/// The ones above go aside, the large one goes to its place, and the others
/// go over it.
fn plan(disks: u8, [from, aside, to]: [usize; 3], moves: &mut Vec<(usize, usize)>) {
    if disks > 0 {
        plan(disks - 1, [from, to, aside], moves);
        moves.push((from, to));
        plan(disks - 1, [aside, from, to], moves);
    }
}

/// As many queens as rows, and none can see another one.
pub fn queens(size: u8) -> Vec<Scene> {
    let side = 58.0 / f32::from(size);
    let left = 50.0 - f32::from(size) * side / 2.0;
    let place = |row: usize, column: u8| {
        [left + (f32::from(column) + 0.5) * side, 1.0 + (row as f32 + 0.5) * side]
    };
    let scene = |held: &[u8], tried: Option<u8>, line: Line| {
        let cells = (0..size).flat_map(|row| {
            (0..size).map(move |column| {
                let key = PEG + u32::from(row * size + column);
                Token::frame(key, "", place(usize::from(row), column), [side - 1.0; 2])
            })
        });
        let mood = if matches!(line, Line::Solved) { Mood::Done } else { Mood::Pick };
        let queens = held.iter().enumerate().map(|(row, column)| (row, *column, mood));
        let tried = tried.map(|column| (held.len(), column, Mood::Move));
        let queens = queens.chain(tried).map(|(row, column, mood)| {
            let token = Token::round(row as u32, row + 1, place(row, column));
            Token { size: [side * 0.7; 2], ..token }.tone(mood)
        });
        Scene { tokens: cells.chain(queens).collect(), links: Vec::new(), line }
    };
    let mut held: Vec<u8> = Vec::new();
    let mut scenes = vec![scene(&held, None, Line::Start)];
    let mut column = 0;
    while held.len() < usize::from(size) {
        let row = held.len();
        if column == size {
            // No place in this row: the one before has to move.
            let Some(before) = held.pop() else { break };
            scenes.push(scene(&held, None, Line::GoBack(row.to_string())));
            column = before + 1;
            continue;
        }
        let sees = |(other, at): (usize, &u8)| {
            *at == column || at.abs_diff(column) as usize == row - other
        };
        if held.iter().enumerate().any(sees) {
            scenes.push(scene(&held, Some(column), Line::Attacked));
            column += 1;
        } else {
            held.push(column);
            scenes.push(scene(&held, None, Line::Queen((row + 1).to_string())));
            column = 0;
        }
    }
    scenes.push(scene(&held, None, Line::Solved));
    scenes
}

/// A drawing with walls, and the place where the paint falls.
const DRAWING: [&str; 6] =
    ["....#.....", ".##.#.###.", ".#..#.#.#.", ".#.##.#.#.", ".#....###.", ".########."];
const FALLS: [usize; 2] = [3, 2];

/// The paint goes from each cell to the ones beside, until the walls.
pub fn flood() -> Vec<Scene> {
    let is_wall = |x: usize, y: usize| DRAWING[y].as_bytes()[x] == b'#';
    let scene = |full: &[[usize; 2]], new: &[[usize; 2]], line: Line| {
        let cells = (0..DRAWING.len()).flat_map(|y| (0..10).map(move |x| (x, y)));
        let cells = cells.map(|(x, y)| {
            let place = [x as f32 * 10.0 + 5.0, y as f32 * 10.0 + 5.0];
            let key = (y * 10 + x) as u32;
            if is_wall(x, y) {
                return Token::new(key, "#", place, [9.4; 2]).tone(Mood::Pick);
            }
            let mood = if new.contains(&[x, y]) {
                Mood::Move
            } else if full.contains(&[x, y]) {
                Mood::Done
            } else {
                Mood::Rest
            };
            Token::new(key, "", place, [9.4; 2]).tone(mood)
        });
        Scene { tokens: cells.collect(), links: Vec::new(), line }
    };
    let mut full = Vec::new();
    let mut new = vec![FALLS];
    let mut scenes = vec![scene(&full, &[], Line::Start)];
    while !new.is_empty() {
        scenes.push(scene(&full, &new, Line::Fills(new.len().to_string())));
        full.extend(new.iter().copied());
        let mut next: Vec<[usize; 2]> = Vec::new();
        for [x, y] in new {
            let beside = [[x.wrapping_sub(1), y], [x + 1, y], [x, y.wrapping_sub(1)], [x, y + 1]];
            for one in beside.into_iter().filter(|[x, y]| *x < 10 && *y < DRAWING.len()) {
                if !is_wall(one[0], one[1]) && !full.contains(&one) && !next.contains(&one) {
                    next.push(one);
                }
            }
        }
        new = next;
    }
    scenes.push(scene(&full, &[], Line::AllSeen));
    scenes
}
