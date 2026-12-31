//! Feature in MetaFrame · Judgment of Reflection.
//!
//! Hold the predicate fixed. Of which subjects does it hold? After the Plan
//! runs, [`FeatureReflection`] reads a checked sort judgment over this
//! appearance. Feature retains its own three moments.
//!
//! - [Concept](concept) identifies the operation, inputs and outputs.
//! - [Judgment](judgment) states its subject and optional structural content.
//! - [Syllogism](syllogism) uses one judgment as the provider of another.
//!
//! Plan reviews and executes these proposals. [FeatureFrames] preserves
//! their marks, dependencies and decisions for inspection.

mod component;
pub mod concept;
pub mod judgment;
pub mod syllogism;
mod frames;

pub mod featstruct;
pub mod mediator;
pub mod role;
mod scaffolding;
pub mod spec;

pub use component::*;
pub use concept::FeatureId;
pub use judgment::{FeatStructRequirement, FeatureReflection, JudgmentInput, Subject};
pub use syllogism::{DerivedFeature, SetOperation};
pub use featstruct::*;
pub use frames::*;
pub use mediator::*;
pub use role::*;
pub use scaffolding::*;
pub use spec::*;
