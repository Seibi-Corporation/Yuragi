use super::{CompileProblem, CompileProblemKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordKind {
    Number(u64),
    /// Between double quotes.
    Text(String),
    Name(String),
    /// A word of the language, in its English form.
    Key(&'static str),
    Sign(&'static str),
    /// The end of a line, or a semicolon.
    End,
}

/// A word of a program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    /// From one.
    pub line: usize,
    pub kind: WordKind,
    /// As it was written.
    pub text: String,
}

/// Each word can be written in English or in Spanish.
const KEYS: [(&str, &str); 16] = [
    ("if", "si"),
    ("else", "sino"),
    ("while", "mientras"),
    ("repeat", "repite"),
    ("show", "muestra"),
    ("print", "escribe"),
    ("function", "funcion"),
    ("function", "función"),
    ("return", "regresa"),
    ("break", "sal"),
    ("stop", "alto"),
    ("read", "lee"),
    ("and", "ademas"),
    ("and", "además"),
    ("or", "ó"),
    ("not", "no"),
];

/// The long ones first, or the short ones would take a part of them.
const SIGNS: [&str; 27] = [
    "==", "!=", "<=", ">=", "<<", ">>", "&&", "||", "+", "-", "*", "/", "%", "&", "|", "^", "~",
    "!", "<", ">", "=", "(", ")", "{", "}", "[", "]",
];
const COMMENTS: [&str; 2] = ["//", "#"];
const QUOTE: char = '\'';
const QUOTES: char = '\u{22}';

impl Word {
    /// All the words of a text.
    pub(super) fn all(text: &str) -> Result<Vec<Self>, CompileProblem> {
        let mut words = Vec::new();
        for (line, text) in (1..).zip(text.lines()) {
            let mut rest = text.trim_start();
            while !rest.is_empty() && !COMMENTS.iter().any(|mark| rest.starts_with(mark)) {
                let (kind, after) = first(rest).map_err(|kind| CompileProblem { line, kind })?;
                let text = rest[..rest.len() - after.len()].to_owned();
                words.push(Self { line, kind, text });
                rest = after.trim_start();
            }
            words.push(Self { line, kind: WordKind::End, text: String::new() });
        }
        Ok(words)
    }

    /// The words of the language as they are in Spanish, when the program has
    /// any that is only in Spanish.
    pub(super) fn language(words: &[Self]) -> fn(&'static str) -> &'static str {
        let is_spanish = |word: &Self| matches!(word.kind, WordKind::Key(key) if word.text.to_lowercase() != key);
        if words.iter().any(is_spanish) { spanish } else { |key| key }
    }
}

fn spanish(key: &'static str) -> &'static str {
    // The last one has its accent.
    KEYS.iter().rev().find(|(english, _)| *english == key).map_or(key, |(_, spanish)| spanish)
}

/// The first word of a line, and the rest of it.
fn first(text: &str) -> Result<(WordKind, &str), CompileProblemKind> {
    let Some(letter) = text.chars().next() else { return Ok((WordKind::End, text)) };
    if letter == ';' {
        return Ok((WordKind::End, &text[1..]));
    }
    if letter == ',' {
        return Ok((WordKind::Sign(","), &text[1..]));
    }
    if letter == QUOTES {
        let (inside, rest) = text[1..].split_once(QUOTES).ok_or(CompileProblemKind::NotClosed)?;
        return Ok((WordKind::Text(inside.to_owned()), rest));
    }
    if letter == QUOTE {
        let mut letters = text[1..].char_indices();
        let inside = letters.next().ok_or(CompileProblemKind::NotClosed)?;
        let (end, _) =
            letters.next().filter(|one| one.1 == QUOTE).ok_or(CompileProblemKind::NotClosed)?;
        return Ok((WordKind::Number(u32::from(inside.1).into()), &text[end + 2..]));
    }
    let is_word = |letter: char| letter.is_alphanumeric() || letter == '_';
    let end = text.find(|letter| !is_word(letter)).unwrap_or(text.len());
    let (word, rest) = text.split_at(end);
    if letter.is_ascii_digit() {
        let number = number(word).ok_or_else(|| CompileProblemKind::Unexpected(word.to_owned()))?;
        return Ok((WordKind::Number(number), rest));
    }
    if end > 0 {
        let word = word.to_lowercase();
        let key = KEYS.iter().find(|(english, spanish)| [*english, *spanish].contains(&&*word));
        let kind = key.map_or(WordKind::Name(word.clone()), |(english, _)| WordKind::Key(english));
        return Ok((kind, rest));
    }
    let sign = SIGNS.iter().find(|sign| text.starts_with(**sign));
    let sign = sign.ok_or_else(|| CompileProblemKind::Unexpected(letter.to_string()))?;
    Ok((WordKind::Sign(sign), &text[sign.len()..]))
}

/// In ten, or in sixteen and two as `0x1f` and `0b101`.
fn number(word: &str) -> Option<u64> {
    if let Some(digits) = word.strip_prefix("0x") {
        return u64::from_str_radix(digits, 16).ok();
    }
    if let Some(digits) = word.strip_prefix("0b") {
        return u64::from_str_radix(digits, 2).ok();
    }
    word.parse().ok()
}
