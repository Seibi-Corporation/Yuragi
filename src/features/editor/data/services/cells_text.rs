/// What a memory has, written as people write it: in hexadecimal, with spaces.
pub struct CellsText;

const BETWEEN: char = ' ';
const HEXADECIMAL: u32 = 16;

impl CellsText {
    #[must_use]
    pub fn write(cells: &[u64]) -> String {
        let words: Vec<_> = cells.iter().map(|cell| Self::word(*cell)).collect();
        words.join(&BETWEEN.to_string())
    }

    fn word(cell: u64) -> String {
        let places = (0..u64::BITS / 4).rev();
        let digits = places
            .filter_map(|place| char::from_digit(((cell >> (place * 4)) & 15) as u32, HEXADECIMAL));
        let word: String = digits.collect();
        // Two digits at least, as in any list of bytes.
        let zeros = word.chars().take_while(|digit| *digit == '0').count();
        word[zeros.min(word.len() - 2)..].to_uppercase()
    }

    /// The numbers, or the first word that is not one or does not fit.
    pub fn read(text: &str, most: u64, count: usize) -> Result<Vec<u64>, String> {
        let words = text.split(|letter: char| letter.is_whitespace() || letter == ',');
        let mut cells = Vec::new();
        for word in words.filter(|word| !word.is_empty()) {
            let number = u64::from_str_radix(word, HEXADECIMAL).ok();
            match number.filter(|number| *number <= most && cells.len() < count) {
                Some(number) => cells.push(number),
                None => return Err(word.to_owned()),
            }
        }
        Ok(cells)
    }
}
