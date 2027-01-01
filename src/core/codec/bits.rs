//! Small numbers, one after another, with only the bits that they need.

/// How many go together. Each group says how many bits its largest one has.
pub const GROUP: usize = 32;

/// How many bits of a number count.
const fn width(number: u32) -> u8 {
    (u32::BITS - number.leading_zeros()) as u8
}

fn width_of(group: &[u32]) -> u8 {
    width(group.iter().fold(0, |all, one| all | one))
}

/// How many bytes `pack` writes, without writing them.
pub fn packed_size(numbers: &[u32]) -> usize {
    let size = |group: &[u32]| 1 + (group.len() * usize::from(width_of(group))).div_ceil(8);
    numbers.chunks(GROUP).map(size).sum()
}

pub fn pack(numbers: &[u32], bytes: &mut Vec<u8>) {
    for group in numbers.chunks(GROUP) {
        let width = width_of(group);
        bytes.push(width);
        let (mut waiting, mut count) = (0_u64, 0);
        for number in group {
            waiting |= u64::from(*number) << count;
            count += u32::from(width);
            while count >= u8::BITS {
                bytes.push(waiting as u8);
                waiting >>= u8::BITS;
                count -= u8::BITS;
            }
        }
        if count > 0 {
            bytes.push(waiting as u8);
        }
    }
}

/// Reads `count` numbers and moves `bytes` to what comes after them. `None` when
/// there are not so many.
pub fn unpack(bytes: &mut &[u8], count: usize) -> Option<Vec<u32>> {
    let mut numbers = Vec::with_capacity(count);
    while numbers.len() < count {
        let (width, rest) = bytes.split_first()?;
        let width = u32::from(*width);
        if width > u32::BITS {
            return None;
        }
        let here = GROUP.min(count - numbers.len());
        let (mut body, rest) = rest.split_at_checked((here * width as usize).div_ceil(8))?;
        *bytes = rest;
        let mask = (1_u64 << width) - 1;
        let (mut waiting, mut ready) = (0_u64, 0);
        for _ in 0..here {
            while ready < width {
                let (byte, rest) = body.split_first()?;
                waiting |= u64::from(*byte) << ready;
                ready += u8::BITS;
                body = rest;
            }
            numbers.push((waiting & mask) as u32);
            waiting >>= width;
            ready -= width;
        }
    }
    Some(numbers)
}
