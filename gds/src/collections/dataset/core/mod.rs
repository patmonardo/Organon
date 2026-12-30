//! Common constitution of the Dataset Frames.
//!
//! A responsibility belongs here when assigning it to a single Frame would
//! lose part of its meaning. [`idea`] declares the triads, [`frame`] defines
//! the Driver protocol, and [`folder`] persists the Dataset.
//! [`stage`] runs and inspects one Plan, [`image`] records Feature decisions
//! and [`history`] connects results across calls.
//!
//! Identity, schema, artifact classification, IO errors, metrics,
//! and small support utilities live here. A Dataset is a folder, a point, and the
//! general folder machine, [`folder`], sits beside [`dataset`]: it persists a
//! Dataset's three Frames as a hidden `.frame/`. The Dataset root re-exports the
//! durable public types; implementation modules stay grouped under `core`.

pub mod artifact;
pub mod bus;
pub mod catalog;
pub mod dag;
pub mod dataset;
pub mod error;
pub mod folder;
pub mod frame;
pub mod graph;
pub mod history;
pub mod idea;
pub mod image;
pub mod io;
pub mod metrics;
pub mod plugin;
#[cfg(test)]
mod polars;
pub mod schema;
pub mod stage;
pub mod stdlib;
pub mod table;
pub mod taxonomy;
pub mod utils;

pub use artifact::*;
pub use bus::*;
pub use catalog::*;
pub use dag::*;
pub use dataset::*;
pub use error::*;
pub use folder::*;
pub use frame::*;
pub use graph::*;
pub use history::{InferenceRecord, StageRecord};
pub use image::{realize_from_essence, realize_image, ImageFrames, ImageOptions};
pub use io::*;
pub use metrics::*;
pub use plugin::*;
pub use schema::*;
pub use stage::{AdmittedRowJudgment, BrokenPromise, MetaFrameMaterialization, StageInspection};
pub use stdlib::*;
pub use table::*;
pub use taxonomy::*;
