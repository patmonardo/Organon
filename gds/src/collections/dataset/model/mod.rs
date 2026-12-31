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
//! A [`Discriminator`] asks whether a Seed is viable for a future Corpus.
//! It compares a principle with [`ModelTable`] observations and preserves
//! the evidence on both sides. [`SeedJudgment`] is local to that material.
//!
//! All three operate on one [`MeaningSchema`]. [`ModelFrames`] persists the Form.
//! [`Model`] carries the specification, Form, evidenced essence and Seed force.
//! Language products belong to [`LanguageModule`](super::language::LanguageModule).

pub mod component;
pub mod concept;
pub mod discriminator;
pub mod judgment;
pub mod syllogism;
mod frames;

pub use concept::{Meaning, MeaningSchema, SchemaChange, SchemaDiff, SchemaIssue};
pub use discriminator::{
    Discrimination, Discriminator, ModelPrinciple, PrincipleRefusal, SeedJudgment, SeedVerdict, SeedViability,
};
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
mod legacy;
pub mod seed;
mod table;

/// Compatibility path for the original table API.
pub mod formed {
    pub use super::table::*;
    pub use super::table::ModelTable as FormedFrame;
}

pub use algebra::*;
pub use builder::*;
pub use component::Model;
pub use core::*;
pub use frames::*;
pub use seed::*;
pub use table::*;
#[doc(hidden)]
pub use table::ModelTable as FormedFrame;
