//! The numbers are bars that go to their place.

use super::scene::{Line, Mood, Scene, Token};

const FLOOR: f32 = 58.0;
const TALL: f32 = 48.0;

/// The bars in their order, while they are put in another one.
struct Bars<'a> {
    values: &'a [u8],
    /// Which bar is in each place.
    order: Vec<usize>,
    done: Vec<usize>,
    scenes: Vec<Scene>,
}

impl<'a> Bars<'a> {
    fn new(values: &'a [u8]) -> Self {
        let order = (0..values.len()).collect();
        let mut bars = Self { values, order, done: Vec::new(), scenes: Vec::new() };
        bars.tell(Line::Start, &[]);
        bars
    }

    fn at(&self, place: usize) -> u8 {
        self.values[self.order[place]]
    }

    fn word(&self, place: usize) -> String {
        self.at(place).to_string()
    }

    fn tell(&mut self, line: Line, tones: &[(usize, Mood)]) {
        let low = vec![None; self.order.len()];
        self.tell_in(line, tones, &low);
    }

    /// `low` says which bars are in the row below, and in which place.
    fn tell_in(&mut self, line: Line, tones: &[(usize, Mood)], low: &[Option<usize>]) {
        let count = self.order.len().max(1) as f32;
        let wide = 100.0 / count;
        let has_rows = low.iter().any(Option::is_some) || self.is_merge();
        let tall = if has_rows { 19.0 } else { TALL };
        let most = f32::from(self.values.iter().copied().max().unwrap_or(1).max(1));
        let bars = self.order.iter().enumerate().map(|(place, bar)| {
            let value = self.values[*bar];
            // Zero is seen too, and its number fits.
            let height = 7.0 + (tall - 7.0) * f32::from(value) / most;
            let (column, floor) = match low[place] {
                Some(column) => (column, FLOOR),
                None if has_rows => (place, 28.0),
                None => (place, FLOOR),
            };
            let place_of = [(column as f32 + 0.5) * wide, floor - height / 2.0];
            let tone = tones.iter().find(|(one, _)| *one == place).map(|(_, tone)| *tone);
            let is_done = self.done.contains(bar);
            let tone = tone.unwrap_or(if is_done { Mood::Done } else { Mood::Rest });
            let size = [(wide * 0.8).min(14.0), height];
            Token::new(*bar as u32, value, place_of, size).tone(tone)
        });
        let tokens = bars.collect();
        self.scenes.push(Scene { tokens, links: Vec::new(), line });
    }

    /// The bars stay small from the start when there will be two rows.
    fn is_merge(&self) -> bool {
        self.done.contains(&usize::MAX)
    }

    fn compare(&mut self, one: usize, other: usize) {
        let line = Line::Compare(self.word(one), self.word(other));
        self.tell(line, &[(one, Mood::Look), (other, Mood::Look)]);
    }

    fn swap(&mut self, one: usize, other: usize) {
        let line = Line::Swap(self.word(one), self.word(other));
        self.order.swap(one, other);
        self.tell(line, &[(one, Mood::Move), (other, Mood::Move)]);
    }

    fn finish(mut self) -> Vec<Scene> {
        self.done.extend(0..self.values.len());
        self.tell(Line::Sorted, &[]);
        self.scenes
    }

    fn is_in_place(&mut self, place: usize) {
        self.done.push(self.order[place]);
        self.tell(Line::InPlace(self.word(place)), &[]);
    }
}

pub fn bubble(values: &[u8]) -> Vec<Scene> {
    let mut bars = Bars::new(values);
    for last in (1..values.len()).rev() {
        let mut is_sorted = true;
        for place in 0..last {
            bars.compare(place, place + 1);
            if bars.at(place) > bars.at(place + 1) {
                bars.swap(place, place + 1);
                is_sorted = false;
            }
        }
        if is_sorted {
            break;
        }
        bars.is_in_place(last);
    }
    bars.finish()
}

pub fn insertion(values: &[u8]) -> Vec<Scene> {
    let mut bars = Bars::new(values);
    for next in 1..values.len() {
        bars.tell(Line::Take(bars.word(next)), &[(next, Mood::Pick)]);
        let mut place = next;
        while place > 0 && bars.at(place - 1) > bars.at(place) {
            let line = Line::Shift(bars.word(place - 1));
            bars.order.swap(place - 1, place);
            place -= 1;
            bars.tell(line, &[(place, Mood::Pick), (place + 1, Mood::Move)]);
        }
        bars.tell(Line::PutIn(bars.word(place)), &[(place, Mood::Done)]);
    }
    bars.finish()
}

