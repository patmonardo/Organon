//! Dataset core substrate.
//!
//! Identity, schema, artifact classification, IO errors, metrics,
//! and small support utilities live here. A Dataset is a folder, a point, and the
//! general folder machine, [`folder`], sits beside [`dataset`]: it persists a
//! Dataset's three Frames as a hidden `.frame/`. The Dataset root re-exports the
//! durable public types; implementation modules stay grouped under `core`.

pub mod artifact;
pub mod catalog;
pub mod dag;
pub mod dag_frame;
pub mod dataset;
pub mod description;
pub mod error;
pub mod folder;
pub mod frame;
pub mod graph;
pub mod io;
pub mod metrics;
pub mod plugin;
pub mod schema;
pub mod signature;
pub mod stdlib;
pub mod structure;
pub mod table;
pub mod taxonomy;
pub mod utils;
pub mod workspace;

pub use artifact::*;
pub use catalog::*;
pub use dag::*;
pub use dag_frame::{
    closure as dag_closure, closure_by_squaring as dag_closure_by_squaring, layers as dag_layers,
    roll_up as dag_roll_up, DAG_ANCESTOR_COLUMN, DAG_DEPTH_COLUMN, DAG_LAYER_COLUMN,
};
pub use dataset::*;
pub use error::*;
pub use folder::{FrameFolder, FrameFolderError};
pub use frame::{
    ConceptDriver, ConceptFrames, ConceptPrint, FrameError, FrameSchema, Instance, LEVELS,
};
pub use graph::*;
pub use io::*;
pub use metrics::*;
pub use plugin::*;
pub use schema::*;
pub use stdlib::*;
pub use table::{Rows, Table};
pub use workspace::*;
