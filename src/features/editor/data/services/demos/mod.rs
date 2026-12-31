//! What each tool does, as a very small film: some figures and a pointer. Each
//! one ends with what the tool leaves done.

mod drawing;
mod playing;
mod prop;

pub use prop::{Prop, PropKind};

use crate::core::shortcuts::YuragiAction;

/// The room where the figures of a demo are.
pub const DEMO_SIZE: [f32; 2] = [200.0, 104.0];

/// How a demo is at a moment, from 0 to 1. Nothing when the tool has none.
#[must_use]
pub fn demo(action: YuragiAction, time: f32) -> Option<Vec<Prop>> {
    let time = time.clamp(0.0, 1.0);
    drawing::demo(action, time).or_else(|| playing::demo(action, time))
}
