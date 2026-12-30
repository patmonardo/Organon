//! Dataset plan module wiring.
//!
//! Keep this module root thin: activate and re-export the primary plan
//! implementation surface from top-level plan modules.

mod concept;
mod component;
mod decision;
mod determination;
pub mod dependency;
pub mod exec;
mod experiment;
mod factorial;
mod form;
mod frames;
mod judgment;
mod mediator;
mod prediction;
pub mod prep;
mod relation;
mod report;
mod runtime;
mod spec;

pub use concept::*;
pub use component::*;
pub use decision::*;
pub use determination::Determination;
pub use experiment::*;
pub use factorial::*;
pub use form::*;
pub use frames::*;
pub use judgment::*;
pub(crate) use component::{expr_output_names, expr_root_names};
pub use prediction::{FunctionImage, FunctionPlan, FunctionRun};
pub use relation::RelationPlan;
pub use report::*;
pub use runtime::*;
pub use spec::{PlanSpec, PlanStep};
// Compatibility for callers that imported the execution API through Plan.
pub use super::core::{image, AdmittedRowJudgment, BrokenPromise};

pub use exec::*;
pub use image::{realize_from_essence, realize_image, ImageOptions};
pub use prep::*;
