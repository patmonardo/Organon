//! `meta_frame`: the MetaFrame, `<Model, Feature, Plan>`. Module wiring only; the Frame is in [`meta`].

mod meta;
mod inspection;

pub use meta::*;
pub use inspection::StageInspection;
