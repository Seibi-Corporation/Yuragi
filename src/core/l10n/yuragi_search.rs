/// Looks for words as people type them: without minding capitals or accents.
pub struct YuragiSearch;

/// The letters that people type without their mark.
const PLAIN: [(char, char); 7] =
    [('á', 'a'), ('é', 'e'), ('í', 'i'), ('ó', 'o'), ('ú', 'u'), ('ü', 'u'), ('ñ', 'n')];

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

    /// Every word of the search is in the text, in any order. An empty search
    /// finds everything.
    #[must_use]
    pub fn finds(text: &str, search: &str) -> bool {
        let text = Self::plain(text);
        Self::plain(search).split_whitespace().all(|word| text.contains(word))
    }
}
