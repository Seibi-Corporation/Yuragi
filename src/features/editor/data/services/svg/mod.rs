//! Drawings as SVG: what comes from one, and the code of the ones made here.

mod colors;
mod fonts;
mod guard;
mod paints;
mod reader;
mod writer;

pub use paints::seen_paint;
pub use reader::{SvgProblem, SvgReader};
pub use writer::SvgWriter;
