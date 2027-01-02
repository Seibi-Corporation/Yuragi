//! What is painted, as figures, words and photos that other programs open.

mod mark;
mod pdf_fonts;
mod pdf_sheet;
mod reader;
mod reader_words;
mod svg_code;
mod svg_sheet;
mod ways;
mod web_sheet;

pub use mark::{Ink, Letter, LinkGoal, Mark, Patch, Sheet, SheetLink, Way, Words};
pub use pdf_sheet::PdfSheet;
pub use reader::{SheetReader, bounds_of};
pub use svg_code::{attribute, color, escaped, number};
pub use svg_sheet::SvgSheet;
pub use web_sheet::WebSheet;
