//! Yuragi: a diagram editor whose objects move and answer.
//!
//! Three layers, and each one only knows those below it: `app` joins the
//! features, `features` are the areas a person uses, `core` is shared.

pub mod app;
pub mod features;

pub use yuragi_core::core;
