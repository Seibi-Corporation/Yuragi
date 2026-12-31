use crate::core::theme::{YuragiCanvas, YuragiTypography};

/// The words of a class or a table, in parts. A line with only `--` goes
/// between two.
pub struct Sections;

impl Sections {
    /// The lines of each part. The first one is the name.
    #[must_use]
    pub fn of(text: &str) -> Vec<Vec<&str>> {
        let mut parts = vec![Vec::new()];
        for line in text.lines().map(str::trim_end) {
            let is_line = line.len() >= 2 && line.chars().all(|letter| matches!(letter, '-' | '='));
            if is_line {
                parts.push(Vec::new());
            } else if let Some(last) = parts.last_mut() {
                last.push(line);
            }
        }
        parts
    }

    /// How tall it is at 100 %.
    #[must_use]
    pub fn height(text: &str) -> f32 {
        let part = |lines: Vec<&str>| {
            let lines = f32::from(u16::try_from(lines.len()).unwrap_or(u16::MAX));
            lines * YuragiTypography::BODY.line + 2.0 * YuragiCanvas::SECTION
        };
        Self::of(text).into_iter().map(part).sum()
    }

    /// About how wide it is at 100 %, without measuring each letter.
    #[must_use]
    pub fn width(text: &str) -> f32 {
        let longest = text.lines().map(|line| line.chars().count()).max().unwrap_or_default();
        f32::from(u16::try_from(longest).unwrap_or(u16::MAX)) * YuragiCanvas::LETTER_WIDE
            + 2.0 * YuragiCanvas::TEXT_MARGIN
    }
}
