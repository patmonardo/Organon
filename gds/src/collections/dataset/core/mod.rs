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
pub use dag_frame::*;
pub use dataset::*;
pub use description::*;
pub use error::*;
pub use folder::*;
pub use frame::*;
pub use graph::*;
pub use io::*;
pub use metrics::*;
pub use plugin::*;
pub use schema::*;
pub use stdlib::*;
pub use structure::*;
pub use table::*;
pub use taxonomy::*;
pub use workspace::*;
