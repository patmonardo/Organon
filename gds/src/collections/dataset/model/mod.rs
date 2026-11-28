//! Model module wiring.
//!
//! Keep `mod.rs` structural; neutral identity lives in `core.rs`, while
//! language-oriented compute adapters live in `runtime.rs`.

pub mod algebra;
pub mod appropriateness;
pub mod builder;
pub mod component;
pub mod core;
pub mod formed;
mod frames;
mod image_frames;
pub mod runtime;
pub mod seed;

pub use algebra::*;
pub use appropriateness::*;
pub use builder::*;
pub use core::*;
pub use formed::*;
pub use frames::*;
pub use image_frames::ImageFrames;
pub use runtime::*;
pub use seed::*;
