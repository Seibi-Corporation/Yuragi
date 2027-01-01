use serde::{Deserialize, Serialize};

use super::Shape;

/// A sign of a formula: a letter, or the line of a fraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sign {
    /// Which letter it is, to find it in another formula. Zero is a line.
    pub code: u32,
    /// How many contours it has.
    pub contours: usize,
    /// Only when the text says which.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<[u8; 4]>,
}

/// What a formula says, and which contours of its drawing each sign has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Math {
    /// As it was written, in LaTeX.
    pub text: String,
    /// Its width and its height, if its letters were of size 1.
    pub size: [f32; 2],
    pub signs: Vec<Sign>,
}

impl Math {
    /// More than what anybody writes in one formula.
    pub const MOST_TEXT: usize = 8000;
    pub const MOST_SIGNS: usize = 1500;

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self, contours: usize) -> bool {
        let count = self.signs.iter().try_fold(0_usize, |all, sign| all.checked_add(sign.contours));
        count == Some(contours)
            && self.text.len() <= Self::MOST_TEXT
            && self.signs.len() <= Self::MOST_SIGNS
            && self.size.iter().all(|side| side.is_finite() && *side > 0.0)
    }

    /// The signs of this formula that are also in another one, in pairs. The
    /// ones in the same order go first, and then the ones that changed of place.
    #[must_use]
    pub fn shared(&self, other: &Self) -> Vec<(usize, usize)> {
        let (ours, theirs) = (&self.signs, &other.signs);
        let (rows, columns) = (ours.len() + 1, theirs.len() + 1);
        // How many signs the ends of both have in common, from each place.
        let mut common = vec![0_u32; rows * columns];
        for row in (0..ours.len()).rev() {
            for column in (0..theirs.len()).rev() {
                let here = row * columns + column;
                common[here] = if ours[row].code == theirs[column].code {
                    common[here + columns + 1] + 1
                } else {
                    common[here + columns].max(common[here + 1])
                };
            }
        }
        let (mut row, mut column, mut pairs) = (0, 0, Vec::new());
        while row < ours.len() && column < theirs.len() {
            let here = row * columns + column;
            if ours[row].code == theirs[column].code {
                pairs.push((row, column));
                (row, column) = (row + 1, column + 1);
            } else if common[here + columns] >= common[here + 1] {
                row += 1;
            } else {
                column += 1;
            }
        }
        let mut is_taken = vec![false; theirs.len()];
        let mut is_paired = vec![false; ours.len()];
        for (one, two) in &pairs {
            (is_paired[*one], is_taken[*two]) = (true, true);
        }
        for (one, sign) in ours.iter().enumerate().filter(|(one, _)| !is_paired[*one]) {
            let mut free = theirs.iter().enumerate().filter(|(two, _)| !is_taken[*two]);
            if let Some((two, _)) = free.find(|(_, other)| other.code == sign.code) {
                is_taken[two] = true;
                pairs.push((one, two));
            }
        }
        pairs
    }
}

impl Shape {
    /// What it says, when it is a formula.
    #[must_use]
    pub fn math(&self) -> Option<&Math> {
        self.drawing.as_ref()?.math()
    }

    #[must_use]
    pub fn is_math(&self) -> bool {
        self.math().is_some()
    }
}
