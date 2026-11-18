//! Feature module wiring.
//!
//! Keep `mod.rs` structural; the executable Feature lives in `component.rs`.

mod component;
pub mod featstruct;
mod frames;
pub mod mediator;
pub mod role;
pub mod spec;

pub use component::*;
/// Compatibility path for callers that imported `feature::core`.
pub mod core {
    pub use super::component::*;
}
pub use frames::*;
pub use mediator::*;
pub use spec::*;
