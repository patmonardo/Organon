//! Feature module wiring.
//!
//! Keep `mod.rs` structural; the executable Feature lives in `component.rs`.

mod component;
mod derived;
pub mod featstruct;
mod frames;
pub(crate) mod seed_frames;
pub mod mediator;
pub mod role;
mod scaffolding;
pub mod spec;

pub use component::*;
pub use derived::DerivedFeature;
pub use featstruct::*;
pub use frames::*;
pub use mediator::*;
pub use role::*;
pub use scaffolding::*;
pub use spec::*;
