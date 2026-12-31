use super::super::super::models::{ConnectorLook, ShapeKind, Tip};
use super::super::{Arrange, Toward};
use super::entity_reader::{described, fill};
use super::sketch::Sketch;
use super::{Read, TextProblem, TextProblemKind, marks};

/// The tables that some `CREATE TABLE` make, and how they are joined.
pub(super) fn read(text: &str) -> Read<Sketch> {
    let mut sketch = Sketch::new(Arrange::Flow(Toward::Right));
    let words = tokens(text);
    let mut links: Vec<(usize, String)> = Vec::new();
    let mut place = 0;
    while place < words.len() {
        let is = |at: usize, word: &str| words.get(at).is_some_and(|one| one.is(word));
        if is(place, "create") {
            // `CREATE TEMPORARY TABLE IF NOT EXISTS name (`.
            let Some(table) = (place..words.len().min(place + 4)).find(|at| is(*at, "table"))
            else {
                place += 1;
                continue;
            };
            let mut at = table + 1;
            while ["if", "not", "exists"].iter().any(|word| is(at, word)) {
                at += 1;
            }
            let Some(name) = words.get(at) else { break };
            let node = sketch.node(&name.last_name(), ShapeKind::Table);
            let line = name.line;
            let Some(inside) = inside(&words, at + 1) else {
                return Err(TextProblem { line, kind: TextProblemKind::NotClosed });
            };
            let columns = columns(&words[at + 2..inside], node, &mut links);
            fill(&mut sketch, node, &columns);
            place = inside + 1;
        } else if is(place, "alter") && is(place + 1, "table") {
            let end = (place..words.len()).find(|at| is(*at, ";")).unwrap_or(words.len());
            if let Some(name) = words.get(place + 2) {
                let node = sketch.node(&name.last_name(), ShapeKind::Table);
                links.extend(references(&words[place..end]).map(|table| (node, table)));
            }
            place = end + 1;
        } else {
            place += 1;
        }
    }
    for (from, to) in links {
        let to = sketch.node(&to, ShapeKind::Table);
        let (start, end) = (Tip::ZeroOrMany, Some(Tip::One));
        sketch.link(from, to, ConnectorLook { start, end, ..ConnectorLook::default() });
    }
    Ok(sketch)
}

pub(super) fn is_sql(text: &str) -> bool {
    let words = tokens(text);
    let starts =
        |pair: &[Token]| pair[0].is("create") && pair[1..].iter().any(|one| one.is("table"));
    words.windows(3).any(starts)
}

#[derive(Debug, Clone)]
struct Token {
    text: String,
    line: usize,
}

impl Token {
    fn is(&self, word: &str) -> bool {
        self.text.eq_ignore_ascii_case(word)
    }

    /// `shop.people` is `people`.
    fn last_name(&self) -> String {
        self.text.rsplit('.').next().unwrap_or_default().to_owned()
    }
}

/// The words, the signs, and nothing of the comments.
fn tokens(text: &str) -> Vec<Token> {
    let mut found: Vec<Token> = Vec::new();
    let mut is_comment = false;
    for (index, line) in text.lines().enumerate() {
        let line = line.split_once(COMMENT).map_or(line, |(line, _)| line);
        let mut word = String::new();
        let mut quote: Option<char> = None;
        let mut push = |text: &str| {
            if !text.is_empty() {
                found.push(Token { text: text.to_owned(), line: index + 1 });
            }
        };
        let letters: Vec<char> = line.chars().collect();
        let mut at = 0;
        while let Some(letter) = letters.get(at).copied() {
            let next = letters.get(at + 1).copied();
            at += 1;
            if is_comment {
                if letter == '*' && next == Some('/') {
                    is_comment = false;
                    at += 1;
                }
                continue;
            }
            if let Some(end) = quote {
                if letter == end {
                    quote = None;
                } else {
                    word.push(letter);
                }
                continue;
            }
            match letter {
                '/' if next == Some('*') => is_comment = true,
                marks::QUOTE | '`' | '\'' => quote = Some(letter),
                '[' => quote = Some(']'),
                '(' | ')' | ',' | ';' => {
                    push(&std::mem::take(&mut word));
                    push(&letter.to_string());
                }
                letter if letter.is_whitespace() => push(&std::mem::take(&mut word)),
                letter => word.push(letter),
            }
        }
        push(&word);
    }
    found
}

const COMMENT: &str = "--";

/// Where the parenthesis that opens here closes.
fn inside(words: &[Token], open: usize) -> Option<usize> {
    if !words.get(open)?.is("(") {
        return None;
    }
    let mut depth = 0;
    for (index, word) in words.iter().enumerate().skip(open) {
        depth += i32::from(word.is("(")) - i32::from(word.is(")"));
        if depth == 0 {
            return Some(index);
        }
    }
    None
}

fn columns(words: &[Token], node: usize, links: &mut Vec<(usize, String)>) -> Vec<String> {
    let mut depth = 0;
    let parts = words.split(|word| {
        depth += i32::from(word.is("(")) - i32::from(word.is(")"));
        depth == 0 && word.is(",")
    });
    let mut keys: Vec<String> = Vec::new();
    let mut found: Vec<(String, String, Vec<&'static str>)> = Vec::new();
    for part in parts.filter(|part| !part.is_empty()) {
        links.extend(references(part).map(|table| (node, table)));
        let has = |a: &str, b: &str| part.windows(2).any(|pair| pair[0].is(a) && pair[1].is(b));
        let is_primary = has("primary", "key");
        let is_rule = ["constraint", "primary", "foreign", "unique", "key", "index", "check"];
        if is_rule.iter().any(|word| part[0].is(word)) {
            if is_primary {
                keys.extend(names(part));
            }
            if has("foreign", "key") {
                for name in names(part) {
                    if let Some((_, _, marks)) = found.iter_mut().find(|one| one.0 == name) {
                        marks.push("fk");
                    }
                }
            }
            continue;
        }
        // The kind can have a size: `varchar(80)`.
        let mut kind = part.get(1).map_or_else(String::new, |one| one.text.clone());
        if part.get(2).is_some_and(|one| one.is("("))
            && let Some(end) = inside(part, 2)
        {
            kind.extend(part[2..=end].iter().map(|one| one.text.as_str()));
        }
        let mut marks = Vec::new();
        if is_primary {
            marks.push("pk");
        }
        if part.iter().any(|one| one.is("references")) {
            marks.push("fk");
        }
        found.push((part[0].text.clone(), kind.to_lowercase(), marks));
    }
    let written = found.into_iter().map(|(name, kind, mut marks)| {
        if keys.contains(&name) && !marks.contains(&"pk") {
            marks.insert(0, "pk");
        }
        described(&name, &kind, &marks)
    });
    written.collect()
}

/// The names in the first parentheses of a rule.
fn names(part: &[Token]) -> Vec<String> {
    let Some(open) = part.iter().position(|one| one.is("(")) else { return Vec::new() };
    let end = inside(part, open).unwrap_or(part.len());
    let names = part[open + 1..end].iter().filter(|one| !one.is(","));
    names.map(|one| one.text.clone()).collect()
}

fn references(words: &[Token]) -> impl Iterator<Item = String> {
    words.windows(2).filter(|pair| pair[0].is("references")).map(|pair| pair[1].last_name())
}
