//! Model is one Component of MetaFrame. Its Form has three moments.
//!
//! - [Concept](concept) declares what can be determined.
//! - [Judgment](judgment) tests a mark under that Form.
//! - [Syllogism](syllogism) derives what follows through agreement and subsumption.
//!
//! All three operate on one [`MeaningSchema`]. [`ModelFrames`] persists the Form.
//! [`Model`] carries the specification, Form, evidenced essence and Seed force.
//! Language products belong to [`LanguageModule`](super::language::LanguageModule).

pub mod concept;
pub mod judgment;
pub mod syllogism;

pub use concept::{Meaning, MeaningSchema, SchemaChange, SchemaDiff, SchemaIssue};
pub use judgment::{
    EdgeTyping, FormationError, Inappropriate, PathMeaning, RealizedMeanings, Relation,
    TypedFormation,
};
pub use syllogism::unify_under;

/// Original import path for callers of the Model Form API.
pub mod appropriateness {
    pub use super::{concept::*, judgment::*, syllogism::*};
}

pub mod algebra;
pub mod builder;
pub mod component;
pub mod core;
pub mod formed;
mod frames;
mod legacy;
pub mod seed;

pub use algebra::*;
pub use builder::*;
pub use component::Model;
pub use core::*;
pub use formed::*;
pub use frames::*;
pub use seed::*;
