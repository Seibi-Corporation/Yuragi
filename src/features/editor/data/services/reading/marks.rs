//! The small things that all these texts have.

/// How the ones of `PlantUML` start.
pub(super) const PLANT: &str = "@startuml";

/// The lines with their number, without comments nor the marks around a block
/// of code.
pub(super) fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().map(|(index, line)| {
        let line = line.split_once(COMMENT).map_or(line, |(line, _)| line).trim();
        let is_fence = line.starts_with(FENCE) || line == RULE;
        (index + 1, if is_fence { "" } else { line })
    })
}

const COMMENT: &str = "%%";
const FENCE: &str = "```";
const RULE: &str = "---";

/// Words for a person: without quotes, and with real new lines.
pub(super) fn words(text: &str) -> String {
    let text = text.trim();
    let bare = text.strip_prefix(QUOTE).and_then(|text| text.strip_suffix(QUOTE)).unwrap_or(text);
    let mut words = String::new();
    let mut rest = bare;
    // `<br>`, `<br/>` and `\n` written with two letters.
    while let Some(place) = rest.find(['<', '\\']) {
        words.push_str(&rest[..place]);
        rest = &rest[place..];
        let low: String = rest.chars().take(6).collect::<String>().to_lowercase();
        let tag = low.strip_prefix('<').and_then(|low| low.find('>').map(|end| (low, end)));
        let is_break = |(low, end): (&str, usize)| {
            (low[..end].trim_end_matches('/').trim() == "br").then_some(end + 2)
        };
        let is_letter = low.strip_prefix('\\').is_some_and(|low| low.starts_with('n'));
        let taken = tag.and_then(is_break).or_else(|| is_letter.then_some(2));
        if let Some(taken) = taken {
            words.push('\n');
            rest = &rest[taken..];
        } else {
            let first = rest.chars().next().map_or(0, char::len_utf8);
            words.push_str(&rest[..first]);
            rest = &rest[first..];
        }
    }
    words.push_str(rest);
    // The signs that Mermaid cannot have inside of quotes.
    words
        .replace("#quot;", "\"")
        .replace("#lt;", "<")
        .replace("#gt;", ">")
        .replace("#amp;", "&")
        .replace("#35;", "#")
}

/// The first word in lower case, and what is after it. Where a letter gets
/// longer in lower case, the place of the rest is still the right one.
pub(super) fn first<'a>(line: &'a str, ends: &[char]) -> (String, &'a str) {
    let end = line.find(ends).unwrap_or(line.len());
    (line[..end].to_lowercase(), line[end..].trim())
}

pub(super) const QUOTE: char = '\u{22}';

/// What is after the first word, when the first word is this one, without
/// minding the capitals.
pub(super) fn after<'a>(line: &'a str, word: &str) -> Option<&'a str> {
    let (first, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    (first.to_lowercase() == word).then(|| rest.trim())
}

/// `"A long name" as X`, or `X as A long name`, or only `X`. Gives the short
/// one and the long one.
pub(super) fn alias(text: &str) -> (String, String) {
    let text = text.trim();
    let quoted = text.strip_prefix(QUOTE).and_then(|rest| rest.split_once(QUOTE));
    if let Some((long, rest)) = quoted {
        let short = after(rest.trim(), "as").map_or(long, |short| short);
        return (short.trim().to_owned(), words(long));
    }
    let low = text.to_lowercase();
    if let Some(place) = low.find(AS).filter(|_| low.len() == text.len()) {
        let (short, long) = (&text[..place], &text[place + AS.len()..]);
        return (short.trim().to_owned(), words(long));
    }
    (text.to_owned(), words(text))
}

const AS: &str = " as ";
