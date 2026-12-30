//! `meta_frame`: the MetaFrame, `<Model, Feature, Plan>`. Module wiring only; the Frame is in [`meta`].

mod additive;
mod analysis;
mod experiment;
mod membership;
mod meta;

pub use additive::{Addend, Addition, CountSchema};
pub use analysis::{FeatureReview, ModelReview};
pub use experiment::*;
pub use membership::MembershipModel;
pub use meta::*;
// Preserve the existing public result types for callers of MetaFrame.
pub use super::core::{InferenceRecord, MetaFrameMaterialization, StageInspection, StageRecord};
