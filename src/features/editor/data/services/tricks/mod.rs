//! What the tricks do, without drawing: where each piece of a figure goes, and
//! what comes out of it.

mod cells;
mod cut;
mod particles;
mod pieces;

pub use cells::{Cell, Cells};
pub use cut::cut;
pub use particles::{Particle, ParticleShape, particles};
pub use pieces::piece;

/// A number from 0 to 1 that always is the same for the same things. What is
/// drawn again has to fall again in the same places.
#[must_use]
pub fn chance(one: usize, other: usize) -> f32 {
    let mut mixed =
        (one as u32).wrapping_mul(0x9E37_79B9) ^ (other as u32).wrapping_add(0x7F4A_7C15);
    mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x85EB_CA6B);
    mixed = (mixed ^ (mixed >> 13)).wrapping_mul(0xC2B2_AE35);
    (mixed ^ (mixed >> 16)) as f32 / u32::MAX as f32
}

/// From 0 to 1 between two moments, soft at both ends.
fn between(from: f32, to: f32, at: f32) -> f32 {
    let along = ((at - from) / (to - from)).clamp(0.0, 1.0);
    along * along * (3.0 - 2.0 * along)
}
