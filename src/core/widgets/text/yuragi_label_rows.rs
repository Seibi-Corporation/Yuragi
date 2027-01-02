use egui::text::{LayoutJob, TextWrapping};
use egui::{Color32, FontId, Galley};

use crate::core::theme::{YuragiSizes, YuragiSpacing};

/// The words of a control that has little room.
pub struct YuragiLabelRows;

impl YuragiLabelRows {
    /// As many rows as a control has before its words are cut.
    pub const MOST: usize = 2;

    /// The words in the room there is. What does not fit in the rows is cut.
    pub fn within(label: &str, font: FontId, color: Color32, room: f32, rows: usize) -> LayoutJob {
        let mut words = LayoutJob::simple_singleline(label.to_owned(), font, color);
        let cut = TextWrapping::truncate_at_width(room);
        words.wrap = TextWrapping { max_rows: rows, break_anywhere: rows <= 1, ..cut };
        words
    }

    /// How tall a control with them is. One row changes nothing.
    #[must_use]
    pub fn height(words: &Galley) -> f32 {
        let tall = words.size().y + YuragiSpacing::GAP_8 * 2.0;
        tall.max(YuragiSizes::CONTROL).ceil()
    }
}
