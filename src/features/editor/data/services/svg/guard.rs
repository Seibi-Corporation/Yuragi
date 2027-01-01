//! What is looked at before a drawing is read. What reads it trusts the code,
//! and a wrong one would leave the app without an answer.

use std::collections::HashMap;

use usvg::roxmltree::{Document, Node};

/// The attributes that say places and sizes.
const MEASURES: [&str; 18] = [
    "d",
    "points",
    "transform",
    "viewBox",
    "x",
    "y",
    "width",
    "height",
    "r",
    "rx",
    "ry",
    "cx",
    "cy",
    "x1",
    "y1",
    "x2",
    "y2",
    "stroke-width",
];
/// No drawing needs a number with more figures before its point.
const MOST_FIGURES: i64 = 9;
/// Groups inside groups.
const DEEPEST: usize = 200;
/// Its elements, with the ones that are used again.
const MOST_ELEMENTS: usize = 200_000;
const USE: &str = "use";
const HREF: &str = "href";
const ID: &str = "id";

/// It can be read in a moment.
pub fn is_safe(document: &Document<'_>) -> bool {
    let root = document.root_element();
    if !is_shallow(root) {
        return false;
    }
    let mut ids = HashMap::new();
    for node in root.descendants().filter(Node::is_element) {
        if let Some(id) = node.attribute(ID) {
            ids.insert(id, node);
        }
        let is_measure = |name: &str| MEASURES.contains(&name);
        let mut measures = node.attributes().filter(|one| is_measure(one.name()));
        if measures.any(|one| has_huge_number(one.value())) {
            return false;
        }
    }
    weight(root, &ids, &mut HashMap::new(), 0).is_some_and(|weight| weight <= MOST_ELEMENTS)
}

/// Without calling itself: this is what looks for something too deep.
fn is_shallow(root: Node<'_, '_>) -> bool {
    let mut left = vec![(root, 0)];
    while let Some((node, deep)) = left.pop() {
        if deep > DEEPEST {
            return false;
        }
        left.extend(node.children().filter(Node::is_element).map(|child| (child, deep + 1)));
    }
    true
}

/// How many elements it is when everything that is used again is in its place.
/// Nothing when something uses itself, or there are too many steps.
fn weight<'a, 'input>(
    node: Node<'a, 'input>,
    ids: &HashMap<&str, Node<'a, 'input>>,
    known: &mut HashMap<usize, usize>,
    deep: usize,
) -> Option<usize> {
    let id = node.id().get_usize();
    if let Some(weight) = known.get(&id) {
        return Some(*weight);
    }
    if deep > DEEPEST * 2 {
        return None;
    }
    let mut total: usize = 1;
    for child in node.children().filter(Node::is_element) {
        total = total.saturating_add(weight(child, ids, known, deep + 1)?);
    }
    if node.tag_name().name() == USE {
        let href = node.attributes().find(|one| one.name() == HREF);
        let used = href.and_then(|href| ids.get(href.value().trim().strip_prefix('#')?));
        if let Some(used) = used {
            total = total.saturating_add(weight(*used, ids, known, deep + 1)?);
        }
    }
    known.insert(id, total);
    Some(total)
}

/// A number so large that following its line would never end.
fn has_huge_number(text: &str) -> bool {
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        if !letter.is_ascii_digit() {
            if letter == '.' {
                // What goes after the point never makes it large, but a power
                // does.
                let mut figures = 0;
                while letters.next_if(char::is_ascii_digit).is_some() {
                    figures = 1;
                }
                if power(&mut letters) + figures > MOST_FIGURES {
                    return true;
                }
            }
            continue;
        }
        let mut figures = i64::from(letter != '0');
        while let Some(next) = letters.next_if(char::is_ascii_digit) {
            if figures > 0 || next != '0' {
                figures += 1;
            }
        }
        if letters.next_if_eq(&'.').is_some() {
            while letters.next_if(char::is_ascii_digit).is_some() {}
        }
        if figures + power(&mut letters) > MOST_FIGURES {
            return true;
        }
    }
    false
}

/// The power of ten after a number, when it has one.
fn power(letters: &mut std::iter::Peekable<std::str::Chars<'_>>) -> i64 {
    let mut ahead = letters.clone();
    if !ahead.next().is_some_and(|letter| letter.eq_ignore_ascii_case(&'e')) {
        return 0;
    }
    let is_less = ahead.next_if_eq(&'-').is_some();
    if !is_less {
        ahead.next_if_eq(&'+');
    }
    let mut power: i64 = 0;
    while let Some(digit) = ahead.next_if(char::is_ascii_digit) {
        power = power.saturating_mul(10).saturating_add(i64::from(digit.to_digit(10).unwrap_or(0)));
    }
    *letters = ahead;
    if is_less { 0 } else { power }
}
