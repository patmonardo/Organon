//! Model module wiring.
//!
//! Keep `mod.rs` structural; neutral identity lives in `core.rs`, while
//! language-oriented compute adapters live in `runtime.rs`.

pub mod algebra;
pub mod appropriateness;
pub mod builder;
pub mod core;
pub mod runtime;
pub mod dependency;
pub mod exec;
pub mod formed;
mod frames;
pub mod image;
mod mediator;
pub mod prep;
pub mod seed;

pub use core::*;
pub use runtime::*;
pub use exec::*;
pub use frames::*;
pub use image::*;
pub use mediator::*;
pub use prep::*;
