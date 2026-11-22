//! The Base Frame: `bf` of `bf + mf = lf`.
//!
//! `base` defines [`BaseFrame`], the triad `<GDSDataFrame, GDSLazyFrame, GDSPlan>` as one value. The
//! other modules are its Dataset-facing DSL surface (`core`, `expr`, `lazy`, `series`, `streaming`).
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
pub use frames::{AppearanceFrames, LazyPlanFrames, LoweredPlanFrames};
pub use expr::*;
pub use lazy::*;
pub use series::*;
pub use streaming::*;
