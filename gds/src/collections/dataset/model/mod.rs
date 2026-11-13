//! Model module wiring.
//!
//! Keep `mod.rs` structural; implementation lives in `core.rs`.

pub mod algebra;
pub mod appropriateness;
pub mod builder;
pub mod core;
pub mod dependency;
pub mod exec;
pub mod formed;
mod frames;
pub mod image;
mod mediator;
pub mod prep;
pub mod seed;

pub use core::*;
pub use exec::*;
pub use frames::*;
pub use image::*;
pub use mediator::*;
pub use prep::*;
