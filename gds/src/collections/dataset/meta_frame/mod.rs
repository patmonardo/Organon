//! `meta_frame`: the MetaFrame, `<Model, Feature, Plan>`. Module wiring only; the Frame is in [`meta`].

mod additive;
mod analysis;
mod experiment;
mod meta;
mod inspection;

pub use additive::{Addend, Addition, CountSchema};
pub use analysis::{FeatureReview, ModelReview};
pub use experiment::*;
pub use meta::*;
pub use inspection::StageInspection;
