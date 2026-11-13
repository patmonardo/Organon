//! `meta_frame`: the MetaFrame, `<Model, Feature, Plan>`. Module wiring only; the Frame is in [`frame`].

mod frame;
mod judgment;
mod seed;

pub use frame::*;
pub use judgment::*;
pub use seed::*;
