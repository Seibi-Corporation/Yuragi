use super::super::models::{Diagram, ObjectId};
use crate::core::l10n::YuragiSearch;

/// Something that has the words, and the page where it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub page: usize,
    pub id: ObjectId,
}

/// Looks for words in what a document says, and changes them.
pub struct Seeking;

impl Seeking {
    /// In the order of the pages and, in each one, as people read: in rows.
    #[must_use]
    pub fn all(diagram: &Diagram, words: &str) -> Vec<Found> {
        if words.trim().is_empty() {
            return Vec::new();
        }
        let mut found = Vec::new();
        for (page, (_, content)) in diagram.contents().iter().enumerate() {
            let has = |text: &str| !Self::places(text, words).is_empty();
            let mut shapes: Vec<_> = content
                .shapes()
                .iter()
                .filter(|shape| {
                    has(&shape.text)
                        || shape.tech.as_ref().is_some_and(|tech| has(&tech.name))
                        || has(&shape.name)
                })
                .map(|shape| (shape.frame.min, shape.id))
                .collect();
            shapes.sort_by(|(one, _), (two, _)| {
                one.y.total_cmp(&two.y).then(one.x.total_cmp(&two.x))
            });
            found.extend(shapes.into_iter().map(|(_, id)| Found { page, id }));
            let lines = content.connectors().iter().filter(|one| {
                let look = &one.look;
                [&look.words, &look.start_words, &look.end_words].into_iter().any(|text| has(text))
            });
            found.extend(lines.map(|one| Found { page, id: one.id }));
        }
        found
    }

    /// Changes the words in what was found in the page in use.
    pub fn replace(diagram: &mut Diagram, ids: &[ObjectId], words: &str, with: &str) {
        let change = |text: &mut String| {
            if let Some(new) = Self::replaced(text, words, with) {
                *text = new;
            }
        };
        for id in ids {
            if let Some(shape) = diagram.shape_mut(*id) {
                change(&mut shape.text);
                change(&mut shape.name);
                if let Some(tech) = &mut shape.tech {
                    change(&mut tech.name);
                }
            } else if let Some(one) = diagram.connector_mut(*id) {
                let look = &mut one.look;
                for text in [&mut look.words, &mut look.start_words, &mut look.end_words] {
                    change(text);
                }
            }
        }
    }

    /// `None` when the words are not there.
    #[must_use]
    pub fn replaced(text: &str, words: &str, with: &str) -> Option<String> {
        let places = Self::places(text, words);
        let mut new = String::new();
        let mut last = 0;
        for (start, end) in &places {
            new.push_str(&text[last..*start]);
            new.push_str(with);
            last = *end;
        }
        new.push_str(&text[last..]);
        (!places.is_empty()).then_some(new)
    }

    /// Where the words begin and end, without minding capitals or accents.
    fn places(text: &str, words: &str) -> Vec<(usize, usize)> {
        let plain = |letter: char| YuragiSearch::letter(letter);
        let words: Vec<_> = words.trim().chars().map(plain).collect();
        let letters: Vec<_> = text.char_indices().collect();
        let mut places = Vec::new();
        let mut from = 0;
        while !words.is_empty() && from + words.len() <= letters.len() {
            let here = letters[from..from + words.len()].iter().map(|(_, letter)| plain(*letter));
            if here.eq(words.iter().copied()) {
                let end = letters.get(from + words.len()).map_or(text.len(), |(place, _)| *place);
                places.push((letters[from].0, end));
                from += words.len();
            } else {
                from += 1;
            }
        }
        places
    }
}
