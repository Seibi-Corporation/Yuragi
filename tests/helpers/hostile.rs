//! Data that is wrong on purpose, always the same for the same seed.

use std::panic::{AssertUnwindSafe, catch_unwind};

use serde_json::{Value, json};

/// Numbers that look random and are not.
pub struct Chance(u64);

impl Chance {
    pub const fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub const fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        if limit == 0 { 0 } else { (self.0 >> 11) as usize % limit }
    }

    pub fn one<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        &all[self.below(all.len())]
    }
}

/// How many tries of each kind. `YURAGI_HOSTILE=50000` looks much deeper.
pub fn tries(usual: u64) -> std::ops::Range<u64> {
    let asked = std::env::var("YURAGI_HOSTILE").ok().and_then(|text| text.parse().ok());
    0..asked.unwrap_or(usual)
}

/// What breaks a reader the most: signs without a pair, letters of several
/// bytes, and very large numbers.
const WORDS: [&str; 34] = [
    "{",
    "}",
    "[",
    "]",
    "(",
    ")",
    "\"",
    "'",
    "`",
    "<",
    ">",
    "|",
    "-",
    "--",
    "->",
    ":",
    ";",
    ",",
    ".",
    "\n",
    "\t",
    " ",
    "é",
    "ñ",
    "日本",
    "🦊",
    "\u{301}",
    "\u{0}",
    "99999999999999999999",
    "-1",
    "1e39",
    "%%",
    "/*",
    "\\",
];

/// The text with some changes in any place.
pub fn spoil(text: &str, chance: &mut Chance) -> String {
    let mut letters: Vec<char> = text.chars().collect();
    for _ in 0..=chance.below(6) {
        let (from, far) = (chance.below(letters.len() + 1), chance.below(12));
        let to = (from + far).min(letters.len());
        match chance.below(5) {
            0 => {
                letters.drain(from..to);
            }
            1 => letters.truncate(from),
            2 => {
                let again: Vec<char> = letters[from..to].to_vec();
                letters.splice(from..from, again);
            }
            _ => {
                letters.splice(from..from, chance.one(&WORDS).chars());
            }
        }
    }
    letters.into_iter().collect()
}

/// The bytes with some changes.
pub fn spoil_bytes(bytes: &[u8], chance: &mut Chance) -> Vec<u8> {
    let mut bytes = bytes.to_vec();
    for _ in 0..=chance.below(8) {
        let at = chance.below(bytes.len());
        match chance.below(4) {
            0 => bytes.truncate(at),
            _ if bytes.is_empty() => {}
            _ => bytes[at] = chance.below(256) as u8,
        }
    }
    bytes
}

/// Changes some values of a file, which is still a file.
pub fn spoil_values(value: &mut Value, chance: &mut Chance) {
    for _ in 0..=chance.below(2) {
        spoil_one(value, chance);
    }
}

fn spoil_one(value: &mut Value, chance: &mut Chance) {
    let goes_in = chance.below(12) != 0;
    match value {
        Value::Array(all) if goes_in && !all.is_empty() => {
            let at = chance.below(all.len());
            match chance.below(12) {
                0 => {
                    all.remove(at);
                }
                1 => all.push(all[at].clone()),
                _ => spoil_one(&mut all[at], chance),
            }
        }
        Value::Object(all) if goes_in && !all.is_empty() => {
            let name = all.keys().nth(chance.below(all.len())).unwrap().clone();
            if chance.below(14) == 0 {
                all.remove(&name);
            } else {
                spoil_one(all.get_mut(&name).unwrap(), chance);
            }
        }
        Value::Number(_) => {
            let numbers = [
                json!(0),
                json!(-1),
                json!(1),
                json!(7),
                json!(255),
                json!(4_294_967_295_u64),
                json!(u64::MAX),
                json!(1e38),
                json!(-1e38),
                json!(1e-30),
                json!(1e300),
                json!(0.5),
                json!(1_000_000),
            ];
            *value = chance.one(&numbers).clone();
        }
        // Most of them are names that the app knows, and any change is refused.
        Value::String(text) if chance.below(4) == 0 => *text = spoil(text, chance),
        Value::String(_) => {}
        Value::Bool(is) => *is = !*is,
        _ => *value = json!(null),
    }
}

/// More than enough for something so small, also without optimizing.
const SLOWEST: std::time::Duration = std::time::Duration::from_secs(4);

/// Does it, and says with what it broke.
pub fn survive(what: &str, seed: u64, input: &dyn Fn() -> String, act: impl FnOnce()) {
    let begins = std::time::Instant::now();
    if catch_unwind(AssertUnwindSafe(act)).is_err() {
        let input: String = input().chars().take(1500).collect();
        panic!("{what} broke with the seed {seed}:\n{input}");
    }
    // A person would think that the app does not answer.
    let took = begins.elapsed();
    if took > SLOWEST {
        let input: String = input().chars().take(1500).collect();
        panic!("{what} took {took:?} with the seed {seed}:\n{input}");
    }
}