pub fn selection(values: &[u8]) -> Vec<Scene> {
    let mut bars = Bars::new(values);
    for first in 0..values.len().saturating_sub(1) {
        let mut least = first;
        for place in first + 1..values.len() {
            let line = Line::Compare(bars.word(least), bars.word(place));
            bars.tell(line, &[(least, Mood::Pick), (place, Mood::Look)]);
            if bars.at(place) < bars.at(least) {
                least = place;
                bars.tell(Line::Smallest(bars.word(least)), &[(least, Mood::Pick)]);
            }
        }
        if least != first {
            bars.swap(first, least);
        }
        bars.is_in_place(first);
    }
    bars.finish()
}

pub fn quick(values: &[u8]) -> Vec<Scene> {
    let mut bars = Bars::new(values);
    let mut waiting = vec![(0, values.len())];
    while let Some((first, end)) = waiting.pop() {
        if end - first < 2 {
            if first < end {
                bars.done.push(bars.order[first]);
            }
            continue;
        }
        let pivot = end - 1;
        bars.tell(Line::Pivot(bars.word(pivot)), &[(pivot, Mood::Pick)]);
        let mut small = first;
        for place in first..pivot {
            let line = Line::Compare(bars.word(place), bars.word(pivot));
            bars.tell(line, &[(place, Mood::Look), (pivot, Mood::Pick)]);
            if bars.at(place) < bars.at(pivot) {
                if place != small {
                    bars.swap(small, place);
                }
                small += 1;
            }
        }
        if small != pivot {
            bars.swap(small, pivot);
        }
        bars.is_in_place(small);
        waiting.push((small + 1, end));
        waiting.push((first, small));
    }
    bars.finish()
}

pub fn merge(values: &[u8]) -> Vec<Scene> {
    let mut bars = Bars::new(values);
    bars.done.push(usize::MAX);
    bars.scenes.clear();
    bars.tell(Line::Split, &[]);
    let count = values.len();
    let mut wide = 1;
    while wide < count {
        for first in (0..count).step_by(wide * 2) {
            let (middle, end) = ((first + wide).min(count), (first + wide * 2).min(count));
            if middle < end {
                join(&mut bars, first, middle, end);
            }
        }
        wide *= 2;
    }
    bars.finish()
}

/// Two parts that are in order become one, going through the row below.
fn join(bars: &mut Bars<'_>, first: usize, middle: usize, end: usize) {
    let mut low = vec![None; bars.order.len()];
    let (mut left, mut right) = (first, middle);
    let mut joined = Vec::new();
    for column in first..end {
        let is_left = right == end || (left < middle && bars.at(left) <= bars.at(right));
        if left < middle && right < end {
            let line = Line::Compare(bars.word(left), bars.word(right));
            bars.tell_in(line, &[(left, Mood::Look), (right, Mood::Look)], &low);
        }
        let from = if is_left { left } else { right };
        if is_left {
            left += 1
        } else {
            right += 1
        }
        low[from] = Some(column);
        joined.push(bars.order[from]);
        bars.tell_in(Line::Take(bars.word(from)), &[(from, Mood::Move)], &low);
    }
    bars.order.splice(first..end, joined);
    let tones: Vec<_> = (first..end).map(|place| (place, Mood::Done)).collect();
    let words = (first..end).map(|place| bars.word(place)).collect::<Vec<_>>().join(", ");
    bars.tell(Line::Joined(words), &tones);
}

/// As insertion, but first between the ones that are far.
pub fn shell(values: &[u8]) -> Vec<Scene> {
    let mut bars = Bars::new(values);
    let mut gap = values.len() / 2;
    while gap > 0 {
        bars.tell(Line::Gap(gap.to_string()), &[]);
        for next in gap..values.len() {
            let mut place = next;
            while place >= gap {
                bars.compare(place - gap, place);
                if bars.at(place - gap) <= bars.at(place) {
                    break;
                }
                bars.swap(place - gap, place);
                place -= gap;
            }
        }
        gap /= 2;
    }
    bars.finish()
}

/// As bubble, to one side and then to the other.
pub fn cocktail(values: &[u8]) -> Vec<Scene> {
    let mut bars = Bars::new(values);
    let (mut first, mut last) = (0, values.len().saturating_sub(1));
    while first < last {
        let mut is_sorted = true;
        for is_back in [false, true] {
            if first >= last {
                break;
            }
            let mut places: Vec<_> = (first..last).collect();
            if is_back {
                places.reverse();
            }
            for place in places {
                bars.compare(place, place + 1);
                if bars.at(place) > bars.at(place + 1) {
                    bars.swap(place, place + 1);
                    is_sorted = false;
                }
            }
            bars.is_in_place(if is_back { first } else { last });
            if is_sorted {
                return bars.finish();
            }
            if is_back { first += 1 } else { last -= 1 }
        }
    }
    bars.finish()
}
