//! One channel of a chunk: what each number has that could not be guessed from
//! the ones before. All of it is done with the bits, never with sums of floats, so
//! nothing is rounded and every bit comes back.

use super::bits::{GROUP, pack, packed_size, unpack};

/// The sign of a float.
const SIGN: u32 = 1 << 31;

/// The bits in an order where two floats that are near have near numbers.
const fn ordered(value: f32) -> u32 {
    let bits = value.to_bits();
    if bits & SIGN == 0 { bits | SIGN } else { !bits }
}

const fn float(ordered: u32) -> f32 {
    f32::from_bits(if ordered & SIGN == 0 { !ordered } else { ordered & !SIGN })
}

/// A number with sign, as one that is small when it is near zero.
const fn folded(number: u32) -> u32 {
    let number = number as i32;
    ((number << 1) ^ (number >> 31)) as u32
}

const fn unfolded(number: u32) -> u32 {
    (number >> 1) ^ (number & 1).wrapping_neg()
}

/// How many of the numbers before are looked at to guess the next one: none, the
/// last one, or the way that the last two go.
const ORDERS: [u8; 3] = [0, 1, 2];

const fn guess(order: u8, last: u32, before: u32) -> u32 {
    match order {
        0 => 0,
        1 => last,
        _ => last.wrapping_mul(2).wrapping_sub(before),
    }
}

/// How far each number is from its guess. The first ones have no guess.
fn misses(numbers: &[u32], order: u8) -> Vec<u32> {
    let first = usize::from(order).min(numbers.len());
    (first..numbers.len())
        .map(|at| {
            let before = |back: usize| at.checked_sub(back).map_or(0, |at| numbers[at]);
            numbers[at].wrapping_sub(guess(order, before(1), before(2)))
        })
        .collect()
}

/// Writes it in the way that takes less room: how it was guessed, the zeros that
/// all of them have at their end, the first ones whole, and the rest packed.
pub fn write(values: impl Iterator<Item = f32>, bytes: &mut Vec<u8>) {
    let numbers: Vec<_> = values.map(ordered).collect();
    let ways = ORDERS.map(|order| {
        let misses = misses(&numbers, order);
        let all = misses.iter().fold(0, |all, one| all | one);
        let zeros = if all == 0 { 0 } else { all.trailing_zeros() };
        // With its sign, which stays where it was.
        let small = |miss: u32| folded(((miss as i32) >> zeros) as u32);
        (order, zeros as u8, misses.into_iter().map(small).collect::<Vec<_>>())
    });
    let size = |(order, _, small): &(u8, u8, Vec<u32>)| {
        usize::from(*order) * size_of::<u32>() + packed_size(small)
    };
    let Some((order, zeros, small)) = ways.into_iter().min_by_key(size) else { return };
    bytes.extend([order, zeros]);
    for first in numbers.iter().take(order.into()) {
        bytes.extend(first.to_le_bytes());
    }
    pack(&small, bytes);
}

/// The fewest bytes that so many floats take, when they are all the same.
pub const fn least(count: usize) -> usize {
    2 + count.div_ceil(GROUP)
}

/// Reads `count` floats and moves `bytes` to what comes after them.
pub fn read(bytes: &mut &[u8], count: usize) -> Option<Vec<f32>> {
    let (head, rest) = bytes.split_at_checked(2)?;
    let (order, zeros) = (head[0], u32::from(head[1]));
    if !ORDERS.contains(&order) || zeros >= u32::BITS {
        return None;
    }
    *bytes = rest;
    let first = usize::from(order).min(count);
    let mut numbers = Vec::with_capacity(count);
    for _ in 0..first {
        let (number, rest) = bytes.split_first_chunk()?;
        numbers.push(u32::from_le_bytes(*number));
        *bytes = rest;
    }
    for small in unpack(bytes, count - first)? {
        let before = |back: usize| numbers.len().checked_sub(back).map_or(0, |at| numbers[at]);
        let guess = guess(order, before(1), before(2));
        numbers.push(guess.wrapping_add(unfolded(small) << zeros));
    }
    Some(numbers.into_iter().map(float).collect())
}
