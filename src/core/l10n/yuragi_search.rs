/// Looks for words as people type them: without minding capitals or accents.
pub struct YuragiSearch;

/// The letters that people type without their mark.
const PLAIN: [(char, char); 7] =
    [('á', 'a'), ('é', 'e'), ('í', 'i'), ('ó', 'o'), ('ú', 'u'), ('ü', 'u'), ('ñ', 'n')];

impl YuragiSearch {
    #[must_use]
    pub fn plain(text: &str) -> String {
        let letters = text.trim().to_lowercase();
        let plain = letters.chars().map(|letter| {
            PLAIN.iter().find(|(marked, _)| *marked == letter).map_or(letter, |(_, plain)| *plain)
        });
        plain.collect()
    }

    /// Every word of the search is in the text, in any order. An empty search
    /// finds everything.
    #[must_use]
    pub fn finds(text: &str, search: &str) -> bool {
        let text = Self::plain(text);
        Self::plain(search).split_whitespace().all(|word| text.contains(word))
    }
}
