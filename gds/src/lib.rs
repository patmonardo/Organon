//! Rust GDS - Graph Data Science library
//!
//! Start with [`dataframe`] for the Polars-backed root DSL. Dataset and graph
//! applications build on the same [`GDSDataFrame`] used by standalone programs.
#![allow(ambiguous_wide_pointer_comparisons)]
#![allow(clippy::all)]
// Real algorithm implementations are in procedures/ module
// (Previously had speculative stubs here - all moved to procedures/)

pub mod algo;
pub mod collections;
pub mod config;
pub mod core;
pub mod dsl;
pub mod errors;
pub mod form;
pub mod ml;
pub mod prints;
pub mod procedures;
pub mod projection;
pub mod shell;
pub mod task;
pub mod types;
pub mod values;

pub mod applications;

pub use collections::dataframe::{DataFrame, GDSDataFrame};
pub use collections::{dataframe, graphframe};

// pub use core::*;
// pub use ml::*;
// pub use procedures::*;
// pub use projection::*;
pub use prints::*;
pub use types::*;
pub use values::*;

// User-facing facade entrypoint (live-by-default).
pub use procedures::GraphFacade;

// Re-export procedure macros for procedures module
#[allow(unused_imports)]
pub use projection::codegen::algorithm::*;
