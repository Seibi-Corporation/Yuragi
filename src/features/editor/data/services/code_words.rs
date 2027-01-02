//! What each word of some code is, whatever its language is: enough to read it
//! better, and not to know if it is right.

/// The kinds of words that have their own color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodeWord {
    Plain,
    /// The ones of the language, as `if`.
    Order,
    /// What is between quotes, and the numbers.
    Value,
    /// The names of types, that begin with a large letter.
    Kind,
    Note,
}

pub struct CodeWords;

/// A tab is as wide as this many letters.
const TAB: usize = 4;

/// Something that goes on in the next lines, and how it ends.
type Open = Option<(CodeWord, &'static str)>;

impl CodeWords {
    /// The lines, with their tabs as spaces.
    #[must_use]
    pub fn lines(code: &str) -> Vec<String> {
        let wide = |line: &str| {
            let letters = line.chars();
            letters
                .flat_map(|one| {
                    let (one, times) = if one == '\t' { (' ', TAB) } else { (one, 1) };
                    std::iter::repeat_n(one, times)
                })
                .collect()
        };
        code.lines().map(wide).collect()
    }

    /// Each piece of each line. Together they are all of it.
    #[must_use]
    pub fn read(lines: &[String]) -> Vec<Vec<(CodeWord, &str)>> {
        let mut open: Open = None;
        let mut all = Vec::with_capacity(lines.len());
        for line in lines {
            let (mut rest, mut found) = (line.as_str(), Vec::new());
            while !rest.is_empty() {
                let (word, long) = match open {
                    Some((word, close)) => {
                        let end = rest.find(close).map(|end| end + close.len());
                        open = open.filter(|_| end.is_none());
                        (word, end.unwrap_or(rest.len()))
                    }
                    None => piece(rest, &mut open),
                };
                let (now, next) = rest.split_at(long);
                found.push((word, now));
                rest = next;
            }
            all.push(found);
        }
        all
    }
}

/// The first piece of a line, and how long it is.
fn piece(rest: &str, open: &mut Open) -> (CodeWord, usize) {
    for (start, close) in LONG {
        if let Some(inside) = rest.strip_prefix(start) {
            let end = inside.find(close);
            let word = if start == close { CodeWord::Value } else { CodeWord::Note };
            if end.is_none() {
                *open = Some((word, close));
            }
            return (word, end.map_or(rest.len(), |end| start.len() + end + close.len()));
        }
    }
    let is_note = |mark: &&str| {
        // In some languages `#` is for other things, and a letter goes after it.
        let after = rest.strip_prefix(*mark);
        after.is_some_and(|after| {
            mark.len() > 1 || after.chars().next().is_none_or(char::is_whitespace)
        })
    };
    if NOTES.iter().any(|mark| is_note(mark)) {
        return (CodeWord::Note, rest.len());
    }
    let Some(first) = rest.chars().next() else { return (CodeWord::Plain, 0) };
    if matches!(first, '"' | '\'' | '`') {
        return quoted(rest, first);
    }
    let until =
        |is_part: fn(char) -> bool| rest.find(|one: char| !is_part(one)).unwrap_or(rest.len());
    if first.is_ascii_digit() {
        return (CodeWord::Value, until(|one| one.is_alphanumeric() || matches!(one, '.' | '_')));
    }
    if first.is_alphabetic() || first == '_' {
        let long = until(|one| one.is_alphanumeric() || one == '_');
        return (named(&rest[..long]), long);
    }
    let is_start = |one: char| {
        one.is_alphanumeric() || matches!(one, '_' | '"' | '\'' | '`' | '/' | '#' | '-' | '<' | '(')
    };
    let after = first.len_utf8();
    (CodeWord::Plain, rest[after..].find(is_start).map_or(rest.len(), |end| after + end))
}

fn named(name: &str) -> CodeWord {
    let is_large = name.chars().all(|one| !one.is_lowercase());
    if ORDERS.contains(&name) || (is_large && QUERIES.contains(&name.to_lowercase().as_str())) {
        CodeWord::Order
    } else if name.starts_with(char::is_uppercase) {
        CodeWord::Kind
    } else {
        CodeWord::Plain
    }
}

/// Up to the same quote, without the ones that are marked. One alone is not a
/// text: it can be the one of a word.
fn quoted(rest: &str, quote: char) -> (CodeWord, usize) {
    let mut is_marked = false;
    for (place, one) in rest.char_indices().skip(1) {
        if is_marked {
            is_marked = false;
        } else if one == '\\' {
            is_marked = true;
        } else if one == quote {
            return (CodeWord::Value, place + quote.len_utf8());
        }
    }
    if quote == '\'' { (CodeWord::Plain, 1) } else { (CodeWord::Value, rest.len()) }
}

/// The ones that can go over several lines.
const LONG: [(&str, &str); 5] =
    [("/*", "*/"), ("<!--", "-->"), ("(*", "*)"), ("\"\"\"", "\"\"\""), ("'''", "'''")];
const NOTES: [&str; 3] = ["//", "#", "--"];
/// Of the languages that are used the most. Some are a common word in another
/// one, and that is only a color.
const ORDERS: [&str; 86] = [
    "abstract",
    "and",
    "as",
    "async",
    "await",
    "bool",
    "boolean",
    "break",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "crate",
    "def",
    "default",
    "del",
    "do",
    "double",
    "elif",
    "else",
    "enum",
    "except",
    "export",
    "extends",
    "false",
    "final",
    "finally",
    "float",
    "fn",
    "for",
    "from",
    "func",
    "function",
    "go",
    "if",
    "impl",
    "implements",
    "import",
    "in",
    "int",
    "interface",
    "is",
    "lambda",
    "let",
    "long",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "namespace",
    "new",
    "nil",
    "not",
    "null",
    "or",
    "package",
    "pass",
    "private",
    "protected",
    "pub",
    "public",
    "raise",
    "return",
    "self",
    "static",
    "string",
    "struct",
    "super",
    "switch",
    "this",
    "throw",
    "trait",
    "true",
    "try",
    "type",
    "use",
    "using",
    "var",
    "void",
    "where",
    "while",
    "with",
    "yield",
];
/// The ones that are written with large letters.
const QUERIES: [&str; 31] = [
    "select", "from", "where", "insert", "into", "values", "update", "set", "delete", "create",
    "table", "drop", "alter", "join", "left", "right", "inner", "on", "group", "order", "by",
    "having", "limit", "and", "or", "not", "null", "as", "in", "primary", "key",
];
