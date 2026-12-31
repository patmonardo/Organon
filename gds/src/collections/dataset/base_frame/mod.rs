//! The Base Frame: `bf` of `bf + mf = lf`.
//!
//! [`api`] defines the GQL operations over Node, Link and Path.
//! `base` defines [`BaseFrame`], the DataFrame appearance and execution evidence for a stage.
//! The Dataset-facing DSL lives in `core`, `expr`, `lazy`, `series`, and `streaming`.
//!
//! Keep this module root thin: activate the primary frame implementation
//! surface from `core`, and host the Dataset-facing expr/lazy/series/
//! streaming body modules under one home.

pub mod api;
pub mod base;
pub mod ast_node;
pub mod core;
pub mod data;
pub mod data_cache;
pub mod data_resolver;
pub mod expr;
mod frames;
pub mod gql_ir;
pub mod gql_match;
mod gql_expression;
pub mod graph_source;
mod record_judgment;
pub use record_judgment::{RecordGround, RecordJudgment, RecordScope};
pub mod kg;
pub mod rdf;
pub mod lazy;
pub mod optimizer;
pub mod series;
pub mod streaming;
pub mod source_provider;
pub mod source_context;
pub mod source_access;
pub(crate) mod source_where;
pub mod polars_source;
pub mod default_graph;
pub mod database;
pub mod bindings;
pub mod compute;
pub mod statement;
pub mod virtual_statement;
pub mod statement_source;
pub mod node_store;
pub mod link_store;
pub mod write_set;

pub use base::*;
pub use core::*;
pub use expr::*;
pub(crate) use frames::*;
pub use lazy::*;
pub use optimizer::*;
pub use series::*;
pub use streaming::*;

#[cfg(test)]
mod source_tests;

#[cfg(test)]
mod virtual_tests;
