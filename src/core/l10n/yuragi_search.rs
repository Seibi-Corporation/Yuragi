/// Looks for words as people type them: without minding capitals or accents.
pub struct YuragiSearch;

/// The letters that people type without their mark.
const PLAIN: [(char, char); 7] =
    [('á', 'a'), ('é', 'e'), ('í', 'i'), ('ó', 'o'), ('ú', 'u'), ('ü', 'u'), ('ñ', 'n')];

/// Longer than any name.
const LONGEST: usize = 1000;

impl YuragiSearch {
    #[must_use]
    pub fn plain(text: &str) -> String {
        let letters = text.trim().to_lowercase();
        letters.chars().map(Self::letter).collect()
    }

    /// The same for one letter, that is always one.
    #[must_use]
    pub fn letter(letter: char) -> char {
        let mut small = letter.to_lowercase();
        let letter = small.next().filter(|_| small.next().is_none()).unwrap_or(letter);
        PLAIN.iter().find(|(marked, _)| *marked == letter).map_or(letter, |(_, plain)| *plain)
    }

    /// How well a text answers a search: the least is the best. What begins with
    /// it goes first, then where a word begins with it. Nothing when it does not
    /// have all its words.
    #[must_use]
    pub fn rank(text: &str, search: &str) -> Option<usize> {
        let (text, search) = (Self::plain(text), Self::plain(search));
        let words: Vec<_> = search.split_whitespace().collect();
        if !words.iter().all(|word| text.contains(word)) {
            return None;
        }
        let begins = |word: &&str| text.split_whitespace().any(|one| one.starts_with(*word));
        let worth = if text == search {
            0
        } else if text.starts_with(&search) {
            1
        } else if words.iter().all(begins) {
            2
        } else {
            3
        };
        // Between two that are as good, the short one.
        Some(worth * LONGEST + text.len().min(LONGEST - 1))
    }

    /// Every word of the search is in the text, in any order. An empty search
    /// finds everything.
    #[must_use]
    pub fn finds(text: &str, search: &str) -> bool {
        let text = Self::plain(text);
        Self::plain(search).split_whitespace().all(|word| text.contains(word))
    }
}
