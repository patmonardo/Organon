//! Model module wiring.
//!
//! Keep `mod.rs` structural; neutral identity lives in `core.rs`, while
//! language-oriented compute adapters live in `runtime.rs`.

pub mod algebra;
pub mod appropriateness;
pub mod builder;
pub mod core;
pub mod runtime;
pub mod formed;
mod frames;
pub mod seed;
pub use seed::SeedForce;

pub use core::*;
pub use runtime::*;
pub use frames::*;
