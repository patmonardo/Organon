//! Dataset plan module wiring.
//!
//! Keep this module root thin: activate and re-export the primary plan
//! implementation surface from top-level plan modules.

mod concept;
mod component;
mod decision;
pub mod dependency;
pub mod exec;
mod experiment;
mod factorial;
mod form;
mod frames;
pub mod image;
mod judgment;
mod mediator;
pub mod prep;
mod report;
mod runtime;
mod stage;

pub use concept::*;
pub use component::*;
pub use decision::*;
pub use experiment::*;
pub use factorial::*;
pub use form::*;
pub use frames::*;
pub use judgment::*;
pub(crate) use component::{expr_output_names, expr_root_names};
pub use report::*;
pub use runtime::*;
pub use stage::{AdmittedRowJudgment, BrokenPromise};

pub use exec::*;
pub use image::*;
pub use prep::*;
