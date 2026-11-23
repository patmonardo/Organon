//! The Base Frame: `bf` of `bf + mf = lf`.
//!
//! `base` defines [`BaseFrame`], the DataFrame appearance and execution evidence for a stage.
//! The Dataset-facing DSL lives in `core`, `expr`, `lazy`, `series`, and `streaming`.
//!
//! Keep this module root thin: activate the primary frame implementation
//! surface from `core`, and host the Dataset-facing expr/lazy/series/
//! streaming body modules under one home.

pub mod base;
pub mod core;
pub mod expr;
mod frames;
pub mod kg;
pub mod lazy;
pub mod optimizer;
pub mod series;
pub mod streaming;

pub use base::*;
pub use core::*;
pub use expr::*;
pub(crate) use frames::*;
pub use lazy::*;
pub use optimizer::*;
pub use series::*;
pub use streaming::*;
