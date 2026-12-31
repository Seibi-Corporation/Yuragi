//! The boxes of an MP4 file, one inside of another. Each one starts with its
//! size and its name.

/// A box with what it has inside.
pub fn boxed(name: &str, inside: &[&[u8]]) -> Vec<u8> {
    let size: usize = inside.iter().map(|part| part.len()).sum::<usize>() + HEAD;
    let mut all = Vec::with_capacity(size);
    all.extend(number(size));
    all.extend(name.as_bytes());
    for part in inside {
        all.extend_from_slice(part);
    }
    all
}

/// The same, with a version and some marks.
pub fn full(name: &str, marks: u32, inside: &[&[u8]]) -> Vec<u8> {
    let marks = marks.to_be_bytes();
    let mut all: Vec<&[u8]> = vec![&marks];
    all.extend(inside);
    boxed(name, &all)
}

pub const HEAD: usize = 8;

pub fn number(value: usize) -> [u8; 4] {
    u32::try_from(value).unwrap_or(u32::MAX).to_be_bytes()
}

pub fn numbers(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|value| value.to_be_bytes()).collect()
}

pub fn shorts(values: &[u16]) -> Vec<u8> {
    values.iter().flat_map(|value| value.to_be_bytes()).collect()
}

/// Nothing is turned and nothing is larger.
pub const STRAIGHT: [u32; 9] = [0x1_0000, 0, 0, 0, 0x1_0000, 0, 0, 0, 0x4000_0000];

/// The pictures, and what has to be known to see them.
pub fn picture_entry([width, height]: [u16; 2], [first, second]: &[Vec<u8>; 2]) -> Vec<u8> {
    let look = |index: usize| first.get(index).copied().unwrap_or_default();
    let size = |piece: &[u8]| u16::try_from(piece.len()).unwrap_or_default().to_be_bytes();
    let how = [1, look(1), look(2), look(3), 0xff, 0xe1];
    // Four colors in each group, and eight bits in each one.
    let more = [0xfd, 0xf8, 0xf8, 0];
    let more: &[u8] = if look(1) >= HIGH { &more } else { &[] };
    let how = boxed("avcC", &[&how, &size(first), first, &[1], &size(second), second, more]);
    let colors = boxed("colr", &[b"nclx", &shorts(&[1, 1, 1]), &[0]]);
    let start = [&[0; 6][..], &shorts(&[1]), &[0; 16], &shorts(&[width, height])].concat();
    let start = [&start[..], &numbers(&[DPI, DPI, 0]), &shorts(&[1]), &[0; 32]].concat();
    boxed("avc1", &[&start, &shorts(&[0x18, 0xffff]), &how, &colors])
}

const HIGH: u8 = 100;
const DPI: u32 = 0x48_0000;

/// The sound, and what has to be known to hear it.
pub fn sound_entry(sides: u16, rate: u32, bits: u32, about: &[u8]) -> Vec<u8> {
    let about = described(5, &[about]);
    let bits = bits.to_be_bytes();
    let how = described(4, &[&[0x40, 0x15, 0, 0, 0], &bits, &bits, &about]);
    let all = described(3, &[&[0, 0, 0], &how, &described(6, &[&[2]])]);
    let how = full("esds", 0, &[&all]);
    let start = [&[0; 6][..], &shorts(&[1]), &[0; 8], &shorts(&[sides, 16, 0, 0])].concat();
    boxed("mp4a", &[&start, &(rate << 16).to_be_bytes(), &how])
}

/// A small box of another kind, that only this part of the file has.
fn described(kind: u8, inside: &[&[u8]]) -> Vec<u8> {
    let inside = inside.concat();
    let size = u8::try_from(inside.len()).unwrap_or_default();
    [&[kind, size][..], &inside].concat()
}
