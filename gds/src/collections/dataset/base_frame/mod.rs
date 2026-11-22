//! The Base Frame: `bf` of `bf + mf = lf`.
//!
//! `base` defines [`BaseFrame`], the DataFrame appearance and execution evidence for a stage.
//! The Dataset-facing DSL lives in `core`, `expr`, `lazy`, `series`, and `streaming`.
//!
//! Keep this module root thin: activate the primary frame implementation
//! surface from `core`, and host the Dataset-facing expr/lazy/series/
//! streaming body modules under one home.

mod base;
mod core;
mod frames;
pub mod expr;
pub mod knowledge_graph;
pub mod lazy;
pub mod series;
pub mod streaming;

pub use base::*;
pub use core::*;
pub(crate) use frames::{plan_frame, plan_from};
pub use expr::*;
pub use lazy::*;
pub use series::*;
pub use streaming::*;
