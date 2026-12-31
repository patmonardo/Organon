//! Model in MetaFrame · Judgment of Existence.
//!
//! Hold one subject fixed. Which predicate holds of it? For a sort Model,
//! [`SortJudgment::test`] tests one occurrence. [`SortJudgment::judge_as`]
//! takes the sort itself as subject and distinguishes Positive, Negative
//! and Infinite Judgment. [`SortJudgment::as_feature`]
//! carries the same mark into a test over rows. Model retains its own three moments.
//!
//! - [Concept](concept) declares what can be determined.
//! - [Judgment](judgment) tests a mark under that Form.
//! - [Syllogism](syllogism) derives what follows through agreement and subsumption.
//!
//! All three operate on one [`MeaningSchema`]. [`ModelFrames`] persists the Form.
//! [`Model`] carries the specification, Form, evidenced essence and Seed force.
//! Language products belong to [`LanguageModule`](super::language::LanguageModule).

pub mod component;
pub mod concept;
pub mod judgment;
pub mod syllogism;
mod frames;

pub use concept::{Meaning, MeaningSchema, SchemaChange, SchemaDiff, SchemaIssue};
pub use judgment::{
    EdgeTyping, FormationError, Inappropriate, InfiniteJudgment, JudgmentOfExistence,
    PathMeaning, RealizedMeanings, Relation, SortJudgment, TypedFormation,
};
pub use syllogism::unify_under;

/// Original import path for callers of the Model Form API.
pub mod appropriateness {
    pub use super::{concept::*, judgment::*, syllogism::*};
}

pub mod algebra;
pub mod builder;
pub mod core;
pub mod formed;
mod legacy;
pub mod seed;

pub use algebra::*;
pub use builder::*;
pub use component::Model;
pub use core::*;
pub use formed::*;
pub use frames::*;
pub use seed::*;
